//! The drives a stick could be made of, and opening one to write to it.
//! Listing needs no rights; opening does (see [`crate::elevate`]).

/// A drive that may be erased.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Info {
    /// As the system names it: `\\.\PhysicalDrive2`, `/dev/sdb`,
    /// `/dev/disk4`.
    pub path: String,
    pub name: String,
    pub bytes: u64,
    /// Where its file systems are seen: `E:\`, `/media/STICK`.
    pub places: Vec<String>,
}

/// Larger than USB sticks are: more likely a disk with data on it.
pub const LARGE: u64 = 300_000_000_000;

/// "57.8 GB", as drives are sold.
pub fn size(bytes: u64) -> String {
    let gb = bytes as f64 / 1e9;
    if gb >= 1000.0 {
        format!("{:.1} TB", gb / 1000.0)
    } else if gb >= 100.0 {
        format!("{gb:.0} GB")
    } else {
        format!("{gb:.1} GB")
    }
}

pub use sys::{list, open};

#[cfg(windows)]
mod sys {
    use super::Info;
    use crate::job::Drive;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::{
        CloseHandle, GENERIC_READ, GENERIC_WRITE, GetLastError, HANDLE, INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        BusTypeSd, BusTypeUsb, CreateFileW, FILE_BEGIN, FILE_FLAG_WRITE_THROUGH, FILE_SHARE_READ,
        FILE_SHARE_WRITE, FindFirstVolumeW, FindNextVolumeW, FindVolumeClose, FlushFileBuffers,
        GetVolumePathNamesForVolumeNameW, OPEN_EXISTING, ReadFile, SetFilePointerEx, WriteFile,
    };
    use windows_sys::Win32::System::IO::DeviceIoControl;
    use windows_sys::Win32::System::Ioctl::{
        DISK_GEOMETRY_EX, FSCTL_DISMOUNT_VOLUME, FSCTL_LOCK_VOLUME,
        IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, IOCTL_DISK_UPDATE_PROPERTIES,
        IOCTL_STORAGE_GET_DEVICE_NUMBER, IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery,
        STORAGE_DEVICE_DESCRIPTOR, STORAGE_DEVICE_NUMBER, STORAGE_PROPERTY_QUERY,
        StorageDeviceProperty,
    };

