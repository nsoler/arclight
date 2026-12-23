//! Without the `ocio` feature: no config ever opens, so only legacy mode
//! exists. The same API as `ffi.rs`; no value of these types can be made.

use anyhow::{bail, Result};

const NOT_BUILT: &str = "this build of ArclightVFX has no OpenColorIO (built without the `ocio` feature)";

pub enum Config {}
pub enum Processor {}

impl Config {
    pub fn version() -> String {
        String::new()
    }

    pub fn resolve(_name: &str) -> Result<String> {
        bail!(NOT_BUILT)
    }

    pub fn builtins() -> Vec<(String, String)> {
        Vec::new()
    }

    pub(super) fn open_uncached(_path: &str) -> Result<Config> {
        bail!(NOT_BUILT)
    }

    pub fn color_spaces(&self) -> Vec<String> {
        match *self {}
    }

    pub fn displays(&self) -> Vec<String> {
        match *self {}
    }

    pub fn views(&self, _display: &str) -> Vec<String> {
        match *self {}
    }

    pub fn roles(&self) -> Vec<(String, String)> {
        match *self {}
    }

    pub fn default_display(&self) -> String {
        match *self {}
    }

    pub fn default_view(&self, _display: &str) -> String {
        match *self {}
    }

    pub fn processor(&self, _src: &str, _dst: &str) -> Result<Processor> {
        match *self {}
    }

    pub fn view_processor(&self, _src: &str, _display: &str, _view: &str) -> Result<Processor> {
        match *self {}
    }
}

impl Processor {
    pub fn apply(&self, _pixels: &mut [[f32; 4]]) -> Result<()> {
        match *self {}
    }
}
