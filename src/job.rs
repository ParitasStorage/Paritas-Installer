//! Making a drive: what goes on it, writing it, and reading it back.

use crate::release::{self, Opened, hex};
use crate::{fat, gpt};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};

/// The file system's name, which the system finds its drive by.
const LABEL: &str = "PARITAS";
/// The smallest drive taken: one sold as 16 GB.
pub const LEAST: u64 = 14 << 30;
const CHUNK: usize = 1 << 20;
/// The largest backup of the settings.
const MOST_BACKUP: u64 = 256 << 20;

/// Why a job ended that the user cancelled.
pub const CANCELLED: &str = "cancelled";

/// What a drive is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    /// A new server.
    Fresh,
    /// A server that had one: its settings are put back.
    Recovery,
}

/// A drive to make.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Job {
    /// The release's zip.
    pub release: PathBuf,
    /// The drive, as the system names it.
    pub drive: String,
    /// Its size when it was chosen: another drive in its place is refused.
    pub drive_bytes: u64,
    pub mode: Mode,
    /// For a recovery drive: a backup of the settings; without one, the
    /// system takes the newest from the array.
    pub backup: Option<PathBuf>,
    /// For a new server: settings to start with, empty for none.
    pub hostname: String,
    pub timezone: String,
    pub ssh_key: String,
    /// For a new server: its password.
    #[serde(default)]
    pub password: Option<Hashes>,
}

/// A password as the server keeps it: only its hashes go on the drive, or
/// anywhere.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hashes {
    /// For the web page (argon2id).
    pub web: String,
    /// For root on the server's own screen (SHA-512 crypt).
    pub root: String,
}

/// Whether `password` can be the server's: what its web page and its
/// console take.
pub fn check_password(password: &str) -> Result<(), String> {
    if password.chars().count() < 8 {
        return Err("The password needs at least 8 characters.".into());
    }
    if password.contains(':') || password.chars().any(char::is_control) {
        return Err("The password cannot have a : in it.".into());
    }
    Ok(())
}

/// The hashes of the server's `password`.
pub fn hash_password(password: &str) -> Result<Hashes, String> {
    use argon2::password_hash::{PasswordHasher, SaltString};
    check_password(password)?;
    let fail = |e: &dyn std::fmt::Display| format!("the password could not be kept: {e}");
    let salt = SaltString::encode_b64(&random::<16>()?).map_err(|e| fail(&e))?;
    let web = argon2::Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| fail(&e))?
        .to_string();
    let rounds = sha_crypt::Sha512Params::new(100_000).map_err(|_| fail(&"rounds"))?;
    let root = sha_crypt::sha512_simple(password, &rounds).map_err(|_| fail(&"hash"))?;
    Ok(Hashes { web, root })
}

/// How far a job is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Progress {
    Writing { done: u64, total: u64 },
    Checking { done: u64, total: u64 },
    Done,
    Failed(String),
}

/// What is written to.
pub trait Drive {
    fn bytes(&self) -> u64;
    /// Writes at `at`; both are whole sectors.
    fn write(&mut self, at: u64, data: &[u8]) -> Result<(), String>;
    /// Reads what the drive itself has, not a copy in memory.
    fn read(&mut self, at: u64, data: &mut [u8]) -> Result<(), String>;
    /// Makes sure everything is on the drive.
    fn flush(&mut self) -> Result<(), String>;
}

/// The files in a backup of the settings (Settings › Boot Disk, "Download",
/// or `paritas system backup`): a tar of the drive's `config` folder.
pub fn read_backup(path: &Path) -> Result<Vec<(fat::File, Vec<u8>)>, String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let not = |why: &str| format!("{name} is not a backup of a Paritas server's settings: {why}");
    let file = std::fs::File::open(path).map_err(|e| format!("{name}: {e}"))?;
    if file.metadata().map_err(|e| e.to_string())?.len() > MOST_BACKUP {
        return Err(not("it is too large"));
    }
    let mut out = Vec::new();
    let mut archive = tar::Archive::new(file);
    let entries = archive.entries().map_err(|e| not(&e.to_string()))?;
    for e in entries {
        let mut e = e.map_err(|_| not("it cannot be read"))?;
        let path = e
            .path()
            .ok()
            .and_then(|p| p.to_str().map(|p| p.trim_end_matches('/').to_string()))
            .ok_or_else(|| not("it has a name that cannot be read"))?;
        let plain = path == "config"
            || path.starts_with("config/")
                && path
                    .split('/')
                    .all(|p| !p.is_empty() && p != "." && p != "..");
        if !plain {
            return Err(not("it has files that are not settings"));
        }
        match e.header().entry_type() {
            tar::EntryType::Directory => {}
            tar::EntryType::Regular => {
                let mut data = Vec::new();
                e.read_to_end(&mut data)
                    .map_err(|_| not("it is cut short"))?;
                let time = e.header().mtime().unwrap_or(0);
                out.push((
                    fat::File {
                        path,
                        size: data.len() as u64,
                        time,
                    },
                    data,
                ));
            }
            _ => return Err(not("it has files that are not settings")),
        }
    }
    if out.is_empty() {
        return Err(not("it has no files"));
    }
    Ok(out)
}

