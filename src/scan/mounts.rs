//! Mount tables and filesystem classification, per OS (spec 06 §4, 07 §2, 08 §4).
//!
//! The engine asks for a class only when a subdirectory's mount key differs from its parent's.

use std::path::Path;

use super::backend::MountClass;

/// What is known about the mounts on this system, loaded once per scan.
#[derive(Debug, Default)]
pub struct MountTable {
    /// Linux: mount point (as bytes, escapes decoded) → filesystem type, from
    /// `/proc/self/mountinfo`. `None` if it couldn't be read.
    #[cfg(target_os = "linux")]
    by_point: Option<std::collections::HashMap<Vec<u8>, String>>,
}

impl MountTable {
    /// Reads the system's mount table.
    pub fn load() -> MountTable {
        #[cfg(target_os = "linux")]
        {
            let by_point = std::fs::read("/proc/self/mountinfo")
                .ok()
                .map(|text| parse_mountinfo(&text));
            MountTable { by_point }
        }
        #[cfg(not(target_os = "linux"))]
        {
            MountTable::default()
        }
    }

    /// Classifies the filesystem at `path`, a directory on a different device than its parent.
    #[cfg(target_os = "linux")]
    pub fn classify(&self, path: &Path) -> MountClass {
        use std::os::unix::ffi::OsStrExt;
        let Some(table) = &self.by_point else {
            return MountClass::Normal;
        };
        match table.get(path.as_os_str().as_bytes()) {
            Some(fstype) => linux_class(fstype),
            // A new device that is no mount point: a btrfs subvolume, part of the same mount.
            None => MountClass::NotMount,
        }
    }

    /// Classifies the filesystem at `path`, a directory on a different device than its parent.
    #[cfg(target_os = "macos")]
    pub fn classify(&self, path: &Path) -> MountClass {
        if path == Path::new(MACOS_DATA_VOLUME) {
            return MountClass::DuplicateView;
        }
        let Ok(stat) = rustix::fs::statfs(path) else {
            return MountClass::Normal;
        };
        let field = |chars: &[std::ffi::c_char]| -> Vec<u8> {
            chars
                .iter()
                .take_while(|&&c| c != 0)
                .map(|&c| c.to_ne_bytes()[0])
                .collect()
        };
        let fstype = String::from_utf8_lossy(&field(&stat.f_fstypename)).into_owned();
        let mounted_on = field(&stat.f_mntonname);
        let local = stat.f_flags & MNT_LOCAL != 0;
        macos_class(&fstype, local, &mounted_on)
    }

    /// Windows never enters another volume: mount points are reparse points (spec 09 §2).
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    pub fn classify(&self, _path: &Path) -> MountClass {
        MountClass::Normal
    }
}

/// Where macOS mounts the Data volume, reached again through firmlinks from `/` (spec 08 §4).
pub const MACOS_DATA_VOLUME: &str = "/System/Volumes/Data";

/// `MNT_LOCAL` in `statfs.f_flags` on macOS.
#[cfg(target_os = "macos")]
const MNT_LOCAL: u32 = 0x0000_1000;

/// Parses `/proc/self/mountinfo` into mount point → filesystem type. When several mounts share a
/// mount point, the last (the one on top) wins.
pub fn parse_mountinfo(text: &[u8]) -> std::collections::HashMap<Vec<u8>, String> {
    let mut map = std::collections::HashMap::new();
    for line in text.split(|&b| b == b'\n') {
        let fields: Vec<&[u8]> = line.split(|&b| b == b' ').collect();
        // id parent major:minor root mount-point options [optional…] - fstype source super-options
        let Some(dash) = fields.iter().position(|f| *f == b"-") else {
            continue;
        };
        let (Some(point), Some(fstype)) = (fields.get(4), fields.get(dash + 1)) else {
            continue;
        };
        if dash < 6 {
            continue;
        }
        map.insert(
            unescape_octal(point),
            String::from_utf8_lossy(fstype).into_owned(),
        );
    }
    map
}

/// Decodes the `\ooo` octal escapes mountinfo uses for spaces, tabs, newlines, and backslashes.
fn unescape_octal(field: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(field.len());
    let mut i = 0;
    while i < field.len() {
        if field[i] == b'\\' && i + 3 < field.len() {
            let digits = &field[i + 1..i + 4];
            if digits.iter().all(|d| (b'0'..=b'7').contains(d)) {
                let value = digits
                    .iter()
                    .fold(0u32, |acc, d| acc * 8 + u32::from(d - b'0'));
                if let Ok(byte) = u8::try_from(value) {
                    out.push(byte);
                    i += 4;
                    continue;
                }
            }
        }
        out.push(field[i]);
        i += 1;
    }
    out
}

