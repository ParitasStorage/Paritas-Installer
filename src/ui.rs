//! The window: three choices (what the drive is for, the version, the
//! drive), a few settings, a last question, and then how far it is.

use crate::drives::{self, Info, LARGE, size};
use crate::elevate::{self, Running, words};
use crate::job::{self, Job, LEAST, Mode, Progress};
use crate::release::{self, Release};
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Id, Key, Layout, Margin, Pos2, Rect, RichText,
    Sense, Shape, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, Vec2, pos2, vec2,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

const NAVY: Color32 = Color32::from_rgb(0x1f, 0x3a, 0x5f);
const DEEP: Color32 = Color32::from_rgb(0x12, 0x24, 0x3d);
const PALE: Color32 = Color32::from_rgb(0xdb, 0xe7, 0xf5);
const AMBER: Color32 = Color32::from_rgb(0xf2, 0xb8, 0x4b);
const INK: Color32 = Color32::from_rgb(0x1b, 0x25, 0x33);
const MUTED: Color32 = Color32::from_rgb(0x5b, 0x68, 0x7a);
const LINE: Color32 = Color32::from_rgb(0xdd, 0xe3, 0xeb);
const HOVER: Color32 = Color32::from_rgb(0xf0, 0xf5, 0xfb);
const RED: Color32 = Color32::from_rgb(0xb4, 0x23, 0x18);

pub const SIZE: [f32; 2] = [800.0, 520.0];

/// The system to write.
#[derive(Clone, Debug, PartialEq)]
enum Version {
    Release(Release),
    File { path: PathBuf, version: String },
}

