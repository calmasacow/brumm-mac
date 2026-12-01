//! Linux releases and Omarchy integrations do not apply to Windows source builds.
use crate::error::{Result, err};
use std::path::{Path, PathBuf};
fn unsupported<T>() -> Result<T> {
    Err(err("build and update the Windows player with Cargo"))
}
pub fn managed(_: &str) -> bool {
    false
}
pub fn has_agent() -> bool {
    false
}
pub fn has_omarchy() -> bool {
    false
}
pub fn plugin_linked() -> bool {
    false
}
pub fn plugin_enabled() -> Option<bool> {
    None
}
pub fn can_music_keys() -> bool {
    false
}
pub fn set_plugin(_: bool) -> Result<()> {
    unsupported()
}
pub fn set_music_keys(_: bool) -> Result<()> {
    unsupported()
}
pub fn bin_path() -> PathBuf {
    std::env::current_exe().unwrap_or_default()
}
pub fn install(_: &Path) -> Result<()> {
    unsupported()
}
pub async fn restore_window(_: &str) -> Result<bool> {
    unsupported()
}
pub async fn update(_: &str, _: bool) -> Result<(String, bool)> {
    unsupported()
}
pub async fn latest(_: bool) -> Result<String> {
    unsupported()
}
pub async fn notes_since(_: &str, _: bool) -> Result<(String, Vec<String>)> {
    unsupported()
}
pub fn newer(_: &str, _: &str) -> bool {
    false
}
pub fn which(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|p| p.join(name).with_extension("exe"))
        .find(|p| p.is_file())
}
