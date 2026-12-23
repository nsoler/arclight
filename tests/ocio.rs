//! Color management (src/ocio): legacy projects exactly as before OCIO,
//! and the built-in config through the linked library.

use arclight::graph::{Evaluator, Graph};
use arclight::ocio::ColorSettings;
use arclight::ops::EvalContext;

/// A plate read, graded, written: the nodes color management will touch
/// (Read, Write) and one it won't.
const LEGACY: &str = r#"{
  "project": {"first_frame": 1001, "last_frame": 1010, "fps": 24},
  "nodes": [
    {"id": "plate", "op": "read", "params": {"path": "/plates/sh010.####.exr"}},
    {"id": "grade", "op": "grade", "inputs": ["plate"], "params": {"gain": 1.5}},
    {"id": "out", "op": "write", "inputs": ["grade"], "params": {"path": "/renders/sh010.####.png"}}
  ]
}"#;

/// Cache keys in a legacy project are those 0.16.3 (HEAD before color
/// management) gave: color adds nothing to a legacy node's params. (On the
/// CPU: a GPU op's key carries the backend.)
#[test]
fn legacy_cache_keys_are_unchanged() {
    let graph: Graph = serde_json::from_str(LEGACY).unwrap();
    assert!(graph.project.color.is_none());
    let keys: Vec<u64> = arclight::gpu::cpu_only(|| ["plate", "grade", "out"].iter().map(|id| Evaluator::key(&graph, id, &EvalContext { frame: 1001, write_outputs: true }).unwrap()).collect());
    assert_eq!(keys, HEAD_KEYS, "keys {keys:?}");
}

/// [`legacy_cache_keys_are_unchanged`]'s keys, computed at 0.16.3.
const HEAD_KEYS: [u64; 3] = [1613267340795061509, 17705767723168809882, 964480558949623358];

/// A legacy project saves without a `color` key: the file is as before.
#[test]
fn legacy_projects_save_without_color() {
    let graph: Graph = serde_json::from_str(LEGACY).unwrap();
    let saved: serde_json::Value = serde_json::from_str(&graph.to_json()).unwrap();
    assert!(saved["project"].get("color").is_none(), "{saved}");
}

/// A color-managed project keeps its settings through save and load.
#[test]
fn color_settings_round_trip() {
    let mut graph: Graph = serde_json::from_str(LEGACY).unwrap();
    let color = ColorSettings { config: "ocio://cg-config-v5.0.0_aces-v2.1_ocio-v2.6".into(), working: "ACEScg".into(), display: "sRGB - Display".into(), view: "ACES 2.0 - SDR 100 nits (Rec.709)".into() };
    graph.project.color = Some(color.clone());
    let back: Graph = serde_json::from_str(&graph.to_json()).unwrap();
    assert_eq!(back.project.color, Some(color));
}

#[cfg(feature = "ocio")]
mod with_ocio {
    use arclight::ocio::{self, ColorSettings, Config};

    /// The pinned built-in ACES CG config of this build.
    const PINNED: &str = "ocio://cg-config-v5.0.0_aces-v2.1_ocio-v2.6";

    #[test]
    fn the_built_in_aces_cg_config_is_pinned() {
        assert_eq!(Config::version(), "2.6.0");
        assert_eq!(ocio::pin(ocio::BUILTIN_ACES_CG).unwrap(), PINNED);
        let aces = ColorSettings::aces_cg().unwrap();
        assert_eq!(aces, ColorSettings { config: PINNED.into(), working: "ACEScg".into(), display: "sRGB - Display".into(), view: "ACES 2.0 - SDR 100 nits (Rec.709)".into() });
        let cfg = aces.open().unwrap();
        assert!(cfg.color_spaces().iter().any(|s| s == "ACEScct"), "{:?}", cfg.color_spaces());
        assert!(cfg.views("sRGB - Display").iter().any(|v| v == "Un-tone-mapped"));
        assert!(Config::builtins().iter().any(|(name, _)| name == PINNED));
    }