/// Whether `name` can be a server's name.
pub fn check_hostname(name: &str) -> Result<(), String> {
    let ok = name.len() <= 63
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if ok {
        Ok(())
    } else {
        Err("A server's name has letters, digits and - only.".into())
    }
}

/// Whether `key` looks like a public SSH key; a private one never goes on
/// the drive.
pub fn check_ssh_key(key: &str) -> Result<(), String> {
    let mut words = key.split_whitespace();
    let kind = words.next().unwrap_or_default();
    let known = kind.starts_with("ssh-") || kind.starts_with("ecdsa-") || kind.starts_with("sk-");
    if key.is_empty()
        || (known && words.next().is_some_and(|k| k.len() > 40) && !key.contains('\n'))
    {
        Ok(())
    } else {
        Err("Paste one public key, such as the line in id_ed25519.pub.".into())
    }
}

/// Where a file's content comes from.
enum Source {
    Zip(usize),
    Bytes(Vec<u8>),
}

/// Everything on the drive, and what of it must match the release.
fn contents(
    job: &Job,
    release: &Opened,
    now: u64,
) -> Result<Vec<(fat::File, Source, Option<String>)>, String> {
    let settings: Vec<(fat::File, Vec<u8>)> = match (job.mode, &job.backup) {
        (Mode::Recovery, Some(b)) => read_backup(b)?,
        _ => {
            let mut given = Vec::new();
            if job.mode == Mode::Recovery {
                given.push(("recover", "Written by Paritas Installer: the newest backup of the settings on\nthe array is restored at the first start.\n".to_string()));
            } else {
                check_hostname(&job.hostname)?;
                check_ssh_key(&job.ssh_key)?;
                let (web, root) = job
                    .password
                    .as_ref()
                    .map(|p| (p.web.clone(), p.root.clone()))
                    .unwrap_or_default();
                for (path, value) in [
                    ("paritas/web-password", &web),
                    ("users/root", &root),
                    ("hostname", &job.hostname),
                    ("timezone", &job.timezone),
                    ("ssh/authorized_keys", &job.ssh_key),
                ] {
                    if !value.is_empty() {
                        given.push((path, format!("{value}\n")));
                    }
                }
            }
            given
                .into_iter()
                .map(|(path, text)| {
                    (
                        fat::File {
                            path: format!("config/{path}"),
                            size: text.len() as u64,
                            time: now,
                        },
                        text.into_bytes(),
                    )
                })
                .collect()
        }
    };
    let mut out: Vec<(fat::File, Source, Option<String>)> = release
        .entries
        .iter()
        .filter(|e| !settings.iter().any(|(f, _)| f.path == e.path))
        .map(|e| {
            (
                fat::File {
                    path: e.path.clone(),
                    size: e.size,
                    time: e.time,
                },
                Source::Zip(e.index),
                e.sha256.clone(),
            )
        })
        .collect();
    out.extend(
        settings
            .into_iter()
            .map(|(f, data)| (f, Source::Bytes(data), None)),
    );
    Ok(out)
}

fn random<const N: usize>() -> Result<[u8; N], String> {
    let mut b = [0; N];
    getrandom::fill(&mut b).map_err(|e| format!("no randomness: {e}"))?;
    Ok(b)
}