impl Version {
    fn name(&self) -> String {
        match self {
            Version::Release(r) => format!("Paritas OS {}", r.version),
            Version::File { version, .. } => format!("Paritas OS {version} (file)"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Panel {
    Kind,
    Version,
    Drive,
    Settings,
    Confirm,
}

/// What is going on, once it was started.
enum Work {
    Downloading {
        done: u64,
        total: u64,
        news: Receiver<Result<PathBuf, String>>,
        far: Receiver<u64>,
        stop: Arc<AtomicBool>,
    },
    Writing {
        running: Running,
        last: Progress,
    },
    Done,
    Failed(String),
}

type Later<T> = Receiver<Result<T, String>>;

pub struct App {
    mode: Option<Mode>,
    version: Option<Version>,
    drive: Option<Info>,
    panel: Option<Panel>,
    work: Option<Work>,

    releases: Option<Result<Vec<Release>, String>>,
    /// Whether development versions are listed too.
    development: bool,
    listing: Option<Later<Vec<Release>>>,
    /// A newer version of this program, once it is known of.
    newer: Option<String>,
    asking: Receiver<Option<String>>,
    drives: Result<Vec<Info>, String>,
    looking: Later<Vec<Info>>,
    checking: Option<Receiver<Result<Version, String>>>,
    file_error: String,

    hostname: String,
    timezone: String,
    ssh_key: String,
    password: String,
    again: String,
    use_backup: bool,
    backup: Option<PathBuf>,
    settings_error: String,
    #[cfg(feature = "shots")]
    shots: Option<shots::Shots>,
}

/// Looks for drives every other second, for as long as the window is open.
fn look_for_drives(ctx: egui::Context) -> Later<Vec<Info>> {
    let (tell, news) = channel();
    std::thread::spawn(move || {
        while tell.send(drives::list()).is_ok() {
            ctx.request_repaint();
            std::thread::sleep(Duration::from_secs(2));
        }
    });
    news
}

/// Asks once whether there is a newer version of this program.
fn look_for_newer(ctx: egui::Context) -> Receiver<Option<String>> {
    let (tell, news) = channel();
    std::thread::spawn(move || {
        let _ = tell.send(release::newer_installer());
        ctx.request_repaint();
    });
    news
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> App {
        style(&cc.egui_ctx);
        let mut app = App {
            mode: None,
            version: None,
            drive: None,
            panel: None,
            work: None,
            releases: None,
            development: false,
            listing: None,
            newer: None,
            asking: look_for_newer(cc.egui_ctx.clone()),
            drives: Ok(Vec::new()),
            looking: look_for_drives(cc.egui_ctx.clone()),
            checking: None,
            file_error: String::new(),
            hostname: "paritas".into(),
            timezone: iana_time_zone::get_timezone()
                .ok()
                .filter(|z| z.contains('/'))
                .unwrap_or_default(),
            ssh_key: String::new(),
            password: String::new(),
            again: String::new(),
            use_backup: false,
            backup: None,
            settings_error: String::new(),
            #[cfg(feature = "shots")]
            shots: shots::Shots::from_env(),
        };
        app.list_releases(&cc.egui_ctx);
        app
    }

    fn list_releases(&mut self, ctx: &egui::Context) {
        let (tell, news) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tell.send(release::list());
            ctx.request_repaint();
        });
        self.releases = None;
        self.listing = Some(news);
    }

    /// Takes what the threads have to say.
    fn news(&mut self, ctx: &egui::Context) {
        if let Some(r) = self.listing.as_ref().and_then(|l| l.try_recv().ok()) {
            self.listing = None;
            self.releases = Some(r);
            if self.version.is_none() {
                self.version = self.newest();
            }
        }
        if let Ok(newer) = self.asking.try_recv() {
            self.newer = newer;
        }
        while let Ok(found) = self.looking.try_recv() {
            self.drives = found;
            // One pulled out is not chosen any more, unless it is being
            // written, when it is not seen as it was.
            if self.work.is_none()
                && let (Ok(all), Some(d)) = (&self.drives, &self.drive)
                && !all.iter().any(|i| i.path == d.path && i.bytes == d.bytes)
            {
                self.drive = None;
                if matches!(self.panel, Some(Panel::Settings | Panel::Confirm)) {
                    self.panel = None;
                }
            }
        }
        if let Some(r) = self.checking.as_ref().and_then(|c| c.try_recv().ok()) {
            self.checking = None;
            match r {
                Ok(v) => {
                    self.version = Some(v);
                    self.panel = None;
                }
                Err(e) => self.file_error = words(&e),
            }
        }
        let mut next = None;
        match &mut self.work {
            Some(Work::Downloading {
                done, news, far, ..
            }) => {
                while let Ok(n) = far.try_recv() {
                    *done = n;
                }
                match news.try_recv() {
                    Ok(Ok(zip)) => next = Some(self.start_writing(zip, ctx)),
                    Ok(Err(e)) if e == job::CANCELLED => {
                        self.work = None;
                    }
                    Ok(Err(e)) => next = Some(Work::Failed(words(&e))),
                    Err(_) => {}
                }
            }
            Some(Work::Writing { running, last }) => {
                while let Ok(p) = running.progress.try_recv() {
                    match p {
                        Progress::Done => next = Some(Work::Done),
                        Progress::Failed(e) => next = Some(Work::Failed(words(&e))),
                        p => *last = p,
                    }
                }
            }
            _ => {}
        }
        if let Some(n) = next {
            self.work = Some(n);
        }
    }

    /// The newest finished version.
    fn newest(&self) -> Option<Version> {
        let list = self.releases.as_ref()?.as_ref().ok()?;
        let newest = list.iter().find(|r| !r.test)?;
        Some(Version::Release(newest.clone()))
    }

    fn start(&mut self, ctx: &egui::Context) {
        self.panel = None;
        self.work = Some(match self.version.clone() {
            Some(Version::File { path, .. }) => self.start_writing(path, ctx),
            Some(Version::Release(r)) => {
                let (tell, news) = channel();
                let (tell_far, far) = channel();
                let stop = Arc::new(AtomicBool::new(false));
                let (ctx, stopped, total) = (ctx.clone(), stop.clone(), r.bytes);
                std::thread::spawn(move || {
                    let folder = std::env::temp_dir().join("paritas-installer");
                    let got = release::download(&r, &folder, &|n| {
                        let _ = tell_far.send(n);
                        ctx.request_repaint();
                        !stopped.load(Ordering::SeqCst)
                    });
                    let _ = tell.send(got);
                    ctx.request_repaint();
                });
                Work::Downloading {
                    done: 0,
                    total,
                    news,
                    far,
                    stop,
                }
            }
            None => return,
        });
    }

    fn start_writing(&self, zip: PathBuf, ctx: &egui::Context) -> Work {
        let (Some(mode), Some(drive)) = (self.mode, &self.drive) else {
            return Work::Failed("Choose the drive again.".into());
        };
        let password = match mode {
            Mode::Fresh => match job::hash_password(&self.password) {
                Ok(h) => Some(h),
                Err(e) => return Work::Failed(words(&e)),
            },
            Mode::Recovery => None,
        };
        let job = Job {
            release: zip,
            drive: drive.path.clone(),
            drive_bytes: drive.bytes,
            mode,
            backup: self.backup.clone().filter(|_| self.use_backup),
            hostname: self.hostname.trim().into(),
            timezone: self.timezone.trim().into(),
            ssh_key: self.ssh_key.trim().into(),
            password,
        };
        let ctx = ctx.clone();
        match elevate::start(&job, move || ctx.request_repaint()) {
            Ok(running) => Work::Writing {
                running,
                last: Progress::Writing { done: 0, total: 0 },
            },
            Err(e) => Work::Failed(words(&e)),
        }
    }

    fn ready(&self) -> bool {
        self.mode.is_some() && self.version.is_some() && self.drive.is_some()
    }

    // ----- The three choices -----

    fn main_view(&mut self, ui: &mut Ui) {
        let area = ui.max_rect();
        background(ui, area);
        let center = area.center().x;
        logo(ui, pos2(center - 124.0, 95.0), 54.0);
        ui.painter().text(
            pos2(center - 78.0, 82.0),
            Align2::LEFT_CENTER,
            "Paritas Installer",
            FontId::proportional(31.0),
            Color32::WHITE,
        );
        ui.painter().text(
            pos2(center - 77.0, 111.0),
            Align2::LEFT_CENTER,
            "Makes the USB drive your server starts from",
            FontId::proportional(14.5),
            PALE,
        );

        let kind = match self.mode {
            Some(Mode::Fresh) => "Fresh Install".to_string(),
            Some(Mode::Recovery) => "Recovery Drive".to_string(),
            None => "Choose type".to_string(),
        };
        let version = self
            .version
            .as_ref()
            .map_or("Choose version".to_string(), Version::name);
        let drive = self.drive.as_ref().map_or("Choose drive".to_string(), |d| {
            format!("{}\n{}", d.name, size(d.bytes))
        });
        let width = 220.0;
        let gap = 24.0;
        let left = center - (width * 3.0 + gap * 2.0) / 2.0;
        let choices = [
            ("TYPE", kind, self.mode.is_some(), Panel::Kind),
            ("VERSION", version, self.version.is_some(), Panel::Version),
            ("USB DRIVE", drive, self.drive.is_some(), Panel::Drive),
        ];
        let idle = self.work.is_none();
        for (i, (label, text, chosen, panel)) in choices.into_iter().enumerate() {
            let x = left + i as f32 * (width + gap);
            ui.painter().text(
                pos2(x + width / 2.0, 208.0),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(13.0),
                PALE,
            );
            let rect = Rect::from_min_size(pos2(x, 224.0), vec2(width, 58.0));
            if choice(ui, rect, &text, chosen, idle).clicked() {
                self.file_error.clear();
                self.panel = Some(panel);
            }
        }
        match self.work {
            Some(_) => self.work_view(ui),
            None => {
                let next = Rect::from_min_size(
                    pos2(left + 3.0 * width + 2.0 * gap - 130.0, 372.0),
                    vec2(130.0, 46.0),
                );
                if big_button(ui, next, "Next", self.ready()).clicked() {
                    self.settings_error.clear();
                    self.panel = Some(Panel::Settings);
                }
            }
        }
        ui.painter().text(
            pos2(area.right() - 14.0, area.bottom() - 14.0),
            Align2::RIGHT_BOTTOM,
            concat!("v", env!("CARGO_PKG_VERSION")),
            FontId::proportional(11.5),
            PALE.gamma_multiply(0.6),
        );
        if let Some(v) = &self.newer {
            let text = format!("Version {v} of this program is available: get it");
            let at = Rect::from_min_size(
                pos2(area.left() + 14.0, area.bottom() - 36.0),
                vec2(430.0, 24.0),
            );
            let link = RichText::new(text).size(13.0).color(Color32::WHITE);
            let link = egui::Label::new(link.underline()).sense(egui::Sense::click());
            let mut place = ui.new_child(egui::UiBuilder::new().max_rect(at));
            let r = place
                .add(link)
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(release::OWN_PAGE);
            if r.clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(release::OWN_PAGE));
            }
        }
    }

