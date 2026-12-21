//! A FAT32 file system laid out all at once: every file is known before
//! writing starts, so each gets one run of clusters, and the drive is
//! written from its start to its end. No system tool is needed, and the
//! result is the same on every system.

use std::collections::{BTreeMap, BTreeSet};

pub const SECTOR: u64 = 512;
/// Where the file system's data starts, and each partition: whole MiB, as
/// flash drives like.
pub const ALIGN: u64 = 1 << 20;
const FATS: u64 = 2;
const END: u32 = 0x0fff_ffff;

/// A file to put on the drive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// Its path, `/`-separated: `EFI/BOOT/BOOTX64.EFI`.
    pub path: String,
    pub size: u64,
    /// When it was changed, in seconds since 1970 (UTC).
    pub time: u64,
}

/// Where everything goes, in bytes from the partition's start.
#[derive(Debug)]
pub struct Plan {
    /// The boot sectors, up to the first FAT.
    pub reserved: Vec<u8>,
    /// The FATs' size, each.
    pub fat_bytes: u64,
    /// Where the FATs start: one after the other.
    pub fat_at: u64,
    /// The folders: where each goes, and its content.
    pub folders: Vec<(u64, Vec<u8>)>,
    /// Where each file goes, in the order given; nowhere for an empty one.
    pub files: Vec<Option<u64>>,
    /// Bytes a cluster.
    #[cfg(test)]
    pub cluster: u64,
    /// The first byte after everything written.
    pub end: u64,
    /// The runs of clusters in use: (first, how many).
    runs: Vec<(u32, u32)>,
}

#[derive(Default)]
struct Folder {
    folders: BTreeMap<String, Folder>,
    files: BTreeMap<String, usize>,
}

/// Lays `files` out in a partition of `bytes` starting `hidden` bytes into
/// the drive.
pub fn plan(
    bytes: u64,
    hidden: u64,
    label: &str,
    id: u32,
    now: u64,
    files: &[File],
) -> Result<Plan, String> {
    // The most a FAT32 file system counts.
    let sectors = (bytes / SECTOR).min(u64::from(u32::MAX));
    let per_cluster: u64 = match bytes >> 30 {
        0..=7 => 8,
        8..=15 => 16,
        16..=31 => 32,
        _ => 64,
    };
    let cluster = per_cluster * SECTOR;
    // The FATs' size, then the reserved sectors that put the data on a
    // whole MiB.
    let mut fat = 1;
    let (reserved, clusters) = loop {
        let least = 32 + FATS * fat;
        let data_at = least.next_multiple_of(ALIGN / SECTOR);
        let clusters = sectors
            .checked_sub(data_at)
            .ok_or("the drive is too small")?
            / per_cluster;
        let need = ((clusters + 2) * 4).div_ceil(SECTOR);
        if need <= fat {
            break (data_at - FATS * fat, clusters);
        }
        fat = need;
    };
    if clusters < 65525 {
        return Err("the drive is too small".into());
    }
    let data_at = (reserved + FATS * fat) * SECTOR;

    let mut root = Folder::default();
    for (i, f) in files.iter().enumerate() {
        if f.size >= 4 << 30 {
            return Err(format!("{}: too large for the drive's file system", f.path));
        }
        let mut parts: Vec<&str> = f.path.split('/').collect();
        let name = parts.pop().unwrap_or_default();
        let mut at = &mut root;
        for p in parts {
            check_name(p, &f.path)?;
            at = at.folders.entry(p.to_string()).or_default();
        }
        check_name(name, &f.path)?;
        if at.files.insert(name.to_string(), i).is_some() || at.folders.contains_key(name) {
            return Err(format!("{}: there twice", f.path));
        }
    }

    let mut plan = Plan {
        reserved: Vec::new(),
        fat_bytes: fat * SECTOR,
        fat_at: reserved * SECTOR,
        folders: Vec::new(),
        files: vec![None; files.len()],
        #[cfg(test)]
        cluster,
        end: 0,
        runs: Vec::new(),
    };
    let mut next: u64 = 2;
    let mut take = |bytes: u64, runs: &mut Vec<(u32, u32)>| -> Result<u32, String> {
        let count = bytes.div_ceil(cluster);
        let first = next;
        next += count;
        if next > clusters + 2 {
            return Err("the drive is too small for this version".into());
        }
        runs.push((first as u32, count as u32));
        Ok(first as u32)
    };
    let at = |c: u32| data_at + (u64::from(c) - 2) * cluster;

    // Folders first (the root must be cluster 2), then files.
    let mut firsts: Vec<u32> = vec![0; files.len()];
    let mut todo = vec![(&root, 0u32, true)];
    let mut open: Vec<(&Folder, u32, u32, bool)> = Vec::new();
    while let Some((folder, parent, is_root)) = todo.pop() {
        let first = take(folder_bytes(folder), &mut plan.runs)?;
        open.push((folder, first, parent, is_root));
        for f in folder.folders.values() {
            todo.push((f, first, false));
        }
    }
    for (i, f) in files.iter().enumerate() {
        if f.size > 0 {
            firsts[i] = take(f.size, &mut plan.runs)?;
            plan.files[i] = Some(at(firsts[i]));
        }
    }
    let used = next - 2;
    plan.end = data_at + used * cluster;

    // A folder's first cluster, by its parent's and its place there.
    let first_of = |folder: &Folder| {
        open.iter()
            .find(|(f, ..)| std::ptr::eq(*f, folder))
            .map_or(0, |o| o.1)
    };
    for (folder, first, parent, is_root) in &open {
        let mut out = Vec::new();
        if *is_root {
            out.extend(entry(&short_label(label), 0x08, 0, 0, now));
        } else {
            let up = if *parent == 2 { 0 } else { *parent };
            out.extend(entry(b".          ", 0x10, *first, 0, now));
            out.extend(entry(b"..         ", 0x10, up, 0, now));
        }
        let mut taken = BTreeSet::new();
        for (name, f) in &folder.folders {
            named(&mut out, name, &mut taken, 0x10, first_of(f), 0, now);
        }
        for (name, &i) in &folder.files {
            let f = &files[i];
            named(
                &mut out,
                name,
                &mut taken,
                0x20,
                firsts[i],
                f.size as u32,
                f.time,
            );
        }
        out.resize(out.len().next_multiple_of(cluster as usize), 0);
        plan.folders.push((at(*first), out));
    }
    plan.reserved = boot_sectors(
        reserved,
        fat,
        sectors,
        per_cluster,
        hidden / SECTOR,
        label,
        id,
        (clusters - used, next),
    );
    Ok(plan)
}

