use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayServer {
    Wayland,
    X11,
}

pub fn detect() -> Result<DisplayServer> {
    let is_set = |name: &str| {
        std::env::var(name)
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false)
    };

    if is_set("WAYLAND_DISPLAY") {
        Ok(DisplayServer::Wayland)
    } else if is_set("DISPLAY") {
        Ok(DisplayServer::X11)
    } else {
        Err(Error::NoDisplayDetected)
    }
}
