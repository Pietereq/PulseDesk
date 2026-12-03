use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE,
    KEY_ENUMERATE_SUB_KEYS, KEY_QUERY_VALUE, KEY_WOW64_64KEY, REG_DWORD, REG_EXPAND_SZ, REG_SZ,
};

const WINDHAWK_MODS_BASE: &str = r"SOFTWARE\Windhawk\Engine\Mods";
const WINDHAWK_WRITABLE_BASE: &str = r"SOFTWARE\Windhawk\Engine\ModsWritable";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn from_hex(s: &str) -> Option<Self> {
        let s = s.trim().trim_start_matches('#');
        if s.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&s[0..2], 16).ok()?;
        let g = u8::from_str_radix(&s[2..4], 16).ok()?;
        let b = u8::from_str_radix(&s[4..6], 16).ok()?;
        Some(Self { r, g, b })
    }

    /// Format `(1 << 24) | (R << 16) | (G << 8) | B`
    pub fn from_windhawk_dword(v: u32) -> Option<Self> {
        if (v & (1 << 24)) == 0 {
            return None;
        }
        Some(Self {
            r: ((v >> 16) & 0xFF) as u8,
            g: ((v >> 8) & 0xFF) as u8,
            b: (v & 0xFF) as u8,
        })
    }

    /// Derive a pleasant harmonious secondary hue when `liveArtColor2` is absent
    pub fn derive_secondary(self) -> Self {
        let r = self.r as f32 / 255.0;
        let g = self.g as f32 / 255.0;
        let b = self.b as f32 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;
        let d = max - min;
        let (mut h, s) = if d.abs() < 1e-5 {
            (220.0, 0.65)
        } else {
            let s = if l > 0.5 {
                d / (2.0 - max - min)
            } else {
                d / (max + min)
            };
            let h = if (max - r).abs() < 1e-5 {
                60.0 * (((g - b) / d) % 6.0)
            } else if (max - g).abs() < 1e-5 {
                60.0 * (((b - r) / d) + 2.0)
            } else {
                60.0 * (((r - g) / d) + 4.0)
            };
            ((h + 360.0) % 360.0, s)
        };
        h = (h + 38.0) % 360.0;
        hsl_to_rgb(h, s.clamp(0.45, 0.9), l.clamp(0.42, 0.65))
    }
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Rgb {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r1, g1, b1) = match h as u32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Rgb::new(
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindhawkState {
    pub connected: bool,
    pub mod_key: Option<String>,
    pub from_album_art: bool,
    pub primary: Rgb,
    pub secondary: Rgb,
}

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn open_hklm_key(path: &str, access: u32) -> Option<HKEY> {
    let wide = to_wide_null(path);
    let mut hkey: HKEY = ptr::null_mut();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            wide.as_ptr(),
            0,
            access | KEY_WOW64_64KEY,
            &mut hkey,
        )
    };
    if status == ERROR_SUCCESS {
        Some(hkey)
    } else {
        None
    }
}

fn read_dword(hkey: HKEY, name: &str) -> Option<u32> {
    let wide = to_wide_null(name);
    let mut value_type: u32 = 0;
    let mut value: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegQueryValueExW(
            hkey,
            wide.as_ptr(),
            ptr::null_mut(),
            &mut value_type,
            (&mut value as *mut u32) as *mut u8,
            &mut size,
        )
    };
    if status == ERROR_SUCCESS && value_type == REG_DWORD && size == 4 {
        Some(value)
    } else {
        None
    }
}

fn read_string(hkey: HKEY, name: &str) -> Option<String> {
    let wide = to_wide_null(name);
    let mut value_type: u32 = 0;
    let mut size: u32 = 0;
    let status = unsafe {
        RegQueryValueExW(
            hkey,
            wide.as_ptr(),
            ptr::null_mut(),
            &mut value_type,
            ptr::null_mut(),
            &mut size,
        )
    };
    if status != ERROR_SUCCESS
        || (value_type != REG_SZ && value_type != REG_EXPAND_SZ)
        || size == 0
    {
        return None;
    }
    let u16_len = (size as usize + 1) / 2;
    let mut buf = vec![0u16; u16_len];
    let status2 = unsafe {
        RegQueryValueExW(
            hkey,
            wide.as_ptr(),
            ptr::null_mut(),
            &mut value_type,
            buf.as_mut_ptr() as *mut u8,
            &mut size,
        )
    };
    if status2 != ERROR_SUCCESS {
        return None;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..end]))
}

