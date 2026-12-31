//! Runs the effect as OpenRecord does, without OpenRecord: its passes and
//! settings are read from `effect.json`, its shaders run on Direct3D 11
//! without a window.

pub mod scene;
pub mod webcam;

pub use scene::Picture;

#[cfg(windows)]
mod rig;
#[cfg(windows)]
pub use rig::{card, software, SmartKey, Values};

use std::path::PathBuf;

/// The folder of the plugin.
#[must_use]
pub fn plugin() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The effect as version 1.0.0 had it, kept to show what it did not do.
#[must_use]
pub fn first_version() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("v1.0.0")
}
