use std::fmt;

#[derive(Debug)]
pub enum Error {
    NoDisplayDetected,
    MissingTool { tool: String, install_hint: String },
    ToolFailed { tool: String, stderr: String },
    NoImageInClipboard,
    Io { context: String, source: std::io::Error },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NoDisplayDetected => write!(
                f,
                "Tidak ada display server yang terdeteksi. \
                 Variabel WAYLAND_DISPLAY maupun DISPLAY tidak diset. \
                 Jalankan perintah ini di dalam sesi grafis (bukan SSH tanpa display)."
            ),
            Error::MissingTool { tool, install_hint } => write!(
                f,
                "Tool '{tool}' tidak ditemukan di PATH. Pasang terlebih dahulu: {install_hint}"
            ),
            Error::ToolFailed { tool, stderr } => write!(
                f,
                "Tool '{tool}' gagal dijalankan: {}",
                stderr.trim()
            ),
            Error::NoImageInClipboard => write!(
                f,
                "Clipboard tidak memuat gambar dalam format yang didukung (image/png)."
            ),
            Error::Io { context, source } => write!(f, "{context}: {source}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
