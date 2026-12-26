//! One user-controlled Windows Startup Apps entry. Do not rewrite it at logon.
use crate::win::{wide, H};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::null_mut;

const HKCU: H = 0x8000_0001u32 as i32 as H;
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "Baddel";
const REG_SZ: u32 = 1;
const RRF_RT_REG_SZ: u32 = 2;
const NOT_FOUND: i32 = 2;
const LIMIT: usize = 260;
const SUFFIX: &str = "\" --startup";

#[link(name = "advapi32")]
extern "system" {
    fn RegGetValueW(
        key: H,
        sub: *const u16,
        name: *const u16,
        flags: u32,
        kind: *mut u32,
        data: *mut u16,
        bytes: *mut u32,
    ) -> i32;
    fn RegSetKeyValueW(
        key: H,
        sub: *const u16,
        name: *const u16,
        kind: u32,
        data: *const u16,
        bytes: u32,
    ) -> i32;
    fn RegDeleteKeyValueW(key: H, sub: *const u16, name: *const u16) -> i32;
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Off,
    ThisCopy,
    OtherCopy,
    Unavailable,
}

fn command(exe: &Path) -> Option<Vec<u16>> {
    if !exe.is_absolute() {
        return None;
    }
    let mut value = vec![b'"' as u16];
    value.extend(exe.as_os_str().encode_wide());
    value.extend(SUFFIX.encode_utf16());
    if value.len() > LIMIT {
        return None;
    }
    value.push(0);
    Some(value)
}

fn classify(existing: &[u16], current: Option<&[u16]>) -> Entry {
    if Some(existing) == current {
        return Entry::ThisCopy;
    }
    // Recognize an earlier Baddel release without replacing unrelated entries.
    let s = String::from_utf16_lossy(existing);
    if let Some(path) = s
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix(&format!("{SUFFIX}\0")))
    {
        if !path.contains(['"', '\0'])
            && Path::new(path).is_absolute()
            && Path::new(path)
                .file_name()
                .is_some_and(|v| v.eq_ignore_ascii_case("Baddel.exe"))
        {
            return Entry::OtherCopy;
        }
    }
    Entry::Unavailable
}

fn read(current: Option<&[u16]>) -> Entry {
    let mut data = [0u16; LIMIT + 1];
    let mut bytes = std::mem::size_of_val(&data) as u32;
    let result = unsafe {
        RegGetValueW(
            HKCU,
            wide(RUN).as_ptr(),
            wide(NAME).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            data.as_mut_ptr(),
            &mut bytes,
        )
    };
    match result {
        NOT_FOUND => Entry::Off,
        0 if bytes > 0 && bytes % 2 == 0 && bytes as usize <= std::mem::size_of_val(&data) => {
            classify(&data[..(bytes / 2) as usize], current)
        }
        _ => Entry::Unavailable,
    }
}

pub fn state() -> Entry {
    let current = std::env::current_exe().ok().and_then(|p| command(&p));
    read(current.as_deref())
}

pub fn set(enable: bool) -> bool {
    let Some(cmd) = std::env::current_exe().ok().and_then(|p| command(&p)) else {
        return false;
    };
    let desired = if enable { Entry::ThisCopy } else { Entry::Off };
    let current = read(Some(&cmd));
    if current == desired {
        return true;
    }
    if current == Entry::Unavailable || (!enable && current != Entry::ThisCopy) {
        return false;
    }
    let sub = wide(RUN);
    let name = wide(NAME);
    let status = unsafe {
        if enable {
            RegSetKeyValueW(
                HKCU,
                sub.as_ptr(),
                name.as_ptr(),
                REG_SZ,
                cmd.as_ptr(),
                (cmd.len() * 2) as u32,
            )
        } else {
            RegDeleteKeyValueW(HKCU, sub.as_ptr(), name.as_ptr())
        }
    };
    status == 0 && read(Some(&cmd)) == desired
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quotes_unicode_and_spaces() {
        let exe = Path::new(r"C:\My Tools\بدّل\Baddel.exe");
        let cmd = command(exe).unwrap();
        assert_eq!(cmd, wide(r#""C:\My Tools\بدّل\Baddel.exe" --startup"#));
        assert_eq!(classify(&cmd, Some(&cmd)), Entry::ThisCopy);
    }
    #[test]
    fn distinguishes_moved_copy_from_unrelated_values() {
        let old = command(Path::new(r"C:\old\Baddel.exe")).unwrap();
        let new = command(Path::new(r"C:\new\Baddel.exe")).unwrap();
        assert_eq!(classify(&old, Some(&new)), Entry::OtherCopy);
        for s in [
            r#""C:\other.exe" --startup"#,
            r#""C:\Baddel.exe" --other"#,
            r#""x" "C:\Baddel.exe" --startup"#,
            "",
        ] {
            assert_eq!(classify(&wide(s), Some(&new)), Entry::Unavailable);
        }
    }
    #[test]
    fn never_truncates_or_registers_a_relative_path() {
        assert!(command(Path::new("Baddel.exe")).is_none());
        let path = |n| format!("C:\\{}\\Baddel.exe", "x".repeat(n));
        let room = LIMIT - path(0).len() - 1 - SUFFIX.len();
        assert_eq!(command(Path::new(&path(room))).unwrap().len(), LIMIT + 1);
        assert!(command(Path::new(&path(room + 1))).is_none());
    }
}
