use crate::error::{Error, Result};
use std::process::Command;

pub enum Payload {
    Image(Vec<u8>),
}

impl Payload {
    pub fn mime(&self) -> &'static str {
        match self {
            Payload::Image(_) => "image/png",
        }
    }

    fn bytes(&self) -> &[u8] {
        match self {
            Payload::Image(b) => b,
        }
    }
}

fn ensure_tool(tool: &str, install_hint: &str) -> Result<()> {
    let found = Command::new("which")
        .arg(tool)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if found {
        Ok(())
    } else {
        Err(Error::MissingTool {
            tool: tool.to_string(),
            install_hint: install_hint.to_string(),
        })
    }
}

pub mod wayland {
    use super::*;
    use std::io::Write;
    use std::process::Stdio;

    const HINT: &str = "paket 'wl-clipboard' (mis. apt install wl-clipboard)";

    pub fn copy(payload: &Payload) -> Result<()> {
        ensure_tool("wl-copy", HINT)?;

        let mut child = Command::new("wl-copy")
            .arg("--type")
            .arg(payload.mime())
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| Error::ToolFailed {
                tool: "wl-copy".into(),
                stderr: e.to_string(),
            })?;

        {
            let stdin = child.stdin.as_mut().ok_or_else(|| Error::ToolFailed {
                tool: "wl-copy".into(),
                stderr: "gagal membuka stdin proses".into(),
            })?;
            stdin
                .write_all(payload.bytes())
                .map_err(|e| Error::ToolFailed {
                    tool: "wl-copy".into(),
                    stderr: e.to_string(),
                })?;
        }

        let status = child.wait().map_err(|e| Error::ToolFailed {
            tool: "wl-copy".into(),
            stderr: e.to_string(),
        })?;

        if status.success() {
            Ok(())
        } else {
            Err(Error::ToolFailed {
                tool: "wl-copy".into(),
                stderr: "proses keluar dengan status gagal".into(),
            })
        }
    }

    pub fn paste() -> Result<Vec<u8>> {
        ensure_tool("wl-paste", HINT)?;

        let output = Command::new("wl-paste")
            .arg("--type")
            .arg("image/png")
            .output()
            .map_err(|e| Error::ToolFailed {
                tool: "wl-paste".into(),
                stderr: e.to_string(),
            })?;

        if output.status.success() && !output.stdout.is_empty() {
            Ok(output.stdout)
        } else {
            Err(Error::NoImageInClipboard)
        }
    }
}

pub mod x11 {
    use super::*;
    use std::io::Write;
    use std::process::Stdio;

    const HINT: &str = "paket 'xclip' (mis. apt install xclip)";

    pub fn copy(payload: &Payload) -> Result<()> {
        ensure_tool("xclip", HINT)?;

        let mut child = Command::new("xclip")
            .arg("-selection")
            .arg("clipboard")
            .arg("-t")
            .arg(payload.mime())
            .arg("-i")
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| Error::ToolFailed {
                tool: "xclip".into(),
                stderr: e.to_string(),
            })?;

        {
            let stdin = child.stdin.as_mut().ok_or_else(|| Error::ToolFailed {
                tool: "xclip".into(),
                stderr: "gagal membuka stdin proses".into(),
            })?;
            stdin
                .write_all(payload.bytes())
                .map_err(|e| Error::ToolFailed {
                    tool: "xclip".into(),
                    stderr: e.to_string(),
                })?;
        }

        let status = child.wait().map_err(|e| Error::ToolFailed {
            tool: "xclip".into(),
            stderr: e.to_string(),
        })?;

        if status.success() {
            Ok(())
        } else {
            Err(Error::ToolFailed {
                tool: "xclip".into(),
                stderr: "proses keluar dengan status gagal".into(),
            })
        }
    }

    pub fn paste() -> Result<Vec<u8>> {
        ensure_tool("xclip", HINT)?;

        let output = Command::new("xclip")
            .arg("-selection")
            .arg("clipboard")
            .arg("-t")
            .arg("image/png")
            .arg("-o")
            .output()
            .map_err(|e| Error::ToolFailed {
                tool: "xclip".into(),
                stderr: e.to_string(),
            })?;

        if output.status.success() && !output.stdout.is_empty() {
            Ok(output.stdout)
        } else {
            Err(Error::NoImageInClipboard)
        }
    }
}