    // ----- Under way, and its end -----

    fn work_view(&mut self, ui: &mut Ui) {
        let rect =
            Rect::from_center_size(pos2(ui.max_rect().center().x, 388.0), vec2(708.0, 130.0));
        let mut stop = false;
        let mut again = false;
        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| match &self.work {
            Some(Work::Done | Work::Failed(_)) | None => {}
            Some(w) => {
                let (what, done, total) = match w {
                    Work::Downloading { done, total, .. } => ("Downloading", *done, *total),
                    Work::Writing { last, .. } => match last {
                        Progress::Checking { done, total } => {
                            ("Checking what was written", *done, *total)
                        }
                        Progress::Writing { total: 0, .. } => ("Waiting for permission", 0, 0),
                        Progress::Writing { done, total } => ("Writing", *done, *total),
                        _ => ("Finishing", 1, 1),
                    },
                    _ => ("", 0, 0),
                };
                let part = if total > 0 {
                    done as f32 / total as f32
                } else {
                    0.0
                };
                let text = if total > 0 {
                    format!("{what}… {:.0}%", part * 100.0)
                } else {
                    format!("{what}…")
                };
                ui.label(RichText::new(text).size(16.0).color(Color32::WHITE));
                ui.add_space(6.0);
                let (bar, r) = ui.allocate_exact_size(vec2(708.0, 10.0), Sense::hover());
                ui.painter().rect_filled(bar, 5.0, DEEP);
                let mut full = bar;
                full.set_width((708.0 * part.clamp(0.0, 1.0)).max(if part > 0.0 {
                    10.0
                } else {
                    0.0
                }));
                ui.painter().rect_filled(full, 5.0, AMBER);
                r.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::ProgressIndicator, true, what)
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let note = match w {
                        Work::Downloading { .. } => "The drive is not touched yet.",
                        _ => "Leave the drive plugged in.",
                    };
                    ui.label(RichText::new(note).size(13.5).color(PALE));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        stop = plain(ui, "Cancel").clicked();
                    });
                });
            }
        });
        if stop {
            match &self.work {
                Some(Work::Downloading { stop, .. }) => stop.store(true, Ordering::SeqCst),
                Some(Work::Writing { running, .. }) => running.cancel(),
                _ => {}
            }
        }
        let (title, lines): (&str, Vec<String>) = match &self.work {
            Some(Work::Done) => (
                "Your drive is ready",
                match (self.mode, self.use_backup && self.backup.is_some()) {
                    (Some(Mode::Recovery), false) => vec![
                        "Take it out and plug it into your server, in place of the old one, with the array's disks connected.".into(),
                        "Turn the server on and leave it: it finds the newest backup of its settings on the array, puts it on this drive, and restarts by itself. That takes a few minutes.".into(),
                        "Do not choose a password on its web page before then: that tells it that you are setting it up afresh.".into(),
                    ],
                    (Some(Mode::Recovery), true) => vec![
                        "Take it out and plug it into your server, in place of the old one, with the array's disks connected.".into(),
                        "Turn the server on: it starts with the settings of the backup, passwords and all.".into(),
                    ],
                    _ => vec![
                        "Take it out, plug it into your server, and choose it as the drive to start from (often F2, F11, F12 or Del while the server turns on).".into(),
                        format!(
                            "Then open https://{}.local on this computer and log in with your password. The browser warns about its certificate the first time.",
                            if self.hostname.trim().is_empty() { "paritas" } else { self.hostname.trim() }
                        ),
                    ],
                },
            ),
            Some(Work::Failed(why)) => ("The drive was not made", vec![why.clone()]),
            _ => return,
        };
        let failed = matches!(self.work, Some(Work::Failed(_)));
        let closed = sheet(ui, title, 540.0, if failed { 230.0 } else { 320.0 }, |ui| {
            for l in lines {
                ui.label(RichText::new(l).size(15.0));
                ui.add_space(8.0);
            }
            footer(ui, |ui| {
                if primary(ui, if failed { "OK" } else { "Finish" }, true).clicked() {
                    again = true;
                }
            });
        });
        if again || closed {
            self.work = None;
            self.drive = None;
            if !failed {
                self.password.clear();
                self.again.clear();
            }
        }
    }

    // ----- The lists -----

    fn panel_view(&mut self, ui: &mut Ui) {
        let Some(panel) = self.panel else {
            return;
        };
        let closed = match panel {
            Panel::Kind => self.kinds(ui),
            Panel::Version => self.versions(ui),
            Panel::Drive => self.drives_list(ui),
            Panel::Settings => self.settings(ui),
            Panel::Confirm => self.confirm(ui),
        };
        if closed && self.panel == Some(panel) {
            self.panel = None;
        }
    }

    fn kinds(&mut self, ui: &mut Ui) -> bool {
        sheet(ui, "What is the drive for?", 620.0, 290.0, |ui| {
            for (mode, icon, title, text) in [
                (
                    Mode::Fresh,
                    Icon::Sparkle,
                    "Fresh Install",
                    "A new server, or starting over. You set it up on its web page.",
                ),
                (
                    Mode::Recovery,
                    Icon::Restore,
                    "Recovery Drive",
                    "Your server's USB drive is lost or failing: a new one, with the server's settings put back. The array and its files are not touched.",
                ),
            ] {
                if item(ui, icon, title, text, None, self.mode == Some(mode)).clicked() {
                    self.mode = Some(mode);
                    self.panel = None;
                }
            }
        })
    }

    fn versions(&mut self, ui: &mut Ui) -> bool {
        let mut retry = false;
        let mut pick = false;
        let mut development = self.development;
        let closed = sheet(ui, "Which version?", 620.0, 420.0, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .max_height(ui.available_height() - 34.0)
                .show(ui, |ui| {
                    match &self.releases {
                        None => {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label("Looking for versions…");
                            });
                        }
                        Some(Err(e)) => {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new(words(e)).color(MUTED));
                                retry = ui.link("Try again").clicked();
                            });
                        }
                        Some(Ok(list)) => {
                            let finished = list.iter().any(|r| !r.test);
                            if list.is_empty() || !(finished || self.development) {
                                let text = if list.is_empty() {
                                    "No versions are published yet."
                                } else {
                                    "No finished version is published yet, only development versions."
                                };
                                ui.label(RichText::new(text).color(MUTED));
                                ui.add_space(8.0);
                            }
                            let newest = list.iter().position(|r| !r.test);
                            let shown = |r: &Release| self.development || !r.test;
                            for (i, r) in list.iter().enumerate().filter(|(_, r)| shown(r)) {
                                let chosen = self.version == Some(Version::Release(r.clone()));
                                let tag = if r.test {
                                    Some("Development")
                                } else {
                                    (newest == Some(i)).then_some("Newest")
                                };
                                let text =
                                    format!("Published {} · {} to download", r.date, size(r.bytes));
                                if item(
                                    ui,
                                    Icon::Disc,
                                    &format!("Paritas OS {}", r.version),
                                    &text,
                                    tag,
                                    chosen,
                                )
                                .clicked()
                                {
                                    self.version = Some(Version::Release(r.clone()));
                                    self.panel = None;
                                }
                            }
                        }
                    }
                    ui.add_space(4.0);
                    let text = if self.checking.is_some() {
                        "Checking it…"
                    } else {
                        "A release you downloaded: paritas-<version>.zip"
                    };
                    let chosen = matches!(self.version, Some(Version::File { .. }));
                    if item(ui, Icon::File, "Use a File…", text, None, chosen).clicked()
                        && self.checking.is_none()
                    {
                        pick = true;
                    }
                    error(ui, &self.file_error);
                });
            footer(ui, |ui| {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.checkbox(&mut development, "Show development versions");
                    if development {
                        let note = "For trying things out, not for a server you rely on.";
                        ui.label(RichText::new(note).size(12.5).color(MUTED));
                    }
                });
            });
        });
        if development != self.development {
            self.development = development;
            // One no longer listed is no longer chosen.
            let hidden = matches!(&self.version, Some(Version::Release(r)) if r.test);
            if hidden && !development {
                self.version = self.newest();
            }
        }
        if retry {
            self.list_releases(ui.ctx());
        }
        if pick {
            self.file_error.clear();
            let file = rfd::FileDialog::new()
                .set_title("Paritas OS release")
                .add_filter("Paritas OS release", &["zip"])
                .pick_file();
            if let Some(path) = file {
                let (tell, news) = channel();
                let ctx = ui.ctx().clone();
                std::thread::spawn(move || {
                    let _ = tell.send(release::open(&path).map(|o| Version::File {
                        path,
                        version: o.version,
                    }));
                    ctx.request_repaint();
                });
                self.checking = Some(news);
            }
        }
        closed
    }

    fn drives_list(&mut self, ui: &mut Ui) -> bool {
        sheet(ui, "Which USB drive?", 620.0, 400.0, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| match &self.drives {
                    Err(e) => error(ui, &words(e)),
                    Ok(list) if list.is_empty() => {
                        ui.add_space(70.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("Plug in a USB drive of 8 GB or more").size(17.0),
                            );
                            ui.add_space(4.0);
                            ui.label(RichText::new("It shows here by itself.").color(MUTED));
                        });
                    }
                    Ok(list) => {
                        for d in list {
                            let small = d.bytes < LEAST;
                            let mut text = size(d.bytes);
                            if !d.places.is_empty() {
                                text += &format!(" · {}", d.places.join(", "));
                            }
                            if small {
                                text += " · Too small: 8 GB or more is needed";
                            }
                            let tag = (d.bytes > LARGE).then_some("Large");
                            let chosen = self.drive.as_ref() == Some(d);
                            if row(ui, Icon::Stick, &d.name, &text, tag, chosen, !small).clicked() {
                                self.drive = Some(d.clone());
                                self.panel = None;
                            }
                        }
                    }
                });
        })
    }

    // ----- The settings, and the last question -----

    fn settings(&mut self, ui: &mut Ui) -> bool {
        if self.mode == Some(Mode::Recovery) {
            return self.recovery(ui);
        }
        let mut go = false;
        let closed = sheet(ui, "Settings to start with", 620.0, 460.0, |ui| {
            pair(
                ui,
                |ui| {
                    field(ui, "Server name", "Found at this name.local", |ui| {
                        line(ui, &mut self.hostname, "paritas", false)
                    });
                },
                |ui| {
                    field(ui, "Time zone", "Such as Europe/London", |ui| {
                        line(ui, &mut self.timezone, "UTC", false)
                    });
                },
            );
            pair(
                ui,
                |ui| {
                    field(ui, "Password", "At least 8 characters", |ui| {
                        line(ui, &mut self.password, "", true)
                    });
                },
                |ui| {
                    field(ui, "Password again", "", |ui| {
                        line(ui, &mut self.again, "", true)
                    });
                },
            );
            let note = "It opens the server's web page, and its own screen as root. Nobody else can \
                        choose one first. Only its hash goes on the drive.";
            ui.label(RichText::new(note).size(12.5).color(MUTED));
            ui.add_space(9.0);
            field(
                ui,
                "SSH key",
                "Optional: a public key that may log in as root from a terminal",
                |ui| line(ui, &mut self.ssh_key, "ssh-ed25519 AAAA…", false),
            );
            error(ui, &self.settings_error);
            footer(ui, |ui| {
                go = primary(ui, "Next", true).clicked();
            });
        });
        if go {
            let zone = self.timezone.trim();
            let plain = zone
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "/_+-".contains(c));
            self.settings_error = match job::check_hostname(self.hostname.trim())
                .and_then(|()| job::check_password(&self.password))
                .and_then(|()| match self.password == self.again {
                    true => Ok(()),
                    false => Err("The two passwords differ.".to_string()),
                })
                .and_then(|()| job::check_ssh_key(self.ssh_key.trim()))
            {
                Err(e) => e,
                Ok(()) if !plain => "A time zone looks like Europe/London.".into(),
                Ok(()) => {
                    self.panel = Some(Panel::Confirm);
                    String::new()
                }
            };
        }
        closed
    }

    fn recovery(&mut self, ui: &mut Ui) -> bool {
        let mut go = false;
        let mut pick = false;
        let closed = sheet(ui, "Where are the server's settings?", 620.0, 390.0, |ui| {
            if item(ui, Icon::Array, "On the Array", "The server keeps backups of its settings on its disks. At its first start from this drive it puts the newest back by itself, and restarts.", Some("Easiest"), !self.use_backup).clicked() {
                self.use_backup = false;
                self.settings_error.clear();
            }
            let name = self
                .backup
                .as_ref()
                .and_then(|b| b.file_name())
                .map(|n| n.to_string_lossy().into_owned());
            let text = name.unwrap_or("One you downloaded, from Settings › Boot Disk on the server's web page: it is put on the drive now.".into());
            if item(
                ui,
                Icon::File,
                "In a Backup File…",
                &text,
                None,
                self.use_backup,
            )
            .clicked()
            {
                pick = true;
            }
            error(ui, &self.settings_error);
            footer(ui, |ui| {
                go = primary(ui, "Next", !self.use_backup || self.backup.is_some()).clicked();
            });
        });
        if pick {
            let file = rfd::FileDialog::new()
                .set_title("Backup of the server's settings")
                .add_filter("Backup", &["tar"])
                .pick_file();
            if let Some(path) = file {
                match job::read_backup(&path) {
                    Ok(_) => {
                        self.backup = Some(path);
                        self.use_backup = true;
                        self.settings_error.clear();
                    }
                    Err(e) => self.settings_error = words(&e),
                }
            }
        }
        if go {
            self.panel = Some(Panel::Confirm);
        }
        closed
    }

    fn confirm(&mut self, ui: &mut Ui) -> bool {
        let Some(d) = self.drive.clone() else {
            return true;
        };
        let mut answer = None;
        let closed = sheet(ui, "Erase this drive?", 520.0, 290.0, |ui| {
            Frame::new()
                .fill(HOVER)
                .corner_radius(8)
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(&d.name).size(17.0).strong());
                    let mut text = size(d.bytes);
                    if !d.places.is_empty() {
                        text += &format!(" · {}", d.places.join(", "));
                    }
                    ui.label(RichText::new(text).color(MUTED));
                });
            ui.add_space(10.0);
            ui.label(RichText::new("Everything on it will be gone for good.").size(15.5));
            if d.bytes > LARGE {
                ui.add_space(4.0);
                ui.label(RichText::new("It is much larger than most USB sticks: make sure that it is not a disk with your files on it.").color(RED));
            }
            footer(ui, |ui| {
                if danger(ui, "Erase and Write").clicked() {
                    answer = Some(true);
                }
                if plain_dark(ui, "Cancel").clicked() {
                    answer = Some(false);
                }
            });
        });
        if answer == Some(true) {
            self.start(ui.ctx());
        }
        closed || answer == Some(false)
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.news(ctx);
        // The window stays until the drive is whole, or cancelled.
        let writing = matches!(self.work, Some(Work::Writing { .. }));
        if writing && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        egui::CentralPanel::default()
            .frame(Frame::new())
            .show(ctx, |ui| {
                self.main_view(ui);
                self.panel_view(ui);
            });
        #[cfg(feature = "shots")]
        shots::step(self, ctx);
    }
}

