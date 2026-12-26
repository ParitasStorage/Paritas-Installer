//! Paritas OS releases: listed and downloaded from GitHub, and checked
//! against the project's release keys before anything is written.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};

/// Where the releases are listed.
const RELEASES: &str = "https://api.github.com/repos/ParitasStorage/ParitasOS/releases";
/// Where this program's own releases are listed, and the page with them.
const OWN: &str = "https://api.github.com/repos/ParitasStorage/Paritas-Installer/releases";
pub const OWN_PAGE: &str = "https://github.com/ParitasStorage/Paritas-Installer/releases";
/// The public keys releases are signed with, as minisign writes them: one or
/// more, in any order, each line after its `untrusted comment:`. A release
/// signed with any of them is taken. The file is the one Paritas' updater has
/// (`crates/paritasd/release-key.pub` there): change both, or one of the two
/// refuses what the other takes. `tools/check-keys.sh` compares them. What to
/// do when a key is added, lost or leaked is in ParitasOS, `docs/os.md`, "The
/// release keys".
const KEYS: &str = include_str!("release-key.pub");
/// Another key taken by a test build only (see AGENTS.md).
const TEST_KEY: Option<&str> = option_env!("PARITAS_TEST_RELEASE_KEY");
/// The largest release.
const MOST: u64 = 2 << 30;
const SUMS: &str = "paritas/SHA256SUMS";
const SIGNATURE: &str = "paritas/SHA256SUMS.minisig";

/// A release that can be downloaded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    /// The day it was published: `2026-12-21`.
    pub date: String,
    /// A test release.
    pub test: bool,
    pub url: String,
    pub bytes: u64,
}

fn parse(json: &[u8]) -> Result<Vec<Release>, String> {
    #[derive(Deserialize)]
    struct Asset {
        name: String,
        browser_download_url: String,
        size: u64,
    }
    #[derive(Deserialize)]
    struct Item {
        tag_name: String,
        #[serde(default)]
        prerelease: bool,
        #[serde(default)]
        draft: bool,
        published_at: Option<String>,
        assets: Vec<Asset>,
    }
    let items: Vec<Item> =
        serde_json::from_slice(json).map_err(|_| "the list of versions could not be read")?;
    Ok(items
        .into_iter()
        .filter(|i| !i.draft)
        .filter_map(|i| {
            let version = i.tag_name.strip_prefix('v')?.to_string();
            let name = format!("paritas-{version}.zip");
            let a = i
                .assets
                .into_iter()
                .find(|a| a.name == name && a.browser_download_url.starts_with("https://"))?;
            Some(Release {
                version,
                date: i
                    .published_at
                    .unwrap_or_default()
                    .chars()
                    .take(10)
                    .collect(),
                test: i.prerelease,
                url: a.browser_download_url,
                bytes: a.size,
            })
        })
        .collect())
}

/// A version, to compare: its three numbers, then whether it is a finished
/// one, then a test version's name and number (`rc`, 1).
type Order = ([u64; 3], bool, String, u64);

fn order(version: &str) -> Option<Order> {
    let (numbers, test) = version.split_once('-').unwrap_or((version, ""));
    let mut n = numbers.split('.').map(|p| p.parse::<u64>().ok());
    let three = [n.next()??, n.next()??, n.next()??];
    if n.next().is_some() {
        return None;
    }
    let (name, number) = test.rsplit_once('.').unwrap_or((test, "0"));
    Some((three, test.is_empty(), name.into(), number.parse().ok()?))
}

/// The newest version in the list `json` of this program's releases, if it
/// is newer than `own`. A test version is told of only to who uses one, or a
/// version before 1.0.0, when all are.
fn newer(json: &[u8], own: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Item {
        tag_name: String,
        #[serde(default)]
        prerelease: bool,
        #[serde(default)]
        draft: bool,
        #[serde(default)]
        assets: Vec<serde::de::IgnoredAny>,
    }
    let mine = order(own)?;
    let tests = !mine.1 || mine.0[0] == 0;
    let items: Vec<Item> = serde_json::from_slice(json).ok()?;
    items
        .iter()
        .filter(|i| !i.draft && !i.assets.is_empty() && (tests || !i.prerelease))
        .filter_map(|i| i.tag_name.strip_prefix('v'))
        .filter_map(|v| Some((order(v)?, v)))
        .max()
        .filter(|(o, _)| *o > mine)
        .map(|(_, v)| v.to_string())
}

