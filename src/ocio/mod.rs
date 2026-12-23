//! Color management through OpenColorIO (docs/production-plan.md, P1).
//!
//! A project's color is [`ColorSettings`] (`Project::color`); none is the
//! legacy mode, every conversion as before OCIO (sRGB ↔ linear at 8- and
//! 16-bit files, EXR as linear, an sRGB viewer). Configs open through the
//! C shim (`shim.cpp`, built with OCIO by `third_party/ocio/build_ocio.rs`)
//! when the `ocio` feature is on; without it only legacy mode exists and
//! [`Config::open`] says so.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

#[cfg(feature = "ocio")]
mod ffi;
#[cfg(feature = "ocio")]
pub use ffi::{Config, Processor};
#[cfg(not(feature = "ocio"))]
mod stub;
#[cfg(not(feature = "ocio"))]
pub use stub::{Config, Processor};

/// A project's color management: the config, its working (scene-linear)
/// space, and the viewer's default display and view.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ColorSettings {
    /// A config file's path, [`ENV`] (the `$OCIO` variable's, read when
    /// opened), or a built-in's exact `ocio://` name: pinned (see [`pin`]),
    /// never a `-latest` one, so a newer OCIO can't change a render.
    pub config: String,
    pub working: String,
    pub display: String,
    pub view: String,
}

/// [`ColorSettings::config`] for the config `$OCIO` names.
pub const ENV: &str = "$OCIO";
/// The built-in config new color-managed projects use, before [`pin`].
pub const BUILTIN_ACES_CG: &str = "ocio://cg-config-latest";

/// Whether this build has OpenColorIO (the `ocio` feature).
pub const AVAILABLE: bool = cfg!(feature = "ocio");

impl ColorSettings {
    /// `config` (as [`ColorSettings::config`] keeps it) with its own
    /// defaults: the scene-linear role as working space, the default
    /// display and its default view. A built-in name is pinned first.
    pub fn defaults_for(config: &str) -> Result<Self> {
        let config = if config.starts_with("ocio://") { pin(config)? } else { config.to_string() };
        let cfg = Config::open(&config)?;
        let working = cfg.roles().into_iter().find(|(role, _)| role == "scene_linear").map(|(_, cs)| cs).context("the config has no scene_linear role: pick a working space")?;
        let display = cfg.default_display();
        let view = cfg.default_view(&display);
        Ok(ColorSettings { config, working, display, view })
    }

    /// The built-in ACES CG config, pinned, with its defaults.
    pub fn aces_cg() -> Result<Self> {
        Self::defaults_for(BUILTIN_ACES_CG)
    }

    /// Its config, opened.
    pub fn open(&self) -> Result<Arc<Config>> {
        Config::open(&self.config)
    }
}

/// A built-in config's name made exact (`ocio://cg-config-latest` to the
/// one it is in this build); other names as they are.
pub fn pin(name: &str) -> Result<String> {
    Config::resolve(name)
}

/// What [`ColorSettings::config`] opens: [`ENV`] read from the
/// environment, anything else as it is.
pub fn config_path(config: &str) -> Result<String> {
    if config == ENV {
        return std::env::var("OCIO").ok().filter(|v| !v.is_empty()).context("$OCIO isn't set");
    }
    Ok(config.to_string())
}

/// Configs opened so far, by [`config_path`]: a config is read once.
fn cache() -> &'static Mutex<HashMap<String, Arc<Config>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<Config>>>> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

impl Config {
    /// The config `config` names (see [`ColorSettings::config`]), opened
    /// once and shared.
    pub fn open(config: &str) -> Result<Arc<Config>> {
        let path = config_path(config)?;
        if let Some(c) = cache().lock().unwrap().get(&path) {
            return Ok(c.clone());
        }
        let c = Arc::new(Config::open_uncached(&path).with_context(|| format!("opening the OCIO config {path}"))?);
        cache().lock().unwrap().insert(path, c.clone());
        Ok(c)
    }
}
