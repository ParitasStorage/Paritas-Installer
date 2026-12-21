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

fn icon() -> egui::IconData {
    // The project's mark, 64 by 64: as in assets/icon.png.
    let side = 64usize;
    let mut rgba = vec![0u8; side * side * 4];
    let mut fill = |x0: f32, y0: f32, x1: f32, y1: f32, r: f32, c: [u8; 3]| {
        for y in 0..side {
            for x in 0..side {
                let (px, py) = (x as f32 / 2.0 + 0.25, y as f32 / 2.0 + 0.25);
                // Outside by how much, with the corners rounded.
                let dx = (x0 + r - px).max(px - (x1 - r)).max(0.0);
                let dy = (y0 + r - py).max(py - (y1 - r)).max(0.0);
                if px >= x0 && px <= x1 && py >= y0 && py <= y1 && dx * dx + dy * dy <= r * r {
                    let i = (y * side + x) * 4;
                    rgba[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
                }
            }
        }
    };
    fill(0.0, 0.0, 32.0, 32.0, 7.0, [0x1f, 0x3a, 0x5f]);
    fill(7.0, 7.0, 25.0, 11.0, 1.5, [0xdb, 0xe7, 0xf5]);
    fill(7.0, 14.0, 25.0, 18.0, 1.5, [0xdb, 0xe7, 0xf5]);
    fill(7.0, 21.0, 25.0, 25.0, 1.5, [0xf2, 0xb8, 0x4b]);
    egui::IconData {
        rgba,
        width: side as u32,
        height: side as u32,
    }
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