/// The version of this program that is newer than this one, if there is one
/// and it can be told: no reason to trouble anyone if not.
pub fn newer_installer() -> Option<String> {
    let mut r = agent()
        .get(OWN)
        .header("Accept", "application/vnd.github+json")
        .call()
        .ok()?;
    let body = r.body_mut().with_config().limit(8 << 20).read_to_vec();
    newer(&body.ok()?, env!("CARGO_PKG_VERSION"))
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(std::time::Duration::from_secs(15)))
        .user_agent("paritas-installer")
        .build()
        .into()
}

/// The releases there are, newest first.
pub fn list() -> Result<Vec<Release>, String> {
    let mut r = agent()
        .get(RELEASES)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(404) => "no versions are published yet".to_string(),
            ureq::Error::StatusCode(403 | 429) => {
                "GitHub is refusing requests for now: try again in an hour".to_string()
            }
            e => format!("the versions could not be listed: {e}"),
        })?;
    let body = r
        .body_mut()
        .with_config()
        .limit(8 << 20)
        .read_to_vec()
        .map_err(|e| format!("the versions could not be listed: {e}"))?;
    parse(&body)
}

/// Downloads `release` into `folder`, telling `progress` the bytes done;
/// it stops when that answers false. One downloaded before is used again.
pub fn download(
    release: &Release,
    folder: &Path,
    progress: &dyn Fn(u64) -> bool,
) -> Result<PathBuf, String> {
    let to = folder.join(format!("paritas-{}.zip", release.version));
    if fs::metadata(&to).is_ok_and(|m| m.len() == release.bytes) && open(&to).is_ok() {
        return Ok(to);
    }
    let fail = |e: &dyn std::fmt::Display| format!("the download failed: {e}");
    fs::create_dir_all(folder).map_err(|e| fail(&e))?;
    let part = to.with_extension("part");
    let mut r = agent().get(&release.url).call().map_err(|e| fail(&e))?;
    let mut body = r.body_mut().with_config().limit(MOST).reader();
    let mut file = fs::File::create(&part).map_err(|e| fail(&e))?;
    let mut buf = vec![0; 1 << 20];
    let mut done = 0;
    loop {
        let n = body.read(&mut buf).map_err(|e| fail(&e))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| fail(&e))?;
        done += n as u64;
        if !progress(done) {
            drop(file);
            let _ = fs::remove_file(&part);
            return Err(crate::job::CANCELLED.into());
        }
    }
    if done != release.bytes {
        return Err(fail(&"it was cut short"));
    }
    drop(file);
    fs::rename(&part, &to).map_err(|e| fail(&e))?;
    Ok(to)
}

/// A file of a release, in its zip.
#[derive(Clone, Debug)]
pub struct Entry {
    pub index: usize,
    /// Its path on the drive.
    pub path: String,
    pub size: u64,
    pub time: u64,
    /// Its SHA-256; none for the settings' folder, which is not signed.
    pub sha256: Option<String>,
}

/// A release whose signature is the project's.
pub struct Opened {
    pub zip: zip::ZipArchive<fs::File>,
    pub version: String,
    pub entries: Vec<Entry>,
}

/// The keys in `file`, without their comments.
fn keys(file: &str) -> impl Iterator<Item = &str> {
    file.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("untrusted comment:"))
}

