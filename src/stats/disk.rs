use std::collections::HashSet;
use std::fmt::Write;
use std::path::Path;
use sysinfo::Disks;

use super::{BYTES_PER_GB, PERCENT, unit};

fn apfs_container_id(disk_name: &str) -> &str {
    const DEVICE_PREFIX: &str = "/dev/disk";

    let Some(device_suffix) = disk_name.strip_prefix(DEVICE_PREFIX) else {
        return disk_name;
    };
    let digit_len = device_suffix.bytes().take_while(u8::is_ascii_digit).count();
    if digit_len > 0 && device_suffix[digit_len..].starts_with('s') {
        return &disk_name[..DEVICE_PREFIX.len() + digit_len];
    }

    disk_name
}

#[cfg(target_os = "macos")]
fn get_mount_device_name(mount_point: &Path) -> Option<String> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    // Mount-device lookup is best-effort: callers can still deduplicate by the
    // sysinfo disk name when a path cannot be represented for `statfs`.
    let path = CString::new(mount_point.as_os_str().as_bytes()).ok()?;
    let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statfs(path.as_ptr(), &mut stat) } == 0 {
        let name_bytes: Vec<u8> = stat
            .f_mntfromname
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c as u8)
            .collect();
        String::from_utf8(name_bytes).ok()
    } else {
        None
    }
}

#[cfg(not(target_os = "macos"))]
fn get_mount_device_name(_mount_point: &Path) -> Option<String> {
    None
}

/// Writes the selected disk stats, combined over every disk or, when `mount` is
/// given, for the volume mounted there. Nothing is written while it is unmounted.
pub fn get_disk_stats(
    disks: &Disks,
    mount: Option<&Path>,
    flags: &[&str],
    no_units: bool,
    buf: &mut String,
) {
    let mut seen_containers = HashSet::new();
    let unique_disks: Vec<_> = disks
        .iter()
        .filter(|disk| mount.is_none_or(|mount| disk.mount_point() == mount))
        .filter(|disk| {
            let is_apfs = disk
                .file_system()
                .to_string_lossy()
                .eq_ignore_ascii_case("apfs");
            let device_name = get_mount_device_name(disk.mount_point())
                .unwrap_or_else(|| disk.name().to_string_lossy().into_owned());

            let key = if is_apfs {
                apfs_container_id(&device_name).to_string()
            } else {
                device_name
            };

            seen_containers.insert(key)
        })
        .collect();

    if mount.is_some() && unique_disks.is_empty() {
        return;
    }

    let disk_count = unique_disks.len();
    let (total_space, used_space) = unique_disks.iter().fold((0, 0), |(total, used), disk| {
        (
            total + disk.total_space(),
            used + disk.total_space().saturating_sub(disk.available_space()),
        )
    });
    let disk_usage_percentage = if total_space > 0 {
        ((used_space as f32 / total_space as f32) * PERCENT).round() as u32
    } else {
        0
    };

    for &flag in flags {
        match flag {
            "count" => {
                let _ = write!(buf, "DISK_COUNT=\"{disk_count}\" ");
            }
            "free" => {
                let unit = unit(no_units, "GB");
                let _ = write!(
                    buf,
                    "DISK_FREE=\"{:.1}{unit}\" ",
                    (total_space as f32 - used_space as f32) / BYTES_PER_GB
                );
            }
            "total" => {
                let unit = unit(no_units, "GB");
                let _ = write!(
                    buf,
                    "DISK_TOTAL=\"{:.1}{unit}\" ",
                    total_space as f32 / BYTES_PER_GB
                );
            }
            "used" => {
                let unit = unit(no_units, "GB");
                let _ = write!(
                    buf,
                    "DISK_USED=\"{:.1}{unit}\" ",
                    used_space as f32 / BYTES_PER_GB
                );
            }
            "usage" => {
                let unit = unit(no_units, "%");
                let _ = write!(buf, "DISK_USAGE=\"{disk_usage_percentage}{unit}\" ");
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_disk_stats_all_flags_emit_expected_keys() {
        use crate::cli;

        let disks = Disks::new_with_refreshed_list().unwrap();
        let mut buf = String::new();

        get_disk_stats(&disks, None, cli::ALL_DISK_FLAGS, false, &mut buf);

        assert!(buf.contains("DISK_COUNT="));
        assert!(buf.contains("DISK_FREE="));
        assert!(buf.contains("DISK_TOTAL="));
        assert!(buf.contains("DISK_USED="));
        assert!(buf.contains("DISK_USAGE="));
    }

    #[test]
    fn test_get_disk_stats_unknown_flag_ignored() {
        let disks = Disks::new_with_refreshed_list().unwrap();
        let mut buf = String::new();

        get_disk_stats(&disks, None, &["bogus"], false, &mut buf);

        assert_eq!(buf, "");
    }

    #[test]
    fn test_get_disk_stats_no_units() {
        let disks = Disks::new_with_refreshed_list().unwrap();
        let mut buf = String::new();

        get_disk_stats(&disks, None, &["total"], true, &mut buf);

        if !buf.is_empty() {
            assert!(!buf.contains("GB"));
        }
    }

    #[test]
    fn test_get_disk_stats_empty_flags() {
        let disks = Disks::new_with_refreshed_list().unwrap();
        let mut buf = String::new();

        get_disk_stats(&disks, None, &[], false, &mut buf);

        assert_eq!(buf, "");
    }

    #[test]
    fn test_get_disk_stats_mount_selects_single_volume() {
        let disks = Disks::new_with_refreshed_list().unwrap();
        let root = disks
            .iter()
            .find(|disk| disk.mount_point() == Path::new("/"))
            .expect("a root volume");
        let expected_total = root.total_space() as f32 / BYTES_PER_GB;
        let mut buf = String::new();

        get_disk_stats(
            &disks,
            Some(Path::new("/")),
            &["count", "total"],
            true,
            &mut buf,
        );

        assert_eq!(
            buf,
            format!("DISK_COUNT=\"1\" DISK_TOTAL=\"{expected_total:.1}\" ")
        );
    }

    #[test]
    fn test_get_disk_stats_unmounted_mount_emits_nothing() {
        use crate::cli;

        let disks = Disks::new_with_refreshed_list().unwrap();
        let mut buf = String::new();

        get_disk_stats(
            &disks,
            Some(Path::new("/Volumes/definitely-not-mounted-xyz")),
            cli::ALL_DISK_FLAGS,
            false,
            &mut buf,
        );

        assert_eq!(buf, "");
    }

    #[test]
    fn test_apfs_container_id_extraction() {
        assert_eq!(apfs_container_id("/dev/disk3s1s1"), "/dev/disk3");
        assert_eq!(apfs_container_id("/dev/disk3s5"), "/dev/disk3");
        assert_eq!(apfs_container_id("disk1s2"), "disk1s2");
        assert_eq!(apfs_container_id("/dev/disk4"), "/dev/disk4");
        assert_eq!(apfs_container_id("custom_volume"), "custom_volume");
        assert_eq!(
            apfs_container_id("/Volumes/mydisk1s2"),
            "/Volumes/mydisk1s2"
        );
        assert_eq!(apfs_container_id("mydisk1s2"), "mydisk1s2");
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn test_get_mount_device_name_root() {
        let dev = get_mount_device_name(Path::new("/"));
        assert!(dev.is_some());
        assert!(dev.unwrap().starts_with("/dev/disk"));
    }
}