// ----- How it looks -----

fn style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);
    ctx.style_mut(|s| {
        s.visuals.override_text_color = Some(INK);
        s.visuals.hyperlink_color = NAVY;
        s.visuals.selection.bg_fill = Color32::from_rgb(0xbf, 0xd6, 0xf2);
        s.visuals.selection.stroke = Stroke::new(1.0_f32, NAVY);
        s.visuals.extreme_bg_color = Color32::WHITE;
        s.visuals.widgets.inactive.bg_stroke =
            Stroke::new(1.0_f32, Color32::from_rgb(0xa5, 0xae, 0xba));
        s.visuals.widgets.noninteractive.fg_stroke.color = INK;
        for (style, size) in [
            (egui::TextStyle::Body, 14.5),
            (egui::TextStyle::Button, 15.0),
            (egui::TextStyle::Small, 12.5),
        ] {
            s.text_styles.insert(style, FontId::proportional(size));
        }
    });
}

fn background(ui: &Ui, area: Rect) {
    let mut mesh = egui::Mesh::default();
    for (p, c) in [
        (area.left_top(), NAVY),
        (area.right_top(), NAVY),
        (area.left_bottom(), DEEP),
        (area.right_bottom(), DEEP),
    ] {
        mesh.colored_vertex(p, c);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    ui.painter().add(Shape::mesh(mesh));
}

/// The program's mark, as in `assets/icon.svg`: the project's three bars,
/// the parity one in amber, and a ribbon with a download arrow.
fn logo(ui: &Ui, center: Pos2, side: f32) {
    let u = side / 32.0;
    let at = center - Vec2::splat(side / 2.0);
    ui.painter().rect_filled(
        Rect::from_min_size(at, Vec2::splat(side)),
        7.0 * u,
        Color32::from_rgb(0x2c, 0x50, 0x80),
    );
    for (y, wide, c) in [(7.0, 11.0, PALE), (14.0, 18.0, PALE), (21.0, 18.0, AMBER)] {
        ui.painter().rect_filled(
            Rect::from_min_size(at + vec2(7.0, y) * u, vec2(wide, 4.0) * u),
            1.5 * u,
            c,
        );
    }
    let shape = |points: &[(f32, f32)], c: Color32| {
        let points = points.iter().map(|(x, y)| at + vec2(*x, *y) * u).collect();
        ui.painter()
            .add(Shape::convex_polygon(points, c, Stroke::NONE));
    };
    // The ribbon's corner is the mark's own.
    let mut ribbon = vec![(20.0, 0.0)];
    ribbon.extend((0..=12).map(|i| {
        let a = f32::from(i as u8) / 12.0 * std::f32::consts::FRAC_PI_2;
        (25.0 + 7.0 * a.sin(), 7.0 - 7.0 * a.cos())
    }));
    ribbon.extend([(32.0, 9.0), (26.0, 12.6), (20.0, 9.0)]);
    shape(&ribbon, AMBER);
    let ink = Color32::from_rgb(0x1f, 0x3a, 0x5f);
    shape(&[(25.0, 2.5), (27.0, 2.5), (27.0, 6.2), (25.0, 6.2)], ink);
    shape(&[(22.7, 6.0), (29.3, 6.0), (26.0, 9.4)], ink);
}

fn focus_ring(ui: &Ui, r: &egui::Response, rect: Rect, colour: Color32) {
    if r.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(3.0),
            10.0,
            Stroke::new(2.0_f32, colour),
            StrokeKind::Outside,
        );
    }
}