    /// ACEScg through sRGB - Display / ACES 2.0 SDR matches OCIO's own tools
    /// within 1e-4. The reference, with OCIO 2.6.0's command-line tools:
    /// (v4.0.0_aces-v2.0 writes the same view, byte for byte)
    ///   OCIO=ocio://cg-config-v5.0.0_aces-v2.1_ocio-v2.6 ociowrite --view ACEScg \
    ///     "sRGB - Display" "ACES 2.0 - SDR 100 nits (Rec.709)" --file view.ctf
    ///   ociochecklut view.ctf R G B
    #[test]
    fn the_aces_view_matches_ociochecklut() {
        let cfg = Config::open(PINNED).unwrap();
        let view = cfg.view_processor("ACEScg", "sRGB - Display", "ACES 2.0 - SDR 100 nits (Rec.709)").unwrap();
        for (input, want) in REFERENCE {
            let mut px = [[input[0], input[1], input[2], 0.5]];
            view.apply(&mut px).unwrap();
            for c in 0..3 {
                assert!((px[0][c] - want[c]).abs() < 1e-4, "{input:?}: {:?} vs {want:?}", px[0]);
            }
            assert_eq!(px[0][3], 0.5, "alpha kept");
        }
    }

    /// (ACEScg in, ociochecklut out), see above.
    const REFERENCE: &[([f32; 3], [f32; 3])] = &[
    ([0.18, 0.18, 0.18], [0.3491874, 0.3491881, 0.3491878]),
    ([0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
    ([0.001, 0.001, 0.001], [5.336231e-05, 5.33623e-05, 5.336231e-05]),
    ([0.01, 0.02, 0.005], [0.002476712, 0.03186269, 0.001801061]),
    ([0.05, 0.05, 0.05], [0.1335889, 0.1335889, 0.1335889]),
    ([0.5, 0.5, 0.5], [0.5655466, 0.5655466, 0.5655466]),
    ([1.0, 1.0, 1.0], [0.706683, 0.7066836, 0.7066833]),
    ([2.0, 2.0, 2.0], [0.8209149, 0.8209149, 0.8209149]),
    ([8.0, 8.0, 8.0], [0.9479172, 0.9479172, 0.9479172]),
    ([16.0, 16.0, 16.0], [0.9747283, 0.9747283, 0.9747284]),
    ([64.0, 64.0, 64.0], [0.9962769, 0.9962769, 0.9962769]),
    ([1.0, 0.0, 0.0], [0.8771549, 0.0, 0.04025143]),
    ([0.0, 1.0, 0.0], [0.0, 0.7144404, 0.2748624]),
    ([0.0, 0.0, 1.0], [0.0, 0.2105445, 0.6467322]),
    ([1.0, 0.5, 0.1], [0.8568642, 0.5413548, 0.2149673]),
    ([0.1, 0.3, 0.9], [0.06601145, 0.4715806, 0.707563]),
    ([4.0, 2.0, 0.01], [1.000007, 0.7892788, 0.4137359]),
    ([0.8, 0.05, 0.6], [0.8283522, 0.0526231, 0.6232082]),
    ([-0.01, 0.1, 0.2], [0.0, 0.2379741, 0.2878354]),
    ([0.3, -0.05, 0.02], [0.4742987, 0.0, 0.1318903]),
];

    #[test]
    fn a_missing_config_or_space_is_an_error_not_a_crash() {
        assert!(Config::open("/no/such/config.ocio").is_err());
        let cfg = Config::open(PINNED).unwrap();
        assert!(cfg.processor("ACEScg", "no such space").is_err());
        assert!(ocio::config_path(ocio::ENV).is_ok() == std::env::var("OCIO").is_ok_and(|v| !v.is_empty()));
    }
}

#[cfg(not(feature = "ocio"))]
#[test]
fn without_ocio_configs_say_so() {
    let err = ColorSettings::aces_cg().unwrap_err().to_string();
    assert!(err.contains("without the `ocio` feature"), "{err}");
}
