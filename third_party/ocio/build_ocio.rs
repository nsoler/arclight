//! Builds OpenColorIO and its dependencies, static, from the upstream
//! tarballs beside this file (see PATCHES.md), and the C shim
//! (`src/ocio/shim.cpp`) over it; included by the crate's build.rs when
//! the `ocio` feature is on. Needs CMake on the build machine. cmake-rs
//! picks the compilers and the cross target (Windows through zig, each
//! macOS architecture) as cc-rs does, so the C++ runtime is the one the
//! shim links. Everything goes into one prefix under OUT_DIR, built once
//! per target directory.

use std::path::{Path, PathBuf};
use std::{env, fs};

const DIR: &str = "third_party/ocio";

/// (tarball, folder it unpacks to: None when it has no top folder).
const TARBALLS: &[(&str, Option<&str>)] = &[
    ("zlib-1.3.2.tar.xz", Some("zlib-1.3.2")),
    ("expat-2.8.4.tar.xz", Some("expat-2.8.4")),
    ("yaml-cpp-yaml-cpp-0.9.0.tar.gz", None),
    ("pystring-1.1.4.tar.gz", Some("pystring-1.1.4")),
    ("Imath-3.2.3.tar.gz", Some("Imath-3.2.3")),
    ("minizip-ng-4.2.2.tar.gz", Some("minizip-ng-4.2.2")),
    ("OpenColorIO-2.6.0.tar.gz", Some("OpenColorIO-2.6.0")),
];