    struct Handle(HANDLE);

    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: a handle this owns.
            unsafe { CloseHandle(self.0) };
        }
    }

    fn failed(what: &str) -> String {
        // SAFETY: reads this thread's last error.
        let e = std::io::Error::from_raw_os_error(unsafe { GetLastError() } as i32);
        format!("{what}: {e}")
    }

    fn handle(path: &str, access: u32) -> Option<Handle> {
        let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
        // SAFETY: a path ending in 0, and nothing else pointed to.
        let h = unsafe {
            CreateFileW(
                wide.as_ptr(),
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null(),
                OPEN_EXISTING,
                if access & GENERIC_WRITE != 0 {
                    FILE_FLAG_WRITE_THROUGH
                } else {
                    0
                },
                null_mut(),
            )
        };
        (h != INVALID_HANDLE_VALUE).then_some(Handle(h))
    }

    /// Asks a device something: `out` is filled, as far as it goes.
    fn ask(h: &Handle, code: u32, input: &[u8], out: &mut [u8]) -> bool {
        let mut got = 0;
        // SAFETY: both buffers are valid for the lengths given.
        unsafe {
            DeviceIoControl(
                h.0,
                code,
                if input.is_empty() {
                    null()
                } else {
                    input.as_ptr().cast::<c_void>()
                },
                input.len() as u32,
                if out.is_empty() {
                    null_mut()
                } else {
                    out.as_mut_ptr().cast()
                },
                out.len() as u32,
                &mut got,
                null_mut(),
            ) != 0
        }
    }

    /// A plain structure of the system's from the start of `bytes`.
    fn plain<T: Copy>(bytes: &[u8]) -> T {
        assert!(bytes.len() >= size_of::<T>());
        // SAFETY: long enough, and T is numbers only.
        unsafe { bytes.as_ptr().cast::<T>().read_unaligned() }
    }

    /// The volumes on each disk: (disk number, volume, where it is seen).
    fn volumes() -> Vec<(u32, String, Vec<String>)> {
        let mut found = Vec::new();
        let mut name = [0u16; 260];
        // SAFETY: the buffer is as long as said.
        let find = unsafe { FindFirstVolumeW(name.as_mut_ptr(), name.len() as u32) };
        if find == INVALID_HANDLE_VALUE {
            return found;
        }
        loop {
            let end = name.iter().position(|c| *c == 0).unwrap_or(0);
            let volume = String::from_utf16_lossy(&name[..end]);
            // Without its last \ it is the volume itself, not its root.
            let path = volume.trim_end_matches('\\').to_string();
            let mut out = [0u8; size_of::<STORAGE_DEVICE_NUMBER>()];
            if let Some(h) = handle(&path, 0)
                && ask(&h, IOCTL_STORAGE_GET_DEVICE_NUMBER, &[], &mut out)
            {
                let number: STORAGE_DEVICE_NUMBER = plain(&out);
                // 7: a disk, not a CD drive.
                if number.DeviceType == 7 {
                    found.push((number.DeviceNumber, path, seen_at(&volume)));
                }
            }
            // SAFETY: as above.
            if unsafe { FindNextVolumeW(find, name.as_mut_ptr(), name.len() as u32) } == 0 {
                break;
            }
        }
        // SAFETY: the search this began.
        unsafe { FindVolumeClose(find) };
        found
    }

    fn seen_at(volume: &str) -> Vec<String> {
        let wide: Vec<u16> = volume.encode_utf16().chain([0]).collect();
        let mut out = [0u16; 1024];
        let mut len = 0;
        // SAFETY: a name ending in 0, and a buffer as long as said.
        let ok = unsafe {
            GetVolumePathNamesForVolumeNameW(
                wide.as_ptr(),
                out.as_mut_ptr(),
                out.len() as u32,
                &mut len,
            )
        };
        if ok == 0 {
            return Vec::new();
        }
        out.split(|c| *c == 0)
            .filter(|p| !p.is_empty())
            .map(String::from_utf16_lossy)
            .collect()
    }

    fn geometry(h: &Handle) -> Option<DISK_GEOMETRY_EX> {
        let mut out = [0u8; 256];
        ask(h, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, &[], &mut out).then(|| plain(&out))
    }

    /// The USB sticks and cards.
    pub fn list() -> Result<Vec<Info>, String> {
        let volumes = volumes();
        let system = std::env::var("SystemDrive").unwrap_or("C:".into()) + "\\";
        let mut found = Vec::new();
        for n in 0..64u32 {
            let path = format!(r"\\.\PhysicalDrive{n}");
            let Some(h) = handle(&path, 0) else {
                continue;
            };
            let query = STORAGE_PROPERTY_QUERY {
                PropertyId: StorageDeviceProperty,
                QueryType: PropertyStandardQuery,
                AdditionalParameters: [0],
            };
            // SAFETY: a plain structure, read as its bytes.
            let input = unsafe {
                std::slice::from_raw_parts(
                    (&raw const query).cast::<u8>(),
                    size_of::<STORAGE_PROPERTY_QUERY>(),
                )
            };
            let mut out = [0u8; 1024];
            if !ask(&h, IOCTL_STORAGE_QUERY_PROPERTY, input, &mut out) {
                continue;
            }
            let d: STORAGE_DEVICE_DESCRIPTOR = plain(&out);
            if d.BusType != BusTypeUsb && d.BusType != BusTypeSd {
                continue;
            }
            // No size: a card reader without a card.
            let Some(g) = geometry(&h).filter(|g| g.DiskSize > 0) else {
                continue;
            };
            let words = |at: u32| -> String {
                let bytes = out.get(at as usize..).filter(|_| at > 0).unwrap_or(&[]);
                let end = bytes.iter().position(|b| *b == 0).unwrap_or(0);
                String::from_utf8_lossy(&bytes[..end]).trim().to_string()
            };
            let name = format!("{} {}", words(d.VendorIdOffset), words(d.ProductIdOffset));
            let places: Vec<String> = volumes
                .iter()
                .filter(|(disk, ..)| *disk == n)
                .flat_map(|(_, _, at)| at.clone())
                .collect();
            if places.iter().any(|p| p.eq_ignore_ascii_case(&system)) {
                continue;
            }
            found.push(Info {
                path,
                name: match name.trim() {
                    "" => "USB drive".into(),
                    n => n.into(),
                },
                bytes: g.DiskSize as u64,
                places,
            });
        }
        Ok(found)
    }

    struct Physical {
        disk: Handle,
        bytes: u64,
        /// Its volumes, locked while this is open.
        _volumes: Vec<Handle>,
    }

    /// Opens a drive, taking it from whatever uses it.
    pub fn open(path: &str) -> Result<Box<dyn Drive>, String> {
        if !list()?.iter().any(|i| i.path == path) {
            return Err("the drive is no longer there".into());
        }
        let number: u32 = path
            .trim_start_matches(r"\\.\PhysicalDrive")
            .parse()
            .map_err(|_| "not a drive")?;
        let mut held = Vec::new();
        for (_, volume, _) in volumes().into_iter().filter(|(n, ..)| *n == number) {
            let h = handle(&volume, GENERIC_READ | GENERIC_WRITE)
                .ok_or_else(|| failed("the drive could not be opened"))?;
            // Explorer or a virus scanner may hold it for a moment.
            let locked = (0..20).any(|i| {
                if i > 0 {
                    std::thread::sleep(std::time::Duration::from_millis(250));
                }
                ask(&h, FSCTL_LOCK_VOLUME, &[], &mut [])
            });
            if !locked {
                return Err(
                    "a program is using the drive: close its files and windows, then try \
                            again"
                        .into(),
                );
            }
            ask(&h, FSCTL_DISMOUNT_VOLUME, &[], &mut []);
            held.push(h);
        }
        let disk = handle(path, GENERIC_READ | GENERIC_WRITE)
            .ok_or_else(|| failed("the drive could not be opened"))?;
        let g = geometry(&disk).ok_or_else(|| failed("the drive's size could not be read"))?;
        if g.Geometry.BytesPerSector != 512 {
            return Err(
                "this drive's sectors are not 512 bytes, which is needed: use another".into(),
            );
        }
        Ok(Box::new(Physical {
            disk,
            bytes: g.DiskSize as u64,
            _volumes: held,
        }))
    }

    impl Physical {
        fn seek(&self, at: u64) -> Result<(), String> {
            // SAFETY: a handle this owns.
            match unsafe { SetFilePointerEx(self.disk.0, at as i64, null_mut(), FILE_BEGIN) } {
                0 => Err(failed("the drive")),
                _ => Ok(()),
            }
        }
    }

    impl Drive for Physical {
        fn bytes(&self) -> u64 {
            self.bytes
        }
        fn write(&mut self, at: u64, data: &[u8]) -> Result<(), String> {
            self.seek(at)?;
            let mut n = 0;
            // SAFETY: the buffer is valid for its length.
            let ok = unsafe {
                WriteFile(
                    self.disk.0,
                    data.as_ptr(),
                    data.len() as u32,
                    &mut n,
                    null_mut(),
                )
            };
            if ok == 0 || n as usize != data.len() {
                return Err(failed("the drive could not be written"));
            }
            Ok(())
        }
        fn read(&mut self, at: u64, data: &mut [u8]) -> Result<(), String> {
            self.seek(at)?;
            let mut n = 0;
            // SAFETY: the buffer is valid for its length.
            let ok = unsafe {
                ReadFile(
                    self.disk.0,
                    data.as_mut_ptr(),
                    data.len() as u32,
                    &mut n,
                    null_mut(),
                )
            };
            if ok == 0 || n as usize != data.len() {
                return Err(failed("the drive could not be read back"));
            }
            Ok(())
        }
        fn flush(&mut self) -> Result<(), String> {
            // SAFETY: a handle this owns. Some drives have nothing to
            // flush, and say so as an error: each write went through.
            unsafe { FlushFileBuffers(self.disk.0) };
            Ok(())
        }
    }

    impl Drop for Physical {
        fn drop(&mut self) {
            // Windows looks at the new table once the volumes are let go.
            ask(&self.disk, IOCTL_DISK_UPDATE_PROPERTIES, &[], &mut []);
        }
    }
}