/// Checks the signature of `sums`, made with any of `keys`.
fn verify<'a>(
    sums: &[u8],
    signature: &str,
    mut keys: impl Iterator<Item = &'a str>,
) -> Result<(), String> {
    let bad = "it is not signed by the Paritas project";
    let signature = minisign_verify::Signature::decode(signature).map_err(|_| bad)?;
    let good = keys.any(|k| {
        minisign_verify::PublicKey::from_base64(k)
            .is_ok_and(|k| k.verify(sums, &signature, true).is_ok())
    });
    if good { Ok(()) } else { Err(bad.into()) }
}

/// `path` if it is a plain one under one of a drive's folders.
fn on_drive(path: &str) -> bool {
    let mut parts = path.split('/');
    matches!(parts.next(), Some("EFI" | "paritas" | "config"))
        && path.contains('/')
        && parts.all(|p| !p.is_empty() && p != "." && p != ".." && !p.contains('\\'))
}

/// Opens the release in `file`, once its list of files is signed and says
/// the same as the zip. The files themselves are checked as they are
/// written.
pub fn open(file: &Path) -> Result<Opened, String> {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let not = |why: &str| format!("{name} is not a Paritas OS release: {why}");
    let f = fs::File::open(file).map_err(|e| format!("{name}: {e}"))?;
    read(f).map_err(|e| not(&e))
}

fn read(f: fs::File) -> Result<Opened, String> {
    let mut zip = zip::ZipArchive::new(f).map_err(|_| "it is not a zip file")?;
    let mut found: BTreeMap<String, Entry> = BTreeMap::new();
    for index in 0..zip.len() {
        let e = zip.by_index_raw(index).map_err(|e| e.to_string())?;
        if e.is_dir() {
            continue;
        }
        let name = e.name().map_err(|e| e.to_string())?;
        let Some((top, path)) = name.split_once('/') else {
            continue;
        };
        if !top.starts_with("paritas-") || !on_drive(path) {
            continue;
        }
        let entry = Entry {
            index,
            path: path.to_string(),
            size: e.size(),
            time: e.last_modified().map_or(0, seconds),
            sha256: None,
        };
        found.insert(path.to_string(), entry);
    }
    let sums = small(&mut zip, &found, SUMS)?;
    let signature = String::from_utf8(small(&mut zip, &found, SIGNATURE)?)
        .map_err(|_| "its signature cannot be read")?;
    verify(&sums, &signature, keys(KEYS).chain(TEST_KEY))?;
    let sums = String::from_utf8(sums).map_err(|_| "its list of files cannot be read")?;
    for line in sums.lines().filter(|l| !l.trim().is_empty()) {
        let (hash, path) = line.split_once(' ').ok_or("its list of files is damaged")?;
        let path = path.trim_start_matches([' ', '*']);
        found
            .get_mut(path)
            .ok_or_else(|| format!("{path} is missing"))?
            .sha256 = Some(hash.to_ascii_lowercase());
    }
    // The list and its signature are not in the list.
    for own in [SUMS, SIGNATURE] {
        let bytes = small(&mut zip, &found, own)?;
        if let Some(e) = found.get_mut(own) {
            e.sha256 = Some(hex(&Sha256::digest(bytes)));
        }
    }
    if let Some(e) = found
        .values()
        .find(|e| e.sha256.is_none() && !e.path.starts_with("config/"))
    {
        return Err(format!("{} is not in its signed list", e.path));
    }
    for need in [
        "EFI/BOOT/BOOTX64.EFI",
        "paritas/vmlinuz",
        "paritas/initrd.img",
        "paritas/filesystem.squashfs",
        "paritas/version",
    ] {
        if !found.contains_key(need) {
            return Err(format!("{need} is missing"));
        }
    }
    let version = String::from_utf8_lossy(&small(&mut zip, &found, "paritas/version")?)
        .trim()
        .to_string();
    Ok(Opened {
        zip,
        version,
        entries: found.into_values().collect(),
    })
}

fn small<R: Read + Seek>(
    zip: &mut zip::ZipArchive<R>,
    found: &BTreeMap<String, Entry>,
    path: &str,
) -> Result<Vec<u8>, String> {
    let e = found
        .get(path)
        .filter(|e| e.size < 1 << 20)
        .ok_or_else(|| format!("{path} is missing"))?;
    let mut out = Vec::new();
    zip.by_index(e.index)
        .map_err(|e| e.to_string())?
        .read_to_end(&mut out)
        .map_err(|e| format!("{path}: {e}"))?;
    Ok(out)
}