impl Plan {
    /// Fills `out` with a FAT's content from byte `from` (a multiple of 4).
    pub fn fat(&self, from: u64, out: &mut [u8]) {
        out.fill(0);
        let first = from / 4;
        let last = first + out.len() as u64 / 4;
        let mut put = |cluster: u64, value: u32| {
            if (first..last).contains(&cluster) {
                let i = ((cluster - first) * 4) as usize;
                out[i..i + 4].copy_from_slice(&value.to_le_bytes());
            }
        };
        put(0, 0x0fff_fff8);
        put(1, END);
        for &(start, count) in &self.runs {
            let (start, end) = (u64::from(start), u64::from(start) + u64::from(count));
            for c in start.max(first)..end.min(last) {
                put(c, if c + 1 == end { END } else { c as u32 + 1 });
            }
        }
    }
}

fn check_name(name: &str, path: &str) -> Result<(), String> {
    let bad = name.is_empty()
        || name == "."
        || name == ".."
        || name.encode_utf16().count() > 255
        || name.ends_with([' ', '.'])
        || name
            .chars()
            .any(|c| c.is_control() || "\"*/:<>?\\|".contains(c));
    if bad {
        Err(format!("{path}: not a name the drive can hold"))
    } else {
        Ok(())
    }
}

/// How many entries of 13 characters a long name takes.
fn long_entries(name: &str) -> usize {
    name.encode_utf16().count().div_ceil(13)
}

fn folder_bytes(f: &Folder) -> u64 {
    // At most two of its own (".", ".."), and each name's.
    let names = f.folders.keys().chain(f.files.keys());
    32 * (2 + names.map(|n| 1 + long_entries(n) as u64).sum::<u64>())
}

fn short_label(label: &str) -> [u8; 11] {
    let mut out = [b' '; 11];
    for (o, b) in out.iter_mut().zip(label.to_ascii_uppercase().bytes()) {
        *o = b;
    }
    out
}

