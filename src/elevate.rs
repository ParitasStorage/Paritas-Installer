//! Writing to a drive needs an administrator, and the window does not: the
//! program starts itself again with the rights, as the system asks for them
//! (Windows' prompt, polkit, macOS' password window), to do only that. The
//! two speak through files in a folder only the user can get into: the job,
//! how far it is (a line each), and one that cancels it.

use crate::job::{self, CANCELLED, Job, Progress};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

/// The argument that makes the program the helper.
pub const WORKER: &str = "--worker";
const JOB: &str = "job.json";
const PROGRESS: &str = "progress";
const CANCEL: &str = "cancel";

/// A job under way.
pub struct Running {
    folder: PathBuf,
    pub progress: Receiver<Progress>,
}

impl Running {
    pub fn cancel(&self) {
        let _ = fs::write(self.folder.join(CANCEL), "");
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.cancel();
    }
}

fn private_folder() -> Result<PathBuf, String> {
    let mut id = [0u8; 8];
    getrandom::fill(&mut id).map_err(|e| format!("no randomness: {e}"))?;
    let folder =
        std::env::temp_dir().join(format!("paritas-installer-{}", crate::release::hex(&id)));
    // On Windows, the user's temporary folder is only theirs.
    #[cfg(not(unix))]
    let made = fs::DirBuilder::new().create(&folder);
    #[cfg(unix)]
    let made = {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(0o700).create(&folder)
    };
    made.map_err(|e| format!("{}: {e}", folder.display()))?;
    Ok(folder)
}

/// Starts `job` with an administrator's rights.
pub fn start(job: &Job, wake: impl Fn() + Send + 'static) -> Result<Running, String> {
    let folder = private_folder()?;
    let text = serde_json::to_vec(job).map_err(|e| e.to_string())?;
    let fail = |e: std::io::Error| format!("{}: {e}", folder.display());
    fs::write(folder.join(JOB), text).map_err(fail)?;
    fs::write(folder.join(PROGRESS), "").map_err(fail)?;
    let (tell, progress) = channel();
    let at = folder.clone();
    std::thread::spawn(move || {
        let (ended, end) = channel();
        let helper = at.clone();
        std::thread::spawn(move || ended.send(run_as_admin(&helper)));
        let mut lines = match fs::File::open(at.join(PROGRESS)) {
            Ok(f) => BufReader::new(f),
            Err(e) => {
                let _ = tell.send(Progress::Failed(e.to_string()));
                return;
            }
        };
        let mut line = String::new();
        let mut over: Option<Result<(), String>> = None;
        let last = loop {
            match lines.read_line(&mut line) {
                Ok(n) if n > 0 && line.ends_with('\n') => {
                    let p = serde_json::from_str::<Progress>(line.trim());
                    line.clear();
                    match p {
                        Ok(p @ (Progress::Done | Progress::Failed(_))) => break p,
                        Ok(p) => {
                            let _ = tell.send(p);
                            wake();
                        }
                        Err(_) => {}
                    }
                    continue;
                }
                // Part of a line, or nothing yet.
                _ => {}
            }
            // Ended, and everything it said was read.
            if let Some(result) = over {
                break Progress::Failed(match result {
                    Err(why) => why,
                    Ok(()) => "the writing stopped without saying why".into(),
                });
            }
            over = end.recv_timeout(Duration::from_millis(100)).ok();
        };
        let _ = tell.send(last);
        wake();
        // Its settings may be in there.
        std::thread::sleep(Duration::from_millis(500));
        let _ = fs::remove_dir_all(&at);
    });
    Ok(Running { folder, progress })
}

/// The helper: does the job in `folder`.
pub fn worker(folder: &Path) {
    // Made by the window before: never made here, so that no link put in
    // its place is followed to another file.
    let mut out = match fs::OpenOptions::new()
        .append(true)
        .open(folder.join(PROGRESS))
    {
        Ok(f) => f,
        Err(_) => return,
    };
    let mut say = |p: &Progress| {
        let text = serde_json::to_string(p).unwrap_or_default();
        let _ = out.write_all(format!("{text}\n").as_bytes());
    };
    let cancelled = || folder.join(CANCEL).exists() || !folder.exists();
    let result = (|| {
        let text = fs::read(folder.join(JOB)).map_err(|e| e.to_string())?;
        let job: Job = serde_json::from_slice(&text).map_err(|e| e.to_string())?;
        let mut drive = crate::drives::open(&job.drive)?;
        let mut told = Instant::now() - Duration::from_secs(1);
        job::run(&job, &mut *drive, &mut |p| {
            if told.elapsed() < Duration::from_millis(150) {
                return true;
            }
            told = Instant::now();
            say(&p);
            !cancelled()
        })
    })();
    say(&match result {
        Ok(()) => Progress::Done,
        Err(e) => Progress::Failed(e),
    });
}

