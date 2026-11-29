//! Playback uses the installed Chrome app with a temporary profile.

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use crate::error::{Result, err};

pub fn path() -> PathBuf {
    let relative = "Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
    let system = PathBuf::from("/").join(relative);
    if system.is_file() {
        system
    } else {
        crate::config::home().join(relative)
    }
}

pub async fn ensure(_: impl Fn(&str)) -> Result<()> {
    if std::fs::metadata(path()).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0) {
        Ok(())
    } else {
        Err(err(
            "Install Google Chrome in Applications or ~/Applications for music playback",
        ))
    }
}

pub fn args() -> [&'static str; 9] {
    [
        "--headless=new",
        "--autoplay-policy=no-user-gesture-required",
        "--enable-features=MediaCapabilities,WidevineCdm",
        "--disable-blink-features=AutomationControlled",
        "--disable-features=HardwareMediaKeyHandling,MediaSessionService",
        "--disable-sync",
        "--disable-extensions",
        "--disable-default-apps",
        "--no-pings",
    ]
}
