mod clipboard;
mod display;
mod error;

use clipboard::{wayland, x11, Payload};
use display::DisplayServer;
use error::{Error, Result};
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("imgclip: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.as_slice() {
        [cmd, path] if cmd == "copy" => cmd_copy(path),
        [cmd, path] if cmd == "paste" => cmd_paste(path),
        _ => {
            print_usage();
            Err(Error::Io {
                context: "argumen tidak dikenali".into(),
                source: std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "lihat pemakaian di atas",
                ),
            })
        }
    }
}

fn cmd_copy(path: &str) -> Result<()> {
    let bytes = std::fs::read(path).map_err(|e| Error::Io {
        context: format!("gagal membaca file '{path}'"),
        source: e,
    })?;
    let payload = Payload::Image(bytes);

    match display::detect()? {
        DisplayServer::Wayland => wayland::copy(&payload),
        DisplayServer::X11 => x11::copy(&payload),
    }
}

fn cmd_paste(path: &str) -> Result<()> {
    let bytes = match display::detect()? {
        DisplayServer::Wayland => wayland::paste()?,
        DisplayServer::X11 => x11::paste()?,
    };
    std::fs::write(path, bytes).map_err(|e| Error::Io {
        context: format!("gagal menulis file '{path}'"),
        source: e,
    })
}

fn print_usage() {
    eprintln!(
        "imgclip - salin/tempel gambar lewat clipboard (X11 & Wayland)\n\n\
         PEMAKAIAN:\n  \
           imgclip copy  <file.png>     baca file, taruh ke clipboard\n  \
           imgclip paste <output.png>   ambil dari clipboard, tulis ke file"
    );
}