/// The class of a Linux filesystem type (spec 07 §2).
pub fn linux_class(fstype: &str) -> MountClass {
    match fstype {
        "proc" | "sysfs" | "devtmpfs" | "devpts" | "cgroup" | "cgroup2" | "debugfs" | "tracefs"
        | "securityfs" | "pstore" | "bpf" | "configfs" | "fusectl" | "mqueue" | "hugetlbfs"
        | "autofs" | "binfmt_misc" | "efivarfs" | "rpc_pipefs" | "nsfs" => MountClass::Virtual,
        "squashfs" | "overlay" | "fuse.squashfuse" => MountClass::Image,
        "nfs" | "nfs4" | "cifs" | "smb3" | "9p" | "ceph" | "glusterfs" | "fuse.sshfs"
        | "fuse.rclone" | "davfs" | "fuse.davfs" | "afs" => MountClass::Network,
        _ => MountClass::Normal,
    }
}

/// The class of a macOS filesystem (spec 08). `mounted_on` is where the volume is mounted: the
/// volumes of the system's APFS volume group (`/` and `/System/Volumes/…`, which firmlinks reach
/// from `/`) count as one filesystem with `/`.
pub fn macos_class(fstype: &str, local: bool, mounted_on: &[u8]) -> MountClass {
    match fstype {
        "devfs" | "autofs" | "fdesc" => MountClass::Virtual,
        "nfs" | "smbfs" | "afpfs" | "webdav" | "ftp" | "cifs" => MountClass::Network,
        _ if !local => MountClass::Network,
        _ if mounted_on == b"/" || mounted_on.starts_with(b"/System/Volumes/") => {
            MountClass::NotMount
        }
        _ => MountClass::Normal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &[u8] = b"\
22 1 0:21 / /proc rw,nosuid,nodev,noexec,relatime shared:12 - proc proc rw
25 1 259:2 / / rw,relatime shared:1 - ext4 /dev/nvme0n1p2 rw
30 25 0:26 / /sys rw,nosuid shared:7 - sysfs sysfs rw
41 25 7:1 / /snap/core22/1234 ro,nodev,relatime shared:20 - squashfs /dev/loop1 ro
52 25 0:45 / /mnt/my\\040share rw,relatime shared:30 - cifs //nas/share rw
53 25 0:46 / /tmp rw shared:31 master:2 - tmpfs tmpfs rw
54 53 0:47 / /tmp rw shared:32 - overlay overlay rw
";

    #[test]
    fn mountinfo_is_parsed() {
        let map = parse_mountinfo(SAMPLE);
        assert_eq!(
            map.get(b"/proc".as_slice()).map(String::as_str),
            Some("proc")
        );
        assert_eq!(map.get(b"/".as_slice()).map(String::as_str), Some("ext4"));
        assert_eq!(
            map.get(b"/mnt/my share".as_slice()).map(String::as_str),
            Some("cifs")
        );
        // The later mount on the same point is the one on top.
        assert_eq!(
            map.get(b"/tmp".as_slice()).map(String::as_str),
            Some("overlay")
        );
    }

    #[test]
    fn linux_classes() {
        assert_eq!(linux_class("proc"), MountClass::Virtual);
        assert_eq!(linux_class("squashfs"), MountClass::Image);
        assert_eq!(linux_class("nfs4"), MountClass::Network);
        assert_eq!(linux_class("fuse.sshfs"), MountClass::Network);
        assert_eq!(linux_class("tmpfs"), MountClass::Normal);
        assert_eq!(linux_class("btrfs"), MountClass::Normal);
        assert_eq!(linux_class("fuse"), MountClass::Normal);
    }

    #[test]
    fn macos_classes() {
        assert_eq!(macos_class("devfs", true, b"/dev"), MountClass::Virtual);
        assert_eq!(
            macos_class("smbfs", false, b"/Volumes/nas"),
            MountClass::Network
        );
        assert_eq!(
            macos_class("osxfuse", false, b"/Volumes/x"),
            MountClass::Network
        );
        assert_eq!(
            macos_class("apfs", true, b"/System/Volumes/Data"),
            MountClass::NotMount
        );
        assert_eq!(
            macos_class("apfs", true, b"/Volumes/Backup"),
            MountClass::Normal
        );
        assert_eq!(
            macos_class("exfat", true, b"/Volumes/CARD"),
            MountClass::Normal
        );
    }
}
