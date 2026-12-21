//! The drive's partition table: GPT, with one partition over all of it, of
//! the type UEFI firmware starts from.

use crate::fat::{ALIGN, SECTOR};

const ENTRIES: usize = 128;
const ENTRY: usize = 128;
/// The entries' sectors.
const TABLE: u64 = (ENTRIES * ENTRY) as u64 / SECTOR;
/// An EFI system partition, C12A7328-F81F-11D2-BA4B-00A0C93EC93B, as it is
/// on the disk.
const EFI_SYSTEM: [u8; 16] = [
    0x28, 0x73, 0x2a, 0xc1, 0x1f, 0xf8, 0xd2, 0x11, 0xba, 0x4b, 0x00, 0xa0, 0xc9, 0x3e, 0xc9, 0x3b,
];

/// What goes at the drive's two ends.
pub struct Table {
    /// From the drive's first byte.
    pub start: Vec<u8>,
    /// The copy, and where it goes.
    pub end: Vec<u8>,
    pub end_at: u64,
    /// The partition's place and size, in bytes.
    pub partition: (u64, u64),
}

/// A table for a drive of `bytes`, with `ids` for the drive and the
/// partition.
pub fn table(bytes: u64, name: &str, ids: [[u8; 16]; 2]) -> Result<Table, String> {
    let sectors = bytes / SECTOR;
    if sectors < 4 * ALIGN / SECTOR {
        return Err("the drive is too small".into());
    }
    let first = ALIGN / SECTOR;
    let last_usable = sectors - TABLE - 2;
    let last = (last_usable + 1) / first * first - 1;

    let mut entries = vec![0u8; ENTRIES * ENTRY];
    entries[..16].copy_from_slice(&EFI_SYSTEM);
    entries[16..32].copy_from_slice(&guid(ids[1]));
    entries[32..40].copy_from_slice(&first.to_le_bytes());
    entries[40..48].copy_from_slice(&last.to_le_bytes());
    for (i, u) in name.encode_utf16().take(35).enumerate() {
        entries[56 + i * 2..58 + i * 2].copy_from_slice(&u.to_le_bytes());
    }
    let header = |here: u64, other: u64, entries_at: u64| {
        let mut h = [0u8; SECTOR as usize];
        h[..8].copy_from_slice(b"EFI PART");
        h[8..12].copy_from_slice(&0x0001_0000u32.to_le_bytes());
        h[12..16].copy_from_slice(&92u32.to_le_bytes());
        for (at, v) in [(24, here), (32, other), (40, TABLE + 2), (48, last_usable)] {
            h[at..at + 8].copy_from_slice(&v.to_le_bytes());
        }
        h[56..72].copy_from_slice(&guid(ids[0]));
        h[72..80].copy_from_slice(&entries_at.to_le_bytes());
        h[80..84].copy_from_slice(&(ENTRIES as u32).to_le_bytes());
        h[84..88].copy_from_slice(&(ENTRY as u32).to_le_bytes());
        h[88..92].copy_from_slice(&crc32fast::hash(&entries).to_le_bytes());
        let sum = crc32fast::hash(&h[..92]);
        h[16..20].copy_from_slice(&sum.to_le_bytes());
        h
    };

    // A table for old tools, saying that the whole drive is taken.
    let mut mbr = [0u8; SECTOR as usize];
    mbr[446..462].copy_from_slice(&[0, 0, 2, 0, 0xee, 0xff, 0xff, 0xff, 1, 0, 0, 0, 0, 0, 0, 0]);
    let span = (sectors - 1).min(u64::from(u32::MAX)) as u32;
    mbr[458..462].copy_from_slice(&span.to_le_bytes());
    mbr[510..].copy_from_slice(&[0x55, 0xaa]);

    let mut start = mbr.to_vec();
    start.extend(header(1, sectors - 1, 2));
    start.extend(&entries);
    // What another file system or table may have left before the partition.
    start.resize(ALIGN as usize, 0);
    let end_at = sectors - TABLE - 1;
    let mut end = entries.clone();
    end.extend(header(sectors - 1, 1, end_at));
    Ok(Table {
        start,
        end,
        end_at: end_at * SECTOR,
        partition: (first * SECTOR, (last - first + 1) * SECTOR),
    })
}

/// Random bytes marked as a random GUID.
fn guid(mut b: [u8; 16]) -> [u8; 16] {
    b[7] = b[7] & 0x0f | 0x40;
    b[8] = b[8] & 0x3f | 0x80;
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ends_agree() {
        let bytes = 16_008_609_792u64;
        let t = table(bytes, "PARITAS", [[1; 16], [2; 16]]).unwrap();
        assert_eq!(t.start.len() as u64, ALIGN);
        assert_eq!(t.end_at + t.end.len() as u64, bytes);
        assert_eq!(&t.start[512..520], b"EFI PART");
        let last = t.end.len() - 512;
        assert_eq!(&t.end[last..last + 8], b"EFI PART");
        assert_eq!(t.start[1024..1024 + 16384], t.end[..16384]);
        for h in [&t.start[512..604], &t.end[last..last + 92]] {
            let mut z = h.to_vec();
            z[16..20].fill(0);
            assert_eq!(crc32fast::hash(&z).to_le_bytes(), h[16..20]);
        }
        let (at, size) = t.partition;
        assert!(at == ALIGN && size % ALIGN == 0 && at + size <= t.end_at);
        assert!(bytes - (at + size) < 3 * ALIGN, "it fills the drive");
        assert!(table(1000, "X", [[0; 16]; 2]).is_err());
    }
}