/// One of the three choices.
fn choice(ui: &mut Ui, rect: Rect, text: &str, chosen: bool, on: bool) -> egui::Response {
    let r = ui.allocate_rect(rect, if on { Sense::click() } else { Sense::hover() });
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, on, text));
    let mut fill = if r.hovered() && on {
        HOVER
    } else {
        Color32::WHITE
    };
    if !on {
        fill = fill.gamma_multiply(0.75);
    }
    ui.painter().rect_filled(rect, 8.0, fill);
    focus_ring(ui, &r, rect, AMBER);
    let mut job = egui::text::LayoutJob::simple(
        text.to_string(),
        FontId::proportional(if chosen { 15.5 } else { 16.0 }),
        if chosen { INK } else { NAVY },
        rect.width() - 24.0,
    );
    job.wrap.max_rows = 2;
    job.wrap.break_anywhere = false;
    job.halign = Align::Center;
    let galley = ui.fonts(|f| f.layout_job(job));
    let at = pos2(rect.center().x, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, INK);
    r
}

/// A button of `least` or as wide as its text needs.
fn button_of(
    ui: &mut Ui,
    text: &str,
    (fill, ink, ring): (Color32, Color32, Color32),
    on: bool,
    least: Vec2,
) -> egui::Response {
    let words = ui.fonts(|f| f.layout_no_wrap(text.into(), FontId::proportional(15.5), ink));
    let wide = vec2((words.size().x + 32.0).max(least.x), least.y);
    let sense = if on { Sense::click() } else { Sense::hover() };
    let (rect, r) = ui.allocate_exact_size(wide, sense);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, on, text));
    let part = match (on, r.is_pointer_button_down_on(), r.hovered()) {
        (false, ..) => 0.45,
        (_, true, _) => 0.8,
        (.., true) => 0.9,
        _ => 1.0,
    };
    ui.painter()
        .rect_filled(rect, 8.0, fill.gamma_multiply(part));
    ui.painter()
        .galley(rect.center() - words.size() / 2.0, words, ink);
    focus_ring(ui, &r, rect, ring);
    r
}

