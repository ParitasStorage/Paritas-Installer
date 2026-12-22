//! Paritas Installer: makes the USB drive a Paritas OS server starts from.
//!
//! The window chooses what to do ([`ui`]); writing needs an administrator,
//! so the program starts itself again for that alone ([`elevate`]). The
//! release is checked against the project's key ([`release`]), and laid out
//! on the drive ([`job`], [`gpt`], [`fat`]) without any of the system's own
//! tools, the same way everywhere; only finding and opening drives differs
//! ([`drives`]).

// No console window on Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod drives;
mod elevate;
mod fat;
mod gpt;
mod job;
mod release;
mod ui;

use eframe::egui;
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [elevate::WORKER, folder] => elevate::worker(Path::new(folder)),
        ["--image", job, image, gib] => {
            if let Err(e) = write_image(job, image, gib) {
                eprintln!("paritas-installer: {e}");
                std::process::exit(1);
            }
        }
        [] => window(),
        _ => {
            eprintln!(
                "paritas-installer: makes a bootable USB drive for Paritas OS: start it without \
                 arguments"
            );
            std::process::exit(2);
        }
    }
}

/// `--image JOB.json IMAGE GIB`: writes the drive to a new file instead,
/// for virtual machines and tests. In the job, `drive` and `drive_bytes`
/// are not used.
fn write_image(job: &str, image: &str, gib: &str) -> Result<(), String> {
    let text = std::fs::read(job).map_err(|e| format!("{job}: {e}"))?;
    let mut job: job::Job = serde_json::from_slice(&text).map_err(|e| e.to_string())?;
    let gib: u64 = gib.parse().map_err(|_| "give a size in GiB")?;
    job.drive_bytes = gib << 30;
    let mut drive = drives::image(Path::new(image), job.drive_bytes)?;
    job::run(&job, &mut *drive, &mut |_| true)
}

/// The window's icon. Windows shows it small, for which there is a simpler
/// drawing.
fn icon() -> egui::IconData {
    let png: &[u8] = if cfg!(windows) {
        include_bytes!("../assets/icon-32.png")
    } else {
        include_bytes!("../assets/icon-64.png")
    };
    eframe::icon_data::from_png_bytes(png).expect("a PNG of ours")
}

fn window() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Paritas Installer")
            .with_app_id("paritas-installer")
            .with_inner_size(ui::SIZE)
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(icon()),
        centered: true,
        ..Default::default()
    };
    let run = eframe::run_native(
        "Paritas Installer",
        options,
        Box::new(|cc| Ok(Box::new(ui::App::new(cc)))),
    );
    if let Err(e) = run {
        let text = format!("The window could not be opened: {e}");
        eprintln!("paritas-installer: {text}");
        rfd::MessageDialog::new()
            .set_title("Paritas Installer")
            .set_description(text)
            .set_level(rfd::MessageLevel::Error)
            .show();
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_icon_is_read() {
        assert!(super::icon().width >= 32);
    }
}