#[cfg(unix)]
mod raw {
    use crate::job::Drive;
    use std::fs::File;
    use std::os::unix::fs::FileExt;

    pub struct Raw {
        pub file: File,
        pub bytes: u64,
    }

    impl Drive for Raw {
        fn bytes(&self) -> u64 {
            self.bytes
        }
        fn write(&mut self, at: u64, data: &[u8]) -> Result<(), String> {
            self.file
                .write_all_at(data, at)
                .map_err(|e| format!("the drive could not be written: {e}"))
        }
        fn read(&mut self, at: u64, data: &mut [u8]) -> Result<(), String> {
            self.file
                .read_exact_at(data, at)
                .map_err(|e| format!("the drive could not be read back: {e}"))
        }
        fn flush(&mut self) -> Result<(), String> {
            self.file
                .sync_all()
                .map_err(|e| format!("the drive could not be written: {e}"))?;
            // What is read back comes from the drive, not from memory.
            #[cfg(target_os = "linux")]
            // SAFETY: a file this owns, all of it.
            unsafe {
                use std::os::fd::AsRawFd;
                libc::posix_fadvise(self.file.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED);
            }
            Ok(())
        }
    }
}

/// An image file in a drive's place, for tests and virtual machines.
#[cfg(any(unix, windows))]
pub fn image(path: &std::path::Path, bytes: u64) -> Result<Box<dyn crate::job::Drive>, String> {
    use crate::job::Drive;
    use std::io::{Read, Seek, SeekFrom, Write};
    struct Image(std::fs::File, u64);
    impl Drive for Image {
        fn bytes(&self) -> u64 {
            self.1
        }
        fn write(&mut self, at: u64, data: &[u8]) -> Result<(), String> {
            self.0
                .seek(SeekFrom::Start(at))
                .and_then(|_| self.0.write_all(data))
                .map_err(|e| e.to_string())
        }
        fn read(&mut self, at: u64, data: &mut [u8]) -> Result<(), String> {
            self.0
                .seek(SeekFrom::Start(at))
                .and_then(|_| self.0.read_exact(data))
                .map_err(|e| e.to_string())
        }
        fn flush(&mut self) -> Result<(), String> {
            self.0.sync_all().map_err(|e| e.to_string())
        }
    }
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    file.set_len(bytes).map_err(|e| e.to_string())?;
    Ok(Box::new(Image(file, bytes)))
}