fn button(ui: &mut Ui, text: &str, fill: Color32, ink: Color32, on: bool) -> egui::Response {
    button_of(ui, text, (fill, ink, NAVY), on, vec2(112.0, 40.0))
}

fn big_button(ui: &mut Ui, rect: Rect, text: &str, on: bool) -> egui::Response {
    ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
        button_of(ui, text, (AMBER, INK, Color32::WHITE), on, rect.size())
    })
    .inner
}

/// A sheet's buttons, at its foot: the first given is on the right.
fn footer(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    let all = ui.max_rect();
    let rect = Rect::from_min_max(pos2(all.left(), all.bottom() - 40.0), all.max);
    let build = UiBuilder::new()
        .max_rect(rect)
        .layout(Layout::right_to_left(Align::Center));
    ui.scope_builder(build, content);
}

fn primary(ui: &mut Ui, text: &str, on: bool) -> egui::Response {
    button(ui, text, NAVY, Color32::WHITE, on)
}

fn danger(ui: &mut Ui, text: &str) -> egui::Response {
    button(ui, text, RED, Color32::WHITE, true)
}

fn plain_dark(ui: &mut Ui, text: &str) -> egui::Response {
    button(ui, text, Color32::from_rgb(0xe8, 0xed, 0xf3), INK, true)
}

/// On the dark background.
fn plain(ui: &mut Ui, text: &str) -> egui::Response {
    button(
        ui,
        text,
        Color32::from_rgb(0x36, 0x57, 0x85),
        Color32::WHITE,
        true,
    )
}

fn error(ui: &mut Ui, text: &str) {
    if !text.is_empty() {
        ui.add_space(6.0);
        ui.label(RichText::new(text).color(RED));
    }
}

fn hint(text: &str) -> RichText {
    RichText::new(text).color(Color32::from_rgb(0xa5, 0xae, 0xba))
}

/// Two fields side by side.
fn pair(ui: &mut Ui, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    ui.columns(2, |c| {
        left(&mut c[0]);
        right(&mut c[1]);
    });
}

/// A line to type in; what is typed in a `secret` one is not shown.
fn line(ui: &mut Ui, text: &mut String, example: &str, secret: bool) -> egui::Response {
    ui.add(
        TextEdit::singleline(text)
            .hint_text(hint(example))
            .password(secret)
            .desired_width(f32::INFINITY)
            .margin(vec2(10.0, 7.0)),
    )
}

fn field(ui: &mut Ui, label: &str, note: &str, edit: impl FnOnce(&mut Ui) -> egui::Response) {
    let l = ui.label(RichText::new(label).size(14.5).strong());
    edit(ui).labelled_by(l.id);
    ui.label(RichText::new(note).size(12.5).color(MUTED));
    ui.add_space(7.0);
}

/// A white sheet over the window; says whether it was closed.
fn sheet(ui: &mut Ui, title: &str, width: f32, height: f32, content: impl FnOnce(&mut Ui)) -> bool {
    let area = ui.max_rect();
    let mut closed = ui.input(|i| i.key_pressed(Key::Escape));
    // Nothing behind it is reached while it is there.
    egui::Area::new(Id::new("shade"))
        .fixed_pos(area.min)
        .order(egui::Order::Middle)
        .show(ui.ctx(), |ui| {
            ui.allocate_rect(area, Sense::click());
            ui.painter()
                .rect_filled(area, 0.0, Color32::from_black_alpha(120));
        });
    let rect = Rect::from_center_size(area.center(), vec2(width, height));
    egui::Area::new(Id::new("sheet"))
        .fixed_pos(rect.min)
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            ui.painter().rect_filled(rect, 12.0, Color32::WHITE);
            ui.scope_builder(UiBuilder::new().max_rect(rect.shrink(22.0)), |ui| {
                ui.set_min_size(rect.shrink(22.0).size());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(title).size(21.0).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (r, c) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
                        c.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Close")
                        });
                        if c.hovered() || c.has_focus() {
                            ui.painter().rect_filled(r, 6.0, HOVER);
                        }
                        let s = Stroke::new(1.8_f32, MUTED);
                        let x = r.shrink(9.0);
                        ui.painter()
                            .line_segment([x.left_top(), x.right_bottom()], s);
                        ui.painter()
                            .line_segment([x.right_top(), x.left_bottom()], s);
                        closed |= c.clicked();
                    });
                });
                ui.add_space(10.0);
                content(ui);
            });
        });
    closed
}