/// A zip's date, in seconds since 1970, taken as UTC.
fn seconds(t: zip::DateTime) -> u64 {
    let (y, m, d) = (
        i64::from(t.year()),
        i64::from(t.month()),
        i64::from(t.day()),
    );
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    let secs = days * 86_400
        + i64::from(t.hour()) * 3600
        + i64::from(t.minute()) * 60
        + i64::from(t.second());
    secs.max(0) as u64
}

/// Bytes as hex digits.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn releases_listed() {
        let json = br#"[
          {"tag_name":"v0.2.0-rc.1","prerelease":true,"published_at":"2026-12-22T10:00:00Z","assets":[
            {"name":"SHA256SUMS","browser_download_url":"https://example.com/s","size":1},
            {"name":"paritas-0.2.0-rc.1.zip","browser_download_url":"https://example.com/z","size":5}]},
          {"tag_name":"v0.1.0","draft":true,"published_at":null,"assets":[]},
          {"tag_name":"v0.0.9","published_at":null,"assets":[]}]"#;
        let r = parse(json).unwrap();
        assert_eq!(r.len(), 1, "with a zip, and published");
        assert_eq!(
            (r[0].version.as_str(), r[0].date.as_str()),
            ("0.2.0-rc.1", "2026-12-22")
        );
        assert!(r[0].test);
        assert!(parse(b"{}").is_err());
    }

    #[test]
    fn newer_versions_of_this_program() {
        let list = |items: &[(&str, bool, bool)]| {
            let items: Vec<String> = items
                .iter()
                .map(|(tag, test, asset)| {
                    let assets = if *asset { r#"[{"name":"x"}]"# } else { "[]" };
                    format!(r#"{{"tag_name":"{tag}","prerelease":{test},"assets":{assets}}}"#)
                })
                .collect();
            format!("[{}]", items.join(",")).into_bytes()
        };
        let some = |v: &str| Some(v.to_string());
        let l = list(&[
            ("v0.2.0", true, true),
            ("v0.10.0", true, true),
            ("v0.9.0", true, true),
            ("v0.11.0", true, false),
            ("nightly", false, true),
        ]);
        assert_eq!(
            newer(&l, "0.1.0-rc.1"),
            some("0.10.0"),
            "the newest that has files"
        );
        assert_eq!(
            newer(&l, "0.10.0-rc.3"),
            some("0.10.0"),
            "a finished one after its tests"
        );
        assert_eq!(newer(&l, "0.10.0"), None);
        assert_eq!(newer(&l, "1.0.0"), None);
        let l = list(&[("v1.1.0-rc.10", true, true), ("v1.0.1", false, true)]);
        assert_eq!(newer(&l, "1.0.0"), some("1.0.1"), "no test version unasked");
        assert_eq!(newer(&l, "1.1.0-rc.9"), some("1.1.0-rc.10"));
        assert_eq!(newer(b"what", "0.1.0"), None);
        for bad in ["", "1", "1.2", "1.2.3.4", "a.b.c", "1.2.3-rc.x"] {
            assert_eq!(order(bad), None, "{bad}");
        }
    }

    #[test]
    fn paths_and_times() {
        for (path, ok) in [
            ("EFI/BOOT/x", true),
            ("config/README.txt", true),
            ("config", false),
            ("etc/passwd", false),
            ("config/../x", false),
            ("config//x", false),
        ] {
            assert_eq!(on_drive(path), ok, "{path}");
        }
        let t = zip::DateTime::from_date_and_time(2026, 12, 21, 10, 0, 0).unwrap();
        assert_eq!(seconds(t), 1_797_847_200);
    }

    /// A minisign key pair, made anew by each test that wants one.
    struct Key {
        id: [u8; 8],
        pair: aws_lc_rs::signature::Ed25519KeyPair,
    }

    fn b64(bytes: &[u8]) -> String {
        use base64::Engine;
        base64::engine::general_purpose::STANDARD.encode(bytes)
    }

    impl Key {
        fn new(id: [u8; 8]) -> Self {
            let random = aws_lc_rs::rand::SystemRandom::new();
            let made = aws_lc_rs::signature::Ed25519KeyPair::generate_pkcs8(&random).unwrap();
            let pair = aws_lc_rs::signature::Ed25519KeyPair::from_pkcs8(made.as_ref()).unwrap();
            Self { id, pair }
        }

        /// The public key's file: its comment and its line.
        fn public(&self) -> String {
            use aws_lc_rs::signature::KeyPair;
            let key = [b"Ed", &self.id[..], self.pair.public_key().as_ref()].concat();
            format!("untrusted comment: minisign public key\n{}\n", b64(&key))
        }

        /// A signature over `data`, as `minisign -l` makes it.
        fn sign(&self, data: &[u8]) -> String {
            let sig = self.pair.sign(data);
            let first = [b"Ed", &self.id[..], sig.as_ref()].concat();
            let global = self.pair.sign(&[sig.as_ref(), b"x"].concat());
            format!(
                "untrusted comment: signature\n{}\ntrusted comment: x\n{}\n",
                b64(&first),
                b64(global.as_ref())
            )
        }
    }

    /// With a second key, a release signed with either is taken: should one be
    /// lost, the other still signs.
    #[test]
    fn any_of_several_keys() {
        let (first, second, third) = (Key::new([1; 8]), Key::new([2; 8]), Key::new([3; 8]));
        let both = first.public() + &second.public();
        let turned = second.public() + &first.public();
        for list in [&both, &turned, &both.replace('\n', "\r\n\r\n")] {
            for key in [&first, &second] {
                verify(b"hello", &key.sign(b"hello"), keys(list)).unwrap();
                assert!(verify(b"hellO", &key.sign(b"hello"), keys(list)).is_err());
            }
            assert!(verify(b"hello", &third.sign(b"hello"), keys(list)).is_err());
            // One that says it is the second key.
            let other = Key::new([2; 8]).sign(b"hello");
            assert!(verify(b"hello", &other, keys(list)).is_err());
        }
        // The first one dropped, and a third added.
        let later = second.public() + &third.public();
        verify(b"hello", &second.sign(b"hello"), keys(&later)).unwrap();
        verify(b"hello", &third.sign(b"hello"), keys(&later)).unwrap();
        assert!(verify(b"hello", &first.sign(b"hello"), keys(&later)).is_err());
    }

    /// Every key built in can be used: a line that is not a key would be
    /// passed over without a word, and be missed on the day it is needed.
    #[test]
    fn the_keys_built_in() {
        let list: Vec<&str> = keys(KEYS).collect();
        assert!(!list.is_empty());
        for (i, k) in list.iter().enumerate() {
            assert!(minisign_verify::PublicKey::from_base64(k).is_ok(), "{k}");
            assert!(!list[..i].contains(k), "{k} is there twice");
        }
    }

    /// A zip that is not signed, or not by the project, is refused.
    #[test]
    fn unsigned_refused() {
        let path =
            std::env::temp_dir().join(format!("paritas-unsigned-{}.zip", std::process::id()));
        let mut z = zip::ZipWriter::new(fs::File::create(&path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        let mut add = |name: &str, content: &str| {
            z.start_file(format!("paritas-1/{name}"), options).unwrap();
            z.write_all(content.as_bytes()).unwrap();
        };
        add("paritas/version", "1\n");
        add("paritas/SHA256SUMS", "");
        add(
            "paritas/SHA256SUMS.minisig",
            "untrusted comment: x\nAAAA\ntrusted comment: x\nAAAA\n",
        );
        z.finish().unwrap();
        let e = open(&path).err().unwrap();
        assert!(e.contains("not signed by the Paritas project"), "{e}");
        fs::remove_file(&path).unwrap();
    }
}