#[cfg(target_os = "linux")]
mod sys {
    use super::Info;
    use crate::job::Drive;
    use serde_json::Value;
    use std::process::Command;

    /// The USB sticks and cards in `lsblk`'s answer.
    pub(super) fn parse(json: &str) -> Result<Vec<Info>, String> {
        let v: Value =
            serde_json::from_str(json).map_err(|_| "the drives could not be listed (lsblk)")?;
        fn places(d: &Value, out: &mut Vec<String>) {
            for m in d["mountpoints"].as_array().into_iter().flatten() {
                out.extend(m.as_str().map(str::to_string));
            }
            for c in d["children"].as_array().into_iter().flatten() {
                places(c, out);
            }
        }
        let text = |v: &Value| v.as_str().unwrap_or("").trim().to_string();
        Ok(v["blockdevices"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|d| d["type"] == "disk" && d["ro"] != true)
            .filter(|d| {
                let path = text(&d["path"]);
                d["tran"] == "usb" || (path.starts_with("/dev/mmcblk") && d["rm"] == true)
            })
            .filter_map(|d| {
                let mut seen = Vec::new();
                places(d, &mut seen);
                // The system's own drive.
                let system = |p: &String| {
                    ["/", "/boot", "/usr", "/home", "/var", "[SWAP]", "/boot/efi"]
                        .contains(&p.as_str())
                };
                if seen.iter().any(system) {
                    return None;
                }
                let name = format!("{} {}", text(&d["vendor"]), text(&d["model"]));
                Some(Info {
                    path: text(&d["path"]),
                    name: match name.trim() {
                        "" => "USB drive".into(),
                        n => n.into(),
                    },
                    bytes: d["size"].as_u64().filter(|b| *b > 0)?,
                    places: seen,
                })
            })
            .collect())
    }

    pub fn list() -> Result<Vec<Info>, String> {
        let out = Command::new("lsblk")
            .args([
                "-J",
                "-b",
                "-o",
                "PATH,TYPE,SIZE,TRAN,RM,RO,VENDOR,MODEL,MOUNTPOINTS",
            ])
            .output()
            .map_err(|e| format!("the drives could not be listed (lsblk): {e}"))?;
        parse(&String::from_utf8_lossy(&out.stdout))
    }

    pub fn open(path: &str) -> Result<Box<dyn Drive>, String> {
        use std::os::unix::fs::OpenOptionsExt;
        let info = list()?
            .into_iter()
            .find(|i| i.path == path)
            .ok_or("the drive is no longer there")?;
        for place in &info.places {
            let out = Command::new("umount")
                .arg(place)
                .output()
                .map_err(|e| format!("umount: {e}"))?;
            if !out.status.success() {
                return Err(format!(
                    "a program is using the drive, at {place}: close its files, then try again"
                ));
            }
        }
        // O_EXCL: refused while anything else has the drive.
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_EXCL)
            .open(path)
            .map_err(|e| format!("the drive could not be opened: {e}"))?;
        Ok(Box::new(super::raw::Raw {
            file,
            bytes: info.bytes,
        }))
    }
}