#[derive(Clone, Copy)]
enum Icon {
    Sparkle,
    Restore,
    Disc,
    File,
    Stick,
    Array,
}

fn draw(ui: &Ui, icon: Icon, c: Pos2) {
    let p = ui.painter();
    p.circle_filled(c, 20.0, Color32::from_rgb(0xe3, 0xec, 0xf7));
    let s = Stroke::new(2.0_f32, NAVY);
    let at = |x: f32, y: f32| c + vec2(x, y);
    let rect = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(at(x, y), vec2(w, h));
    match icon {
        Icon::Sparkle => {
            let star = [
                (0.0, -10.0),
                (2.6, -2.6),
                (10.0, 0.0),
                (2.6, 2.6),
                (0.0, 10.0),
                (-2.6, 2.6),
                (-10.0, 0.0),
                (-2.6, -2.6),
            ];
            // Two halves: only convex shapes are filled whole.
            for i in [0, 2, 4, 6] {
                let (a, b, d) = (star[(i + 7) % 8], star[i], star[(i + 1) % 8]);
                p.add(Shape::convex_polygon(
                    vec![at(a.0, a.1), at(b.0, b.1), at(d.0, d.1), c],
                    NAVY,
                    Stroke::NONE,
                ));
            }
        }
        Icon::Restore => {
            let arc: Vec<Pos2> = (0..=24)
                .map(|i| {
                    let a = (-150.0 + 290.0 * i as f32 / 24.0f32).to_radians();
                    at(8.5 * a.cos(), 8.5 * a.sin())
                })
                .collect();
            p.add(Shape::line(arc, s));
            p.add(Shape::convex_polygon(
                vec![at(-12.5, -5.5), at(-3.6, -4.6), at(-9.6, 2.0)],
                NAVY,
                Stroke::NONE,
            ));
        }
        Icon::Disc => {
            p.circle_stroke(c, 9.5, s);
            p.circle_stroke(c, 3.0, s);
        }
        Icon::File => {
            p.add(Shape::closed_line(
                vec![
                    at(-7.0, -10.0),
                    at(2.0, -10.0),
                    at(7.0, -5.0),
                    at(7.0, 10.0),
                    at(-7.0, 10.0),
                ],
                s,
            ));
            p.line_segment([at(-3.0, 1.0), at(3.0, 1.0)], s);
            p.line_segment([at(-3.0, 5.0), at(3.0, 5.0)], s);
        }
        Icon::Stick => {
            p.rect_stroke(rect(-6.0, -4.0, 12.0, 15.0), 2.0, s, StrokeKind::Middle);
            p.rect_stroke(rect(-4.0, -11.0, 8.0, 7.0), 0.0, s, StrokeKind::Middle);
        }
        Icon::Array => {
            for (y, colour) in [(-8.5, NAVY), (-1.8, NAVY), (4.9, AMBER)] {
                p.rect_filled(rect(-9.0, y, 18.0, 4.2), 1.5, colour);
            }
        }
    }
}

/// A row to choose, with a word beside its name if there is one.
fn item(
    ui: &mut Ui,
    icon: Icon,
    title: &str,
    text: &str,
    tag: Option<&str>,
    chosen: bool,
) -> egui::Response {
    row(ui, icon, title, text, tag, chosen, true)
}

/// The same, which cannot be chosen unless `on`.
fn row(
    ui: &mut Ui,
    icon: Icon,
    title: &str,
    text: &str,
    tag: Option<&str>,
    chosen: bool,
    on: bool,
) -> egui::Response {
    let width = ui.available_width() - 2.0;
    let muted = if on {
        MUTED
    } else {
        Color32::from_rgb(0x9a, 0xa4, 0xb2)
    };
    let words = ui.fonts(|f| {
        f.layout(
            text.to_string(),
            FontId::proportional(13.5),
            muted,
            width - 92.0,
        )
    });
    let height = (words.size().y + 42.0).max(66.0);
    let (rect, r) = ui.allocate_exact_size(
        vec2(width, height),
        if on { Sense::click() } else { Sense::hover() },
    );
    r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, on, chosen, title));
    let fill = if on && (r.hovered() || r.has_focus()) {
        HOVER
    } else {
        Color32::WHITE
    };
    ui.painter().rect_filled(rect, 8.0, fill);
    let edge = if chosen {
        Stroke::new(2.0_f32, NAVY)
    } else {
        Stroke::new(1.0_f32, LINE)
    };
    ui.painter()
        .rect_stroke(rect, 8.0, edge, StrokeKind::Inside);
    draw(ui, icon, pos2(rect.left() + 34.0, rect.center().y));
    let name = ui.painter().text(
        pos2(rect.left() + 68.0, rect.top() + 12.0),
        Align2::LEFT_TOP,
        title,
        FontId::proportional(16.5),
        if on { INK } else { muted },
    );
    if let Some(tag) = tag {
        let g = ui.fonts(|f| f.layout_no_wrap(tag.to_string(), FontId::proportional(12.0), NAVY));
        let at = pos2(name.right() + 10.0, name.center().y);
        let pill = Rect::from_min_size(at - vec2(0.0, 9.5), vec2(g.size().x + 14.0, 19.0));
        ui.painter()
            .rect_filled(pill, 9.5, Color32::from_rgb(0xfb, 0xe6, 0xbd));
        ui.painter().galley(pill.center() - g.size() / 2.0, g, NAVY);
    }
    ui.painter()
        .galley(pos2(rect.left() + 68.0, rect.top() + 33.0), words, muted);
    ui.add_space(8.0);
    r
}

/// Pictures of every step, to look at after a change (see AGENTS.md):
/// `PARITAS_SHOTS=folder cargo run --features shots`.
#[cfg(feature = "shots")]
mod shots {
    use super::*;

    pub struct Shots {
        folder: PathBuf,
        at: usize,
        wait: u32,
    }