fn discover_dynamic_island_subkeys() -> Vec<String> {
    let mut candidates = vec![
        "local@dynamic-island-fork".to_string(),
        "dynamic-island-fork".to_string(),
    ];

    for base in [WINDHAWK_WRITABLE_BASE, WINDHAWK_MODS_BASE] {
        let Some(hroot) = open_hklm_key(base, KEY_ENUMERATE_SUB_KEYS | KEY_QUERY_VALUE) else {
            continue;
        };
        let mut idx: u32 = 0;
        loop {
            let mut name_buf = [0u16; 256];
            let mut name_len: u32 = name_buf.len() as u32;
            let status = unsafe {
                RegEnumKeyExW(
                    hroot,
                    idx,
                    name_buf.as_mut_ptr(),
                    &mut name_len,
                    ptr::null_mut(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                )
            };
            if status != ERROR_SUCCESS {
                break;
            }
            idx += 1;
            let sub = String::from_utf16_lossy(&name_buf[..name_len as usize]);
            if sub.to_ascii_lowercase().contains("dynamic-island")
                && !candidates.iter().any(|c| c.eq_ignore_ascii_case(&sub))
            {
                candidates.push(sub);
            }
        }
        unsafe { RegCloseKey(hroot) };
    }
    candidates
}

fn read_accent_from_settings(mod_sub: &str) -> Option<Rgb> {
    let paths = [
        format!(r"{WINDHAWK_MODS_BASE}\{mod_sub}\Settings"),
        format!(r"{WINDHAWK_WRITABLE_BASE}\{mod_sub}\Settings"),
    ];
    for path in &paths {
        if let Some(hkey) = open_hklm_key(path, KEY_QUERY_VALUE) {
            let color = read_string(hkey, "accentColor")
                .and_then(|s| Rgb::from_hex(&s))
                .or_else(|| {
                    read_dword(hkey, "accentColor").and_then(|v| {
                        Rgb::from_windhawk_dword(v).or_else(|| {
                            if v != 0 {
                                Some(Rgb::new(
                                    ((v >> 16) & 0xFF) as u8,
                                    ((v >> 8) & 0xFF) as u8,
                                    (v & 0xFF) as u8,
                                ))
                            } else {
                                None
                            }
                        })
                    })
                });
            unsafe { RegCloseKey(hkey) };
            if color.is_some() {
                return color;
            }
        }
    }
    None
}

pub fn poll(fallback_c1: Rgb, fallback_c2: Rgb) -> WindhawkState {
    let candidates = discover_dynamic_island_subkeys();
    let mut found_mod: Option<String> = None;

    for sub in &candidates {
        let storage_paths = [
            format!(r"{WINDHAWK_WRITABLE_BASE}\{sub}\LocalStorage"),
            format!(r"{WINDHAWK_WRITABLE_BASE}\{sub}\Storage"),
            format!(r"{WINDHAWK_WRITABLE_BASE}\{sub}"),
        ];
        for storage_path in &storage_paths {
            if let Some(hkey) = open_hklm_key(storage_path, KEY_QUERY_VALUE) {
                if found_mod.is_none() {
                    found_mod = Some(sub.clone());
                }
                let art1 = read_dword(hkey, "liveArtColor").and_then(Rgb::from_windhawk_dword);
                let art2 = read_dword(hkey, "liveArtColor2").and_then(Rgb::from_windhawk_dword);
                unsafe { RegCloseKey(hkey) };

                if let Some(primary) = art1 {
                    let secondary = art2.unwrap_or_else(|| primary.derive_secondary());
                    return WindhawkState {
                        connected: true,
                        mod_key: Some(sub.clone()),
                        from_album_art: true,
                        primary,
                        secondary,
                    };
                }
            }
        }
    }

    if let Some(sub) = found_mod {
        let primary = read_accent_from_settings(&sub).unwrap_or(fallback_c1);
        let secondary = primary.derive_secondary();
        return WindhawkState {
            connected: true,
            mod_key: Some(sub),
            from_album_art: false,
            primary,
            secondary,
        };
    }

    WindhawkState {
        connected: false,
        mod_key: None,
        from_album_art: false,
        primary: fallback_c1,
        secondary: fallback_c2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polls_windhawk_registry_cleanly() {
        let st = poll(Rgb::new(0x4C, 0x8B, 0xF5), Rgb::new(0x7E, 0x57, 0xFF));
        eprintln!(
            "Windhawk poll: connected={} mod={:?} from_art={} c1={} c2={}",
            st.connected,
            st.mod_key,
            st.from_album_art,
            st.primary.to_hex(),
            st.secondary.to_hex()
        );
    }
}