#[cfg(target_os = "macos")]
mod sys {
    use super::Info;
    use crate::job::Drive;
    use plist::{Dictionary, Value};
    use std::process::Command;

    fn diskutil(args: &[&str]) -> Result<Dictionary, String> {
        let fail = |e: &dyn std::fmt::Display| format!("the drives could not be listed: {e}");
        let out = Command::new("/usr/sbin/diskutil")
            .args(args)
            .output()
            .map_err(|e| fail(&e))?;
        Value::from_reader_xml(out.stdout.as_slice())
            .map_err(|e| fail(&e))?
            .into_dictionary()
            .ok_or_else(|| fail(&"not understood"))
    }

    pub fn list() -> Result<Vec<Info>, String> {
        let all = diskutil(&["list", "-plist", "external", "physical"])?;
        let mut found = Vec::new();
        for d in all
            .get("AllDisksAndPartitions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let Some(d) = d.as_dictionary() else { continue };
            let Some(id) = d.get("DeviceIdentifier").and_then(Value::as_string) else {
                continue;
            };
            let info = diskutil(&["info", "-plist", id])?;
            if info.get("Internal").and_then(Value::as_boolean) == Some(true) {
                continue;
            }
            let places = d
                .get("Partitions")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|p| p.as_dictionary()?.get("MountPoint")?.as_string())
                .map(str::to_string)
                .collect();
            let bytes = d
                .get("Size")
                .and_then(Value::as_unsigned_integer)
                .unwrap_or(0);
            let name = info
                .get("MediaName")
                .and_then(Value::as_string)
                .unwrap_or("")
                .trim();
            if bytes > 0 {
                found.push(Info {
                    path: format!("/dev/{id}"),
                    name: if name.is_empty() {
                        "USB drive".into()
                    } else {
                        name.into()
                    },
                    bytes,
                    places,
                });
            }
        }
        Ok(found)
    }

    pub fn open(path: &str) -> Result<Box<dyn Drive>, String> {
        let info = list()?
            .into_iter()
            .find(|i| i.path == path)
            .ok_or("the drive is no longer there")?;
        let out = Command::new("/usr/sbin/diskutil")
            .args(["unmountDisk", "force", path])
            .output()
            .map_err(|e| format!("diskutil: {e}"))?;
        if !out.status.success() {
            return Err("a program is using the drive: close its files, then try again".into());
        }
        // The raw device: faster, and never from memory.
        let raw = path.replacen("/dev/disk", "/dev/rdisk", 1);
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(raw)
            .map_err(|e| format!("the drive could not be opened: {e}"))?;
        Ok(Box::new(super::raw::Raw {
            file,
            bytes: info.bytes,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(size(62_000_000_000), "62.0 GB");
        assert_eq!(size(256_000_000_000), "256 GB");
        assert_eq!(size(1_000_204_886_016), "1.0 TB");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn only_usb_and_cards() {
        let json = r#"{"blockdevices":[
          {"path":"/dev/sda","type":"disk","size":500,"tran":"sata","rm":false,"ro":false,"vendor":"ATA","model":"X","mountpoints":[null]},
          {"path":"/dev/sdb","type":"disk","size":600,"tran":"usb","rm":true,"ro":false,"vendor":"Acme ","model":"Stick ","mountpoints":[null],
           "children":[{"path":"/dev/sdb1","type":"part","mountpoints":["/media/A"]}]},
          {"path":"/dev/sdc","type":"disk","size":600,"tran":"usb","rm":true,"ro":false,"vendor":null,"model":null,"mountpoints":[null],
           "children":[{"path":"/dev/sdc1","type":"part","mountpoints":["/"]}]},
          {"path":"/dev/mmcblk0","type":"disk","size":700,"tran":null,"rm":false,"ro":false,"mountpoints":[null]},
          {"path":"/dev/mmcblk1","type":"disk","size":700,"tran":null,"rm":true,"ro":false,"mountpoints":[null]}]}"#;
        let found = sys::parse(json).unwrap();
        let paths: Vec<&str> = found.iter().map(|i| i.path.as_str()).collect();
        assert_eq!(paths, ["/dev/sdb", "/dev/mmcblk1"]);
        assert_eq!(found[0].name, "Acme Stick");
        assert_eq!(found[0].places, ["/media/A"]);
    }

    /// Listing asks for no rights and works everywhere, with or without a
    /// stick there.
    #[test]
    fn listed() {
        list().unwrap();
        assert!(open("/dev/not-a-drive").is_err());
    }
}