pub fn build() {
    for (tarball, _) in TARBALLS {
        println!("cargo:rerun-if-changed={DIR}/{tarball}");
    }
    println!("cargo:rerun-if-changed={DIR}/build_ocio.rs");
    println!("cargo:rerun-if-changed=src/ocio/shim.cpp");
    println!("cargo:rerun-if-changed=src/ocio/shim.h");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("ocio");
    let src = out.join("src");
    let prefix = out.join("prefix");
    let windows = env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows";
    for (tarball, folder) in TARBALLS {
        unpack(&Path::new(DIR).join(tarball), &src, folder.unwrap_or("yaml-cpp-0.9.0"), folder.is_none());
    }
    let ocio = src.join("OpenColorIO-2.6.0");
    // pystring ships no CMake build: OCIO's own (as its installer uses).
    fs::copy(ocio.join("share/cmake/projects/Buildpystring.cmake"), src.join("pystring-1.1.4/CMakeLists.txt")).unwrap();
    // MSVC's std::ifstream takes a std::wstring; libc++ (zig's, for
    // Windows) only a wchar_t pointer.
    patch(&ocio.join("src/OpenColorIO/transforms/FileTransform.cpp"), "Platform::filenameToUTF(filepath), mode)", "Platform::filenameToUTF(filepath).c_str(), mode)");

    let cmake = |dir: &str, defines: &[(&str, &str)]| {
        let mut c = cmake::Config::new(src.join(dir));
        c.out_dir(out.join("build").join(dir))
            .profile("Release")
            .define("CMAKE_INSTALL_PREFIX", &prefix)
            .define("CMAKE_INSTALL_LIBDIR", "lib")
            .define("CMAKE_PREFIX_PATH", &prefix)
            .define("CMAKE_POSITION_INDEPENDENT_CODE", "ON")
            .define("CMAKE_CXX_STANDARD", "17")
            .define("CMAKE_POLICY_VERSION_MINIMUM", "3.5")
            .define("BUILD_SHARED_LIBS", "OFF")
            .define("BUILD_TESTING", "OFF");
        for (k, v) in defines {
            c.define(k, v);
        }
        c.build();
    };
    // The flags OCIO's own installers (share/cmake/modules/install) use.
    cmake("zlib-1.3.2", &[("ZLIB_BUILD_TESTING", "OFF"), ("ZLIB_BUILD_SHARED", "OFF")]);
    cmake("expat-2.8.4", &[("EXPAT_BUILD_DOCS", "OFF"), ("EXPAT_BUILD_EXAMPLES", "OFF"), ("EXPAT_BUILD_TESTS", "OFF"), ("EXPAT_BUILD_TOOLS", "OFF"), ("EXPAT_SHARED_LIBS", "OFF")]);
    cmake("yaml-cpp-0.9.0", &[("YAML_BUILD_SHARED_LIBS", "OFF"), ("YAML_CPP_BUILD_TESTS", "OFF"), ("YAML_CPP_BUILD_TOOLS", "OFF"), ("YAML_CPP_BUILD_CONTRIB", "OFF")]);
    cmake("pystring-1.1.4", &[]);
    cmake("Imath-3.2.3", &[("PYTHON", "OFF"), ("DOCS", "OFF"), ("IMATH_HALF_USE_LOOKUP_TABLE", "OFF")]);
    let zlib = prefix.join("lib").join(if windows { "libzs.a" } else { "libz.a" });
    let zlib = zlib.to_str().unwrap();
    let include = prefix.join("include");
    #[rustfmt::skip]
    cmake("minizip-ng-4.2.2", &[
        ("MZ_OPENSSL", "OFF"), ("MZ_LIBBSD", "OFF"), ("MZ_BUILD_TESTS", "OFF"), ("MZ_COMPAT", "OFF"), ("MZ_BZIP2", "OFF"),
        ("MZ_LZMA", "OFF"), ("MZ_LIBCOMP", "OFF"), ("MZ_ZSTD", "OFF"), ("MZ_PPMD", "OFF"), ("MZ_PKCRYPT", "OFF"),
        ("MZ_WZAES", "OFF"), ("MZ_SIGNING", "OFF"), ("MZ_ZLIB", "ON"), ("MZ_ICONV", "OFF"), ("MZ_FETCH_LIBS", "OFF"),
        ("MZ_FORCE_FETCH_LIBS", "OFF"),
        // Not a system zlib-ng's CMake package: ours.
        ("MZ_ZLIB_FLAVOR", "zlib"), ("ZLIB_LIBRARY", zlib), ("ZLIB_INCLUDE_DIR", include.to_str().unwrap()),
    ]);
    let root = prefix.to_str().unwrap();
    #[rustfmt::skip]
    cmake("OpenColorIO-2.6.0", &[
        ("OCIO_BUILD_APPS", "OFF"), ("OCIO_BUILD_TESTS", "OFF"), ("OCIO_BUILD_GPU_TESTS", "OFF"), ("OCIO_BUILD_PYTHON", "OFF"),
        ("OCIO_BUILD_DOCS", "OFF"), ("OCIO_BUILD_OPENFX", "OFF"), ("OCIO_BUILD_JAVA", "OFF"),
        // Only the dependencies built above, never a system copy.
        ("OCIO_INSTALL_EXT_PACKAGES", "NONE"),
        ("expat_ROOT", root), ("yaml-cpp_ROOT", root), ("pystring_ROOT", root), ("Imath_ROOT", root), ("minizip-ng_ROOT", root), ("ZLIB_ROOT", root),
        ("expat_STATIC_LIBRARY", "ON"), ("yaml-cpp_STATIC_LIBRARY", "ON"), ("Imath_STATIC_LIBRARY", "ON"), ("minizip-ng_STATIC_LIBRARY", "ON"),
        ("ZLIB_USE_STATIC_LIBS", "ON"), ("ZLIB_LIBRARY", zlib), ("ZLIB_INCLUDE_DIR", include.to_str().unwrap()),
    ]);

    // The shim before the libraries it needs, for the linker's order.
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .file("src/ocio/shim.cpp")
        .include(&include)
        .define("OpenColorIO_SKIP_IMPORTS", None)
        .compile("arclight_ocio_shim");
    println!("cargo:rustc-link-search=native={}", prefix.join("lib").display());
    for lib in ["OpenColorIO", "yaml-cpp", "expat", "pystring", "Imath-3_2", "minizip-ng", if windows { "zs" } else { "z" }] {
        println!("cargo:rustc-link-lib=static={lib}");
    }
    if windows {
        // The display's ICC profile (SystemMonitor).
        println!("cargo:rustc-link-lib=gdi32");
    }
}

/// Unpack `tarball` into `src` (as `folder`, made for one with no top
/// folder), once.
fn unpack(tarball: &Path, src: &Path, folder: &str, flat: bool) {
    let done = src.join(folder);
    if done.is_dir() {
        return;
    }
    let into = if flat { done.clone() } else { src.to_path_buf() };
    fs::create_dir_all(&into).unwrap();
    let tarball = fs::canonicalize(tarball).unwrap();
    let ok = std::process::Command::new("cmake")
        .args(["-E", "tar", "xf"])
        .arg(&tarball)
        .current_dir(&into)
        .status()
        .unwrap_or_else(|e| panic!("running cmake (needed to build OpenColorIO): {e}"))
        .success();
    if !ok {
        let _ = fs::remove_dir_all(&done);
        panic!("unpacking {}", tarball.display());
    }
}

/// Replace `from` (exactly once in `file`) with `to`; already done is fine.
fn patch(file: &Path, from: &str, to: &str) {
    let text = fs::read_to_string(file).unwrap();
    if text.contains(to) {
        return;
    }
    assert_eq!(text.matches(from).count(), 1, "patching {}", file.display());
    fs::write(file, text.replacen(from, to, 1)).unwrap();
}
