use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ,
};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "PulseDesk";

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

pub fn is_enabled() -> bool {
    let key_w = to_wide_null(RUN_KEY);
    let val_w = to_wide_null(VALUE_NAME);
    let mut hkey: HKEY = ptr::null_mut();
    let st = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            key_w.as_ptr(),
            0,
            KEY_QUERY_VALUE,
            &mut hkey,
        )
    };
    if st != ERROR_SUCCESS {
        return false;
    }
    let mut vtype: u32 = 0;
    let mut size: u32 = 0;
    let res = unsafe {
        RegQueryValueExW(
            hkey,
            val_w.as_ptr(),
            ptr::null_mut(),
            &mut vtype,
            ptr::null_mut(),
            &mut size,
        )
    };
    unsafe { RegCloseKey(hkey) };
    res == ERROR_SUCCESS && size > 0
}

pub fn set_enabled(enable: bool, start_minimized: bool) -> Result<(), String> {
    let key_w = to_wide_null(RUN_KEY);
    let val_w = to_wide_null(VALUE_NAME);
    let mut hkey: HKEY = ptr::null_mut();
    let st = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            key_w.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
    };
    if st != ERROR_SUCCESS {
        return Err(format!("Nie udało się otworzyć klucza Run (err={st})"));
    }

    let result = if enable {
        let exe = std::env::current_exe()
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .to_string();
        let cmd = if start_minimized {
            format!("\"{exe}\" --minimized")
        } else {
            format!("\"{exe}\"")
        };
        let data_w = to_wide_null(&cmd);
        let byte_len = (data_w.len() * std::mem::size_of::<u16>()) as u32;
        let rc = unsafe {
            RegSetValueExW(
                hkey,
                val_w.as_ptr(),
                0,
                REG_SZ,
                data_w.as_ptr() as *const u8,
                byte_len,
            )
        };
        if rc == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(format!("Błąd zapisu autostartu (err={rc})"))
        }
    } else {
        let _ = unsafe { RegDeleteValueW(hkey, val_w.as_ptr()) };
        Ok(())
    };

    unsafe { RegCloseKey(hkey) };
    result
}