/// Writes `job` to `drive`, then reads it all back. `report` is told how
/// far it is, and answers whether to go on.
pub fn run(
    job: &Job,
    drive: &mut dyn Drive,
    report: &mut dyn FnMut(Progress) -> bool,
) -> Result<(), String> {
    let bytes = drive.bytes();
    if bytes != job.drive_bytes {
        return Err("another drive is in its place: choose it again".into());
    }
    if bytes < LEAST {
        return Err("the drive is too small: use one of 16 GB or more".into());
    }
    let mut release = release::open(&job.release)?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let mut files = contents(job, &release, now)?;
    let table = gpt::table(bytes, LABEL, [random()?, random()?])?;
    let (at, size) = table.partition;
    let id = u32::from_le_bytes(random()?);
    let list: Vec<fat::File> = files.iter().map(|(f, ..)| f.clone()).collect();
    let plan = fat::plan(size, at, LABEL, id, now, &list)?;

    let total = plan.reserved.len() as u64
        + 2 * plan.fat_bytes
        + plan
            .folders
            .iter()
            .map(|(_, b)| b.len() as u64)
            .sum::<u64>()
        + list.iter().map(|f| f.size).sum::<u64>();
    let mut done = 0;
    let mut step = |n: u64, checking: bool| -> Result<(), String> {
        done += n;
        let on = report(if checking {
            Progress::Checking {
                done: done - total,
                total,
            }
        } else {
            Progress::Writing { done, total }
        });
        if on { Ok(()) } else { Err(CANCELLED.into()) }
    };

    // The old table goes first and the new one comes last, so that a drive
    // cut off half way does not pass for a whole one.
    drive.write(0, &vec![0; fat::ALIGN as usize])?;
    drive.write(table.end_at, &vec![0; table.end.len()])?;
    drive.write(at, &vec![0; plan.reserved.len()])?;
    let mut buf = vec![0u8; CHUNK];
    for copy in 0..2 {
        let mut from = 0;
        while from < plan.fat_bytes {
            let n = (plan.fat_bytes - from).min(CHUNK as u64) as usize;
            plan.fat(from, &mut buf[..n]);
            drive.write(at + plan.fat_at + copy * plan.fat_bytes + from, &buf[..n])?;
            from += n as u64;
            step(n as u64, false)?;
        }
    }
    for (place, data) in &plan.folders {
        drive.write(at + place, data)?;
        step(data.len() as u64, false)?;
    }
    for ((f, source, sha), place) in files.iter_mut().zip(&plan.files) {
        let mut content: Box<dyn Read + '_> = match source {
            Source::Zip(i) => Box::new(release.zip.by_index(*i).map_err(|e| e.to_string())?),
            Source::Bytes(b) => Box::new(b.as_slice()),
        };
        let mut hash = Sha256::new();
        let mut written = 0;
        while written < f.size {
            let n = (f.size - written).min(CHUNK as u64) as usize;
            content
                .read_exact(&mut buf[..n])
                .map_err(|e| format!("{}, in the release: {e}", f.path))?;
            hash.update(&buf[..n]);
            let whole = n.next_multiple_of(fat::SECTOR as usize);
            buf[n..whole].fill(0);
            if let Some(place) = place {
                drive.write(at + place + written, &buf[..whole])?;
            }
            written += n as u64;
            step(n as u64, false)?;
        }
        let got = hex(&hash.finalize());
        if sha.as_ref().is_some_and(|want| *want != got) {
            return Err(format!(
                "{} does not match the release's signed list: download the release again",
                f.path
            ));
        }
        // What the drive must have, for reading it back.
        *sha = Some(got);
    }
    drive.write(at, &plan.reserved)?;
    step(plan.reserved.len() as u64, false)?;
    drive.write(table.end_at, &table.end)?;
    drive.write(0, &table.start)?;
    drive.flush()?;

    let bad = "the drive did not keep what was written to it: try another one";
    let mut back = vec![0u8; CHUNK];
    let mut same = |drive: &mut dyn Drive, place: u64, want: &[u8]| -> Result<(), String> {
        for (i, part) in want.chunks(CHUNK).enumerate() {
            let got = &mut back[..part.len()];
            drive.read(place + (i * CHUNK) as u64, got)?;
            if got != part {
                return Err(bad.to_string());
            }
        }
        Ok(())
    };
    same(drive, 0, &table.start)?;
    same(drive, table.end_at, &table.end)?;
    same(drive, at, &plan.reserved)?;
    step(plan.reserved.len() as u64, true)?;
    for copy in 0..2 {
        let mut from = 0;
        while from < plan.fat_bytes {
            let n = (plan.fat_bytes - from).min(CHUNK as u64) as usize;
            plan.fat(from, &mut buf[..n]);
            same(
                drive,
                at + plan.fat_at + copy * plan.fat_bytes + from,
                &buf[..n],
            )?;
            from += n as u64;
            step(n as u64, true)?;
        }
    }
    for (place, data) in &plan.folders {
        same(drive, at + place, data)?;
        step(data.len() as u64, true)?;
    }
    for ((f, _, sha), place) in files.iter().zip(&plan.files) {
        let Some(place) = place else {
            continue;
        };
        let mut hash = Sha256::new();
        let mut read = 0;
        while read < f.size {
            let n = (f.size - read).min(CHUNK as u64) as usize;
            let whole = n.next_multiple_of(fat::SECTOR as usize);
            drive.read(at + place + read, &mut buf[..whole])?;
            hash.update(&buf[..n]);
            read += n as u64;
            step(n as u64, true)?;
        }
        if Some(hex(&hash.finalize())) != *sha {
            return Err(bad.into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tar_of(files: &[(&str, tar::EntryType, &str)]) -> PathBuf {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("paritas-tar-{}-{n}", std::process::id()));
        let mut b = tar::Builder::new(std::fs::File::create(&path).unwrap());
        for (name, kind, data) in files {
            let mut h = tar::Header::new_ustar();
            // As they are, so that bad ones can be made.
            h.as_mut_bytes()[..name.len()].copy_from_slice(name.as_bytes());
            h.set_entry_type(*kind);
            h.set_size(data.len() as u64);
            h.set_mode(0o600);
            h.set_mtime(1000);
            h.set_cksum();
            b.append(&h, data.as_bytes()).unwrap();
        }
        b.finish().unwrap();
        path
    }

    #[test]
    fn backups() {
        use tar::EntryType::{Directory, Regular, Symlink};
        let good = tar_of(&[
            ("config/", Directory, ""),
            ("config/paritas/", Directory, ""),
            ("config/paritas/shares.json", Regular, "{}"),
            ("config/hostname", Regular, "tower\n"),
        ]);
        let read = read_backup(&good).unwrap();
        assert_eq!(read.len(), 2);
        assert_eq!(read[1].0.path, "config/hostname");
        assert_eq!(read[1].1, b"tower\n");
        for bad in [
            tar_of(&[("etc/passwd", Regular, "x")]),
            tar_of(&[("config/../../x", Regular, "x")]),
            tar_of(&[("config/link", Symlink, "")]),
            tar_of(&[("config/", Directory, "")]),
        ] {
            assert!(read_backup(&bad).unwrap_err().contains("not a backup"));
            std::fs::remove_file(bad).unwrap();
        }
        std::fs::remove_file(good).unwrap();
    }

    #[test]
    fn settings() {
        for (name, ok) in [
            ("", true),
            ("tower", true),
            ("my-nas2", true),
            ("-x", false),
            ("a b", false),
            ("é", false),
        ] {
            assert_eq!(check_hostname(name).is_ok(), ok, "{name}");
        }
        for (password, ok) in [
            ("long enough", true),
            ("short", false),
            ("has:colon!", false),
        ] {
            assert_eq!(check_password(password).is_ok(), ok, "{password}");
        }
        let h = hash_password("long enough").unwrap();
        assert!(h.web.starts_with("$argon2id$") && h.root.starts_with("$6$rounds=100000$"));
        assert!(sha_crypt::sha512_check("long enough", &h.root).is_ok());
        assert!(!format!("{h:?}").contains("long enough"));
        let key = format!("ssh-ed25519 {} me", "A".repeat(68));
        assert!(check_ssh_key(&key).is_ok() && check_ssh_key("").is_ok());
        assert!(check_ssh_key("ssh-ed25519").is_err());
        let private = ["-----BEGIN OPENSSH", "PRIVATE", "KEY-----"].join(" ");
        assert!(check_ssh_key(&private).is_err());
    }

    /// Prints the hashes of `PARITAS_HASH`, for a job written by hand (see
    /// AGENTS.md).
    #[test]
    #[ignore]
    fn print_hashes() {
        let password = std::env::var("PARITAS_HASH").unwrap();
        let hashes = hash_password(&password).unwrap();
        println!("\n{}", serde_json::to_string(&hashes).unwrap());
    }
}
