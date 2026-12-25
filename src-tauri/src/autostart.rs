//! "Start with Windows" registration for the current user.
//!
//! Uses the same `HKCU\...\Run` value as the installer (`hooks.nsh`), so the in-app switch,
//! the installer prompt and the uninstaller all manage a single entry. The on/off state that
//! Task Manager keeps separately (`StartupApproved`) is honoured as well.
//!
//! Only one-shot registry helpers on the predefined HKCU key are used, so there are no key
//! handles to open or close.

use std::ffi::{c_void, OsStr};
use std::os::windows::ffi::OsStrExt;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_PATH_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR,
};
use windows::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_ANY,
};

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const APPROVED_KEY: PCWSTR =
    w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
/// Must match the value name written and removed by `hooks.nsh`.
const VALUE_NAME: PCWSTR = w!("sys4");

/// True when the app is registered and has not been switched off in Task Manager.
pub fn is_enabled() -> Result<bool, String> {
    let registered = read_value(RUN_KEY)?.is_some_and(|data| has_text(&data));
    Ok(registered && !is_disabled(read_value(APPROVED_KEY)?.as_deref()))
}

/// Register or unregister the running executable and return the resulting state.
pub fn set_enabled(enabled: bool) -> Result<bool, String> {
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        write_string(RUN_KEY, &run_command(exe.as_os_str()))?;
        // A leftover "disabled" flag from Task Manager would silently override the entry.
        delete_value(APPROVED_KEY)?;
    } else {
        delete_value(RUN_KEY)?;
    }
    is_enabled()
}

// ───────────────────────────── Pure helpers ─────────────────────────────

/// `"<exe>" --autostart` as NUL-terminated UTF-16. The path is quoted because it may have spaces.
fn run_command(exe: &OsStr) -> Vec<u16> {
    let quote = u16::from(b'"');
    std::iter::once(quote)
        .chain(exe.encode_wide())
        .chain(std::iter::once(quote))
        .chain(" --autostart\0".encode_utf16())
        .collect()
}

/// Whether raw UTF-16 registry data holds anything besides NUL terminators.
fn has_text(data: &[u8]) -> bool {
    data.iter().any(|&b| b != 0)
}

/// Task Manager marks a disabled entry with an odd first byte; no record means enabled.
fn is_disabled(data: Option<&[u8]>) -> bool {
    data.and_then(|d| d.first()).is_some_and(|flag| flag & 1 == 1)
}

fn is_not_found(err: WIN32_ERROR) -> bool {
    err == ERROR_FILE_NOT_FOUND || err == ERROR_PATH_NOT_FOUND
}

fn check(err: WIN32_ERROR) -> Result<(), String> {
    if err == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(windows::core::Error::from(err.to_hresult()).to_string())
    }
}

/// Like `check`, but an already missing key or value counts as success.
fn check_deleted(err: WIN32_ERROR) -> Result<(), String> {
    if is_not_found(err) {
        Ok(())
    } else {
        check(err)
    }
}

// ───────────────────────────── Registry access ─────────────────────────────

/// Raw bytes of our value under `key`, or `None` when the key or value does not exist.
fn read_value(key: PCWSTR) -> Result<Option<Vec<u8>>, String> {
    // Starts large enough for any normal entry; grows if the registry asks for more.
    let mut buf = vec![0u8; 1024];
    loop {
        let mut len = buf.len() as u32;
        let err = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key,
                VALUE_NAME,
                RRF_RT_ANY,
                None,
                Some(buf.as_mut_ptr() as *mut c_void),
                Some(&mut len),
            )
        };
        if err == ERROR_MORE_DATA {
            let grown = (len as usize).max(buf.len() * 2);
            buf.resize(grown, 0);
            continue;
        }
        if is_not_found(err) {
            return Ok(None);
        }
        check(err)?;
        buf.truncate(len as usize);
        return Ok(Some(buf));
    }
}

fn write_string(key: PCWSTR, value: &[u16]) -> Result<(), String> {
    check(unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key,
            VALUE_NAME,
            REG_SZ.0,
            Some(value.as_ptr() as *const c_void),
            std::mem::size_of_val(value) as u32,
        )
    })
}

fn delete_value(key: PCWSTR) -> Result<(), String> {
    check_deleted(unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key, VALUE_NAME) })
}

#[cfg(test)]
mod tests {
    // These tests never write to the registry: the real Run entry belongs to the user.
    use super::*;
    use windows::Win32::Foundation::ERROR_ACCESS_DENIED;

    #[test]
    fn run_command_quotes_path_and_is_nul_terminated() {
        let cmd = run_command(OsStr::new(r"C:\Program Files\시스템\sys4.exe"));
        assert_eq!(cmd.last(), Some(&0));
        assert_eq!(
            String::from_utf16(&cmd[..cmd.len() - 1]).unwrap(),
            r#""C:\Program Files\시스템\sys4.exe" --autostart"#
        );
    }

    #[test]
    fn empty_value_is_not_text() {
        assert!(!has_text(&[]));
        assert!(!has_text(&[0, 0]));
        assert!(has_text(&[b'a', 0, 0, 0]));
    }

    #[test]
    fn startup_approved_flag() {
        assert!(!is_disabled(None));
        assert!(!is_disabled(Some(&[])));
        assert!(!is_disabled(Some(&[2, 0, 0, 0])));
        assert!(!is_disabled(Some(&[6, 0, 0, 0])));
        assert!(is_disabled(Some(&[3, 0, 0, 0])));
        assert!(is_disabled(Some(&[7, 0, 0, 0])));
    }

    #[test]
    fn deleting_a_missing_value_is_ok() {
        assert!(check_deleted(ERROR_SUCCESS).is_ok());
        assert!(check_deleted(ERROR_FILE_NOT_FOUND).is_ok());
        assert!(check_deleted(ERROR_PATH_NOT_FOUND).is_ok());
        assert!(check_deleted(ERROR_ACCESS_DENIED).is_err());
        assert!(check(ERROR_FILE_NOT_FOUND).is_err());
    }
}