    impl Shots {
        pub fn from_env() -> Option<Shots> {
            Some(Shots {
                folder: std::env::var_os("PARITAS_SHOTS")?.into(),
                at: 0,
                wait: 0,
            })
        }
    }

    /// With `PARITAS_AUTO` (a release's zip, a drive as it is named and its
    /// size, separated by `|`): makes a Fresh Install of it as someone at
    /// the window would, and saves how each stage looks in `PARITAS_SHOTS`.
    /// It erases that drive: for one set aside for tests.
    fn auto(app: &mut App, ctx: &egui::Context, s: &mut Shots, what: &str) {
        ctx.request_repaint_after(Duration::from_millis(100));
        s.wait += 1;
        let parts: Vec<&str> = what.split('|').collect();
        let [zip, path, bytes] = parts[..] else {
            panic!("PARITAS_AUTO: zip|drive|bytes");
        };
        let drive = app.drives.as_ref().ok().and_then(|all| {
            let same = |d: &&Info| d.path == path && d.bytes.to_string() == bytes;
            all.iter().find(same).cloned()
        });
        if s.at == 0 && drive.is_some() {
            app.mode = Some(Mode::Fresh);
            app.drive = drive;
            app.password = "a test password".into();
            app.again = app.password.clone();
            app.version = release::open(std::path::Path::new(zip))
                .map(|o| Version::File {
                    path: zip.into(),
                    version: o.version,
                })
                .map_err(|e| println!("{e}"))
                .ok();
            app.start(ctx);
            (s.at, s.wait) = (1, 0);
        }
        let stage = match &app.work {
            Some(Work::Writing { last, .. }) => format!("{last:?}"),
            Some(Work::Done) => "Done".into(),
            Some(Work::Failed(e)) => format!("Failed: {e}"),
            _ => String::new(),
        };
        let ended = stage == "Done" || stage.starts_with("Failed");
        if s.at == 1 && (s.wait.is_multiple_of(50) || ended) {
            println!("{stage}");
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            if ended {
                (s.at, s.wait) = (2, 0);
            }
        }
        if let Some(image) = shot(ctx) {
            save(&image, &s.folder.join(format!("auto-{}.ppm", s.at)));
        }
        if s.at == 2 && s.wait > 30 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn shot(ctx: &egui::Context) -> Option<Arc<egui::ColorImage>> {
        ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        })
    }

    fn save(image: &egui::ColorImage, to: &std::path::Path) {
        let [w, h] = image.size;
        let mut out = format!("P6 {w} {h} 255\n").into_bytes();
        out.extend(image.pixels.iter().flat_map(|p| [p.r(), p.g(), p.b()]));
        let _ = std::fs::write(to, out);
    }

    pub fn step(app: &mut App, ctx: &egui::Context) {
        let Some(mut s) = app.shots.take() else {
            return;
        };
        if let Ok(what) = std::env::var("PARITAS_AUTO") {
            auto(app, ctx, &mut s, &what);
            app.shots = Some(s);
            return;
        }
        ctx.request_repaint();
        let stick = |name: &str, bytes, at: &str| Info {
            path: format!("shot-{name}"),
            name: name.into(),
            bytes,
            places: vec![at.into()],
        };
        let release = |version: &str, test| Release {
            version: version.into(),
            date: "2026-12-21".into(),
            test,
            url: String::new(),
            bytes: 490_000_000,
        };
        let sticks = vec![
            stick("Kingston DataTraveler", 62_000_000_000, "E:\\"),
            stick("Generic Flash Disk", 4_000_000_000, "F:\\"),
            stick("Acme Portable", 2_000_000_000_000, "G:\\"),
        ];
        app.drives = Ok(sticks.clone());
        app.looking = channel().1;
        app.listing = None;
        app.asking = channel().1;
        app.releases = Some(Ok(vec![
            release("0.9.9-rc.1", true),
            release("0.7.0", false),
        ]));
        #[allow(clippy::type_complexity)]
        let all: [(&str, fn(&mut App)); 12] = [
            ("1-start", |a| {
                a.version = None;
                a.newer = Some("0.2.0".into());
            }),
            ("2-type", |a| {
                a.newer = None;
                a.panel = Some(Panel::Kind);
            }),
            ("3-version", |a| {
                a.mode = Some(Mode::Fresh);
                a.panel = Some(Panel::Version);
            }),
            ("3b-development", |a| a.development = true),
            ("4-drive", |a| a.panel = Some(Panel::Drive)),
            ("5-chosen", |a| {
                a.panel = None;
                if let Some(Ok(r)) = &a.releases {
                    a.version = r.iter().find(|r| !r.test).cloned().map(Version::Release);
                }
                a.drive = a.drives.as_ref().ok().map(|d| d[0].clone());
            }),
            ("6-settings", |a| {
                a.panel = Some(Panel::Settings);
                a.password = "a made-up one".into();
                a.again = a.password.clone();
            }),
            ("7-recovery", |a| a.mode = Some(Mode::Recovery)),
            ("8-confirm", |a| {
                a.drive = a.drives.as_ref().ok().map(|d| d[2].clone());
                a.panel = Some(Panel::Confirm);
            }),
            ("9-writing", |a| {
                a.panel = None;
                a.work = Some(Work::Downloading {
                    done: 210_000_000,
                    total: 490_000_000,
                    news: Box::leak(Box::new(channel()))
                        .1
                        .try_iter()
                        .next()
                        .map_or_else(
                            || channel().1,
                            |r| {
                                let (t, n) = channel();
                                let _ = t.send(r);
                                n
                            },
                        ),
                    far: channel().1,
                    stop: Arc::default(),
                });
            }),
            ("a-done", |a| a.work = Some(Work::Done)),
            ("b-failed", |a| {
                a.work = Some(Work::Failed(words(
                    "a program is using the drive: close its files and windows, then try again",
                )))
            }),
        ];
        if s.wait == 0
            && let Some((_, set)) = all.get(s.at)
        {
            set(app);
        }
        s.wait += 1;
        if s.wait == 60 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        if let Some(image) = shot(ctx) {
            save(&image, &s.folder.join(format!("{}.ppm", all[s.at].0)));
            s.at += 1;
            s.wait = 0;
            if s.at == all.len() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        app.shots = Some(s);
    }
}
