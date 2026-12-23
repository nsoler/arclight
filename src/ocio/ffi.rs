//! The OpenColorIO configs and processors, through the C shim (shim.h).

use anyhow::{bail, Result};
use std::ffi::{c_char, c_int, CStr, CString};
use std::ptr;

#[repr(C)]
struct RawConfig {
    _p: [u8; 0],
}
#[repr(C)]
struct RawProcessor {
    _p: [u8; 0],
}

extern "C" {
    fn arclight_ocio_free_string(s: *mut c_char);
    fn arclight_ocio_version() -> *mut c_char;
    fn arclight_ocio_resolve(name: *const c_char, err: *mut *mut c_char) -> *mut c_char;
    fn arclight_ocio_builtins() -> *mut c_char;
    fn arclight_ocio_config_open(name: *const c_char, err: *mut *mut c_char) -> *mut RawConfig;
    fn arclight_ocio_config_free(c: *mut RawConfig);
    fn arclight_ocio_config_list(c: *const RawConfig, what: c_int, display: *const c_char) -> *mut c_char;
    fn arclight_ocio_config_default_view(c: *const RawConfig, display: *const c_char) -> *mut c_char;
    fn arclight_ocio_processor(c: *const RawConfig, src: *const c_char, dst: *const c_char, err: *mut *mut c_char) -> *mut RawProcessor;
    fn arclight_ocio_view_processor(c: *const RawConfig, src: *const c_char, display: *const c_char, view: *const c_char, err: *mut *mut c_char) -> *mut RawProcessor;
    fn arclight_ocio_processor_free(p: *mut RawProcessor);
    fn arclight_ocio_apply(p: *const RawProcessor, rgba: *mut f32, n: usize, err: *mut *mut c_char) -> c_int;
}

/// A string the shim made, taken (and freed); none gives "".
fn take(s: *mut c_char) -> String {
    if s.is_null() {
        return String::new();
    }
    let out = unsafe { CStr::from_ptr(s) }.to_string_lossy().into_owned();
    unsafe { arclight_ocio_free_string(s) };
    out
}

fn c(s: &str) -> Result<CString> {
    Ok(CString::new(s)?)
}

/// The shim's error message, or `what` if it gave none.
fn error(err: *mut c_char, what: &str) -> anyhow::Error {
    let msg = take(err);
    anyhow::anyhow!(if msg.is_empty() { what.to_string() } else { msg })
}

fn lines(s: String) -> Vec<String> {
    s.lines().filter(|l| !l.is_empty()).map(str::to_string).collect()
}

/// An OpenColorIO config.
pub struct Config(*mut RawConfig);

// OCIO configs are immutable once made and safe to read from any thread.
unsafe impl Send for Config {}
unsafe impl Sync for Config {}

impl Drop for Config {
    fn drop(&mut self) {
        unsafe { arclight_ocio_config_free(self.0) }
    }
}

impl Config {
    /// The OpenColorIO version built in.
    pub fn version() -> String {
        take(unsafe { arclight_ocio_version() })
    }

    /// See [`super::pin`].
    pub fn resolve(name: &str) -> Result<String> {
        let mut err = ptr::null_mut();
        let out = unsafe { arclight_ocio_resolve(c(name)?.as_ptr(), &mut err) };
        if out.is_null() {
            return Err(error(err, "resolving the config name"));
        }
        Ok(take(out))
    }

    /// The built-in configs: (exact `ocio://` name, UI name).
    pub fn builtins() -> Vec<(String, String)> {
        lines(take(unsafe { arclight_ocio_builtins() })).into_iter().filter_map(|l| l.split_once('\t').map(|(a, b)| (a.to_string(), b.to_string()))).collect()
    }

    /// A config from a path or an `ocio://` name, not cached (see
    /// [`Config::open`]).
    pub(super) fn open_uncached(path: &str) -> Result<Config> {
        let mut err = ptr::null_mut();
        let raw = unsafe { arclight_ocio_config_open(c(path)?.as_ptr(), &mut err) };
        if raw.is_null() {
            return Err(error(err, "opening the config"));
        }
        Ok(Config(raw))
    }

    fn list(&self, what: c_int, display: Option<&str>) -> Vec<String> {
        let display = display.and_then(|d| CString::new(d).ok());
        lines(take(unsafe { arclight_ocio_config_list(self.0, what, display.as_ref().map_or(ptr::null(), |d| d.as_ptr())) }))
    }

    pub fn color_spaces(&self) -> Vec<String> {
        self.list(0, None)
    }

    pub fn displays(&self) -> Vec<String> {
        self.list(1, None)
    }

    pub fn views(&self, display: &str) -> Vec<String> {
        self.list(2, Some(display))
    }

    /// (role, color space) pairs.
    pub fn roles(&self) -> Vec<(String, String)> {
        self.list(3, None).into_iter().filter_map(|l| l.split_once('\t').map(|(a, b)| (a.to_string(), b.to_string()))).collect()
    }

    pub fn default_display(&self) -> String {
        take(unsafe { arclight_ocio_config_default_view(self.0, ptr::null()) })
    }

    pub fn default_view(&self, display: &str) -> String {
        let Ok(d) = c(display) else { return String::new() };
        take(unsafe { arclight_ocio_config_default_view(self.0, d.as_ptr()) })
    }

    /// From color space `src` to `dst`.
    pub fn processor(&self, src: &str, dst: &str) -> Result<Processor> {
        let mut err = ptr::null_mut();
        let raw = unsafe { arclight_ocio_processor(self.0, c(src)?.as_ptr(), c(dst)?.as_ptr(), &mut err) };
        if raw.is_null() {
            return Err(error(err, "making the color transform"));
        }
        Ok(Processor(raw))
    }

    /// From color space `src` through `display`'s `view`.
    pub fn view_processor(&self, src: &str, display: &str, view: &str) -> Result<Processor> {
        let mut err = ptr::null_mut();
        let raw = unsafe { arclight_ocio_view_processor(self.0, c(src)?.as_ptr(), c(display)?.as_ptr(), c(view)?.as_ptr(), &mut err) };
        if raw.is_null() {
            return Err(error(err, "making the view transform"));
        }
        Ok(Processor(raw))
    }
}

/// A color transform, on the CPU.
pub struct Processor(*mut RawProcessor);

// OCIO's CPU processors are immutable and may run on many threads at once.
unsafe impl Send for Processor {}
unsafe impl Sync for Processor {}

impl Drop for Processor {
    fn drop(&mut self) {
        unsafe { arclight_ocio_processor_free(self.0) }
    }
}

impl Processor {
    /// Transform `pixels` (straight RGBA; alpha kept) in place.
    pub fn apply(&self, pixels: &mut [[f32; 4]]) -> Result<()> {
        if pixels.is_empty() {
            return Ok(());
        }
        let mut err = ptr::null_mut();
        if unsafe { arclight_ocio_apply(self.0, pixels.as_mut_ptr().cast(), pixels.len(), &mut err) } != 0 {
            bail!(error(err, "applying the color transform"));
        }
        Ok(())
    }
}