const REFUSED: &str =
    "Writing to a drive needs an administrator's permission, which was not given.";

/// Runs the helper with an administrator's rights, until it ends.
#[cfg(windows)]
fn run_as_admin(folder: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError};
    use windows_sys::Win32::System::Threading::{INFINITE, WaitForSingleObject};
    use windows_sys::Win32::UI::Shell::{
        SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
    };
    let wide = |s: &std::ffi::OsStr| s.encode_wide().chain([0]).collect::<Vec<u16>>();
    let exe = wide(
        std::env::current_exe()
            .map_err(|e| e.to_string())?
            .as_os_str(),
    );
    let args = wide(format!("{WORKER} \"{}\"", folder.display()).as_ref());
    let verb = wide("runas".as_ref());
    // SAFETY: a plain structure, for which zeros are empty.
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = SEE_MASK_NOCLOSEPROCESS;
    info.lpVerb = verb.as_ptr();
    info.lpFile = exe.as_ptr();
    info.lpParameters = args.as_ptr();
    // SAFETY: the strings end in 0 and outlive the call; the process handle
    // it gives is this function's to close.
    unsafe {
        if ShellExecuteExW(&mut info) == 0 {
            // 1223: the prompt was answered with No.
            return Err(match GetLastError() {
                1223 => REFUSED.into(),
                e => std::io::Error::from_raw_os_error(e as i32).to_string(),
            });
        }
        if !info.hProcess.is_null() {
            WaitForSingleObject(info.hProcess, INFINITE);
            CloseHandle(info.hProcess);
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn run_as_admin(folder: &Path) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    // SAFETY: asks for the user's number.
    if unsafe { libc::geteuid() } == 0 {
        worker(folder);
        return Ok(());
    }
    let status = std::process::Command::new("pkexec")
        .arg(exe)
        .arg(WORKER)
        .arg(folder)
        .status()
        .map_err(|_| {
            "Writing to a drive needs an administrator, and this system has no way to ask for one \
             (pkexec): start Paritas Installer with sudo."
        })?;
    match status.code() {
        // Dismissed, or refused.
        Some(126 | 127) => Err(REFUSED.into()),
        _ => Ok(()),
    }
}

#[cfg(target_os = "macos")]
fn run_as_admin(folder: &Path) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    // The paths go in as arguments, never as part of the script.
    let script = "on run argv\n\
        do shell script quoted form of (item 1 of argv) & \" --worker \" & quoted form of (item 2 of argv) \
        with prompt \"Paritas Installer needs to write to the USB drive.\" with administrator privileges\n\
        end run";
    let out = std::process::Command::new("/usr/bin/osascript")
        .args(["-e", script])
        .arg(exe)
        .arg(folder)
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        return Ok(());
    }
    let why = String::from_utf8_lossy(&out.stderr);
    // -128: Cancel was pressed.
    Err(if why.contains("-128") {
        REFUSED.into()
    } else {
        why.trim().to_string()
    })
}

/// Words for why a job ended, for the window.
pub fn words(why: &str) -> String {
    if why == CANCELLED {
        return "Cancelled. The drive was erased, and is not usable as it is.".into();
    }
    let mut c = why.chars();
    let first = c.next().map(|c| c.to_uppercase().to_string());
    let mut text = first.unwrap_or_default() + c.as_str();
    if !text.ends_with('.') {
        text.push('.');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The helper says why it could not do its job, and leaves the drive.
    #[test]
    fn the_helper_answers() {
        let folder = private_folder().unwrap();
        fs::write(folder.join(PROGRESS), "").unwrap();
        worker(&folder);
        let said = fs::read_to_string(folder.join(PROGRESS)).unwrap();
        assert!(matches!(
            serde_json::from_str(said.trim()).unwrap(),
            Progress::Failed(_)
        ));
        fs::remove_dir_all(&folder).unwrap();
        // Without the file to answer in, it does nothing.
        worker(&folder);
        assert!(!folder.exists());
        assert_eq!(words("the drive broke"), "The drive broke.");
    }
}