/// A name's old form, if it is one as it stands: `BOOTX64.EFI`.
fn short(name: &str) -> Option<[u8; 11]> {
    let (base, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    let fits = |s: &str, most: usize| {
        s.len() <= most
            && s.bytes().all(|b| {
                b.is_ascii_uppercase() || b.is_ascii_digit() || b"_-~!#$%&'()@^`{}".contains(&b)
            })
    };
    if base.is_empty() || !fits(base, 8) || !fits(ext, 3) || (ext.is_empty() && name.contains('.'))
    {
        return None;
    }
    let mut out = [b' '; 11];
    out[..base.len()].copy_from_slice(base.as_bytes());
    out[8..8 + ext.len()].copy_from_slice(ext.as_bytes());
    Some(out)
}

/// An old form made up for a long name: `FILESY~1.SQU`.
fn made_up(name: &str, taken: &BTreeSet<[u8; 11]>) -> [u8; 11] {
    let clean = |s: &str, most: usize| -> Vec<u8> {
        s.to_ascii_uppercase()
            .bytes()
            .filter(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_' || *b == b'-')
            .take(most)
            .collect()
    };
    let trimmed = name.trim_start_matches('.');
    let (base, ext) = trimmed.rsplit_once('.').unwrap_or((trimmed, ""));
    let ext = clean(ext, 3);
    for n in 1u32.. {
        let tail = format!("~{n}");
        let mut out = [b' '; 11];
        let mut base = clean(base, 8 - tail.len());
        base.extend(tail.bytes());
        out[..base.len()].copy_from_slice(&base);
        out[8..8 + ext.len()].copy_from_slice(&ext);
        if !taken.contains(&out) {
            return out;
        }
    }
    unreachable!("a folder has fewer files")
}

/// Date and time as FAT has them, from seconds since 1970.
fn stamp(secs: u64) -> (u16, u16) {
    // Days to a civil date (Howard Hinnant's algorithm).
    let z = (secs / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    if y < 1980 {
        return (0x21, 0);
    }
    let y = (y - 1980).min(127);
    let t = secs % 86_400;
    (
        (y << 9 | m << 5 | d) as u16,
        ((t / 3600) << 11 | (t / 60 % 60) << 5 | (t % 60 / 2)) as u16,
    )
}

fn entry(name: &[u8; 11], kind: u8, first: u32, size: u32, time: u64) -> [u8; 32] {
    let (date, clock) = stamp(time);
    let mut e = [0u8; 32];
    e[..11].copy_from_slice(name);
    e[11] = kind;
    e[14..16].copy_from_slice(&clock.to_le_bytes());
    e[16..18].copy_from_slice(&date.to_le_bytes());
    e[18..20].copy_from_slice(&date.to_le_bytes());
    e[20..22].copy_from_slice(&((first >> 16) as u16).to_le_bytes());
    e[22..24].copy_from_slice(&clock.to_le_bytes());
    e[24..26].copy_from_slice(&date.to_le_bytes());
    e[26..28].copy_from_slice(&(first as u16).to_le_bytes());
    e[28..32].copy_from_slice(&size.to_le_bytes());
    e
}

/// Adds a name's entries: its long form's, backwards, then its old form's.
fn named(
    out: &mut Vec<u8>,
    name: &str,
    taken: &mut BTreeSet<[u8; 11]>,
    kind: u8,
    first: u32,
    size: u32,
    time: u64,
) {
    let old = match short(name).filter(|s| !taken.contains(s)) {
        Some(s) => s,
        None => {
            let s = made_up(name, taken);
            let sum = s
                .iter()
                .fold(0u8, |sum, b| sum.rotate_right(1).wrapping_add(*b));
            let units: Vec<u16> = name.encode_utf16().collect();
            let count = long_entries(name);
            for n in (0..count).rev() {
                let mut e = [0u8; 32];
                e[0] = (n + 1) as u8 | if n + 1 == count { 0x40 } else { 0 };
                e[11] = 0x0f;
                e[13] = sum;
                for i in 0..13 {
                    let at = match i {
                        0..=4 => 1 + i * 2,
                        5..=10 => 14 + (i - 5) * 2,
                        _ => 28 + (i - 11) * 2,
                    };
                    let unit = match (n * 13 + i).cmp(&units.len()) {
                        std::cmp::Ordering::Less => units[n * 13 + i],
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => 0xffff,
                    };
                    e[at..at + 2].copy_from_slice(&unit.to_le_bytes());
                }
                out.extend(e);
            }
            s
        }
    };
    taken.insert(old);
    out.extend(entry(&old, kind, first, size, time));
}

#[allow(clippy::too_many_arguments)]
fn boot_sectors(
    reserved: u64,
    fat: u64,
    sectors: u64,
    per_cluster: u64,
    hidden: u64,
    label: &str,
    id: u32,
    (free, next): (u64, u64),
) -> Vec<u8> {
    let mut b = [0u8; SECTOR as usize];
    let mut put = |at: usize, v: &[u8]| b[at..at + v.len()].copy_from_slice(v);
    put(0, &[0xeb, 0x58, 0x90]);
    put(3, b"MSWIN4.1");
    put(11, &(SECTOR as u16).to_le_bytes());
    put(13, &[per_cluster as u8]);
    put(14, &(reserved as u16).to_le_bytes());
    put(16, &[FATS as u8]);
    put(21, &[0xf8]);
    put(24, &63u16.to_le_bytes());
    put(26, &255u16.to_le_bytes());
    put(28, &(hidden as u32).to_le_bytes());
    put(32, &(sectors as u32).to_le_bytes());
    put(36, &(fat as u32).to_le_bytes());
    put(44, &2u32.to_le_bytes());
    put(48, &1u16.to_le_bytes());
    put(50, &6u16.to_le_bytes());
    put(64, &[0x80, 0, 0x29]);
    put(67, &id.to_le_bytes());
    put(71, &short_label(label));
    put(82, b"FAT32   ");
    // UEFI starts the drive; a BIOS that tries to stops here.
    put(90, &[0xf4, 0xeb, 0xfd]);
    put(510, &[0x55, 0xaa]);
    let mut info = [0u8; SECTOR as usize];
    let mut put = |at: usize, v: u32| info[at..at + 4].copy_from_slice(&v.to_le_bytes());
    put(0, 0x4161_5252);
    put(484, 0x6141_7272);
    put(488, free as u32);
    put(492, next as u32);
    put(508, 0xaa55_0000);
    let mut out = vec![0u8; (reserved * SECTOR) as usize];
    let s = SECTOR as usize;
    for copy in [0, 6] {
        out[copy * s..(copy + 1) * s].copy_from_slice(&b);
        out[(copy + 1) * s..(copy + 2) * s].copy_from_slice(&info);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, size: u64) -> File {
        File {
            path: path.into(),
            size,
            time: 1_798_000_000,
        }
    }

    #[test]
    fn names() {
        assert_eq!(short("BOOTX64.EFI").unwrap(), *b"BOOTX64 EFI");
        assert_eq!(short("SHA256SUMS"), None, "too long");
        assert_eq!(short("grub.cfg"), None, "small letters");
        let mut taken = BTreeSet::new();
        for want in [b"FILESY~1SQU", b"FILESY~2SQU"] {
            let got = made_up("filesystem.squashfs", &taken);
            assert_eq!(&got, want);
            taken.insert(got);
        }
        assert_eq!(&made_up(".hidden", &BTreeSet::new()), b"HIDDEN~1   ");
        for bad in ["", "..", "a:b", "a.", "a\nb"] {
            assert!(check_name(bad, bad).is_err(), "{bad:?}");
        }
        assert_eq!(stamp(1_798_000_000), (0x5d97, 0x2354));
        assert_eq!(stamp(0), (0x21, 0), "before FAT's first year");
    }

    #[test]
    fn everything_has_its_place() {
        let files = [
            file("EFI/BOOT/BOOTX64.EFI", 1000),
            file("paritas/filesystem.squashfs", 400 << 20),
            file("config/empty", 0),
        ];
        for gib in [2u64, 14, 29, 58, 931] {
            let p = plan(gib << 30, ALIGN, "PARITAS", 7, 0, &files).unwrap();
            assert_eq!(p.fat_at, p.reserved.len() as u64, "{gib}");
            let data = p.fat_at + 2 * p.fat_bytes;
            assert_eq!(data % ALIGN, 0, "{gib}");
            assert_eq!(p.folders[0].0, data, "the root is the first cluster");
            assert_eq!(p.files[2], None);
            // Nothing overlaps.
            let mut spans: Vec<(u64, u64)> = p
                .folders
                .iter()
                .map(|(at, b)| (*at, b.len() as u64))
                .chain(
                    p.files
                        .iter()
                        .zip(&files)
                        .filter_map(|(a, f)| Some(((*a)?, f.size))),
                )
                .collect();
            spans.sort();
            assert!(spans.windows(2).all(|w| w[0].0 + w[0].1 <= w[1].0), "{gib}");
            assert!(p.end <= gib << 30);
            // A file's chain, read in pieces as it is written.
            let mut whole = vec![0; 1 << 20];
            p.fat(0, &mut whole);
            let mut parts = vec![0; 1 << 20];
            for (i, c) in parts.chunks_mut(4096).enumerate() {
                p.fat(i as u64 * 4096, c);
            }
            assert_eq!(whole, parts, "{gib}");
            let link = |c: u64| {
                let i = c as usize * 4;
                u32::from_le_bytes(whole[i..i + 4].try_into().unwrap())
            };
            let first = (p.files[1].unwrap() - data) / p.cluster + 2;
            let count = (400u64 << 20).div_ceil(p.cluster);
            assert!((first..first + count - 1).all(|c| u64::from(link(c)) == c + 1));
            assert_eq!(link(first + count - 1), END);
            assert_eq!(link(first + count), 0);
        }
        assert!(
            plan(300 << 20, ALIGN, "X", 1, 0, &files).is_err(),
            "no room"
        );
        let twice = [file("a", 1), file("a", 1)];
        assert!(plan(4 << 30, ALIGN, "X", 1, 0, &twice).is_err());
    }
}
