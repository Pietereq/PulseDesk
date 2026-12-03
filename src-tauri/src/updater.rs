use std::ffi::OsStr;
use std::fs::File;
use std::io::Write;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::process::Command;
use std::ptr;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use windows_sys::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpCrackUrl, WinHttpOpen, WinHttpOpenRequest,
    WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WinHttpSetOption, URL_COMPONENTS, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
    WINHTTP_FLAG_SECURE, WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS,
    WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
};

pub const GITHUB_OWNER: &str = "Pietereq";
pub const GITHUB_REPO: &str = "PulseDesk";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_name: String,
    pub release_notes: String,
    pub release_url: String,
    pub published_at: Option<String>,
    pub installer_url: Option<String>,
    pub installer_name: Option<String>,
    pub installer_size: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgress {
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: u8,
    pub stage: String, // downloading | launching | done
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    html_url: String,
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

pub fn parse_semver(v: &str) -> (u64, u64, u64) {
    let clean = v
        .trim()
        .trim_start_matches('v')
        .trim_start_matches('V')
        .split('-')
        .next()
        .unwrap_or("0.0.0");
    let mut parts = clean.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    parse_semver(latest) > parse_semver(current)
}

struct ParsedUrl {
    host: String,
    path: String,
    port: u16,
    is_https: bool,
}

fn crack_url(url: &str) -> Result<ParsedUrl, String> {
    let wide = to_wide_null(url);
    let mut host_buf = vec![0u16; 256];
    let mut path_buf = vec![0u16; 2048];
    let mut extra_buf = vec![0u16; 1024];

    let mut comps: URL_COMPONENTS = unsafe { std::mem::zeroed() };
    comps.dwStructSize = std::mem::size_of::<URL_COMPONENTS>() as u32;
    comps.lpszHostName = host_buf.as_mut_ptr();
    comps.dwHostNameLength = host_buf.len() as u32;
    comps.lpszUrlPath = path_buf.as_mut_ptr();
    comps.dwUrlPathLength = path_buf.len() as u32;
    comps.lpszExtraInfo = extra_buf.as_mut_ptr();
    comps.dwExtraInfoLength = extra_buf.len() as u32;

    let ok = unsafe { WinHttpCrackUrl(wide.as_ptr(), (wide.len() - 1) as u32, 0, &mut comps) };
    if ok == 0 {
        return Err(format!("Nieprawidłowy adres URL: {url}"));
    }

    let host = String::from_utf16_lossy(&host_buf[..comps.dwHostNameLength as usize]);
    let mut path = String::from_utf16_lossy(&path_buf[..comps.dwUrlPathLength as usize]);
    if comps.dwExtraInfoLength > 0 {
        path.push_str(&String::from_utf16_lossy(
            &extra_buf[..comps.dwExtraInfoLength as usize],
        ));
    }
    if path.is_empty() {
        path = "/".to_string();
    }

    Ok(ParsedUrl {
        host,
        path,
        port: comps.nPort,
        is_https: comps.nScheme == 2, // INTERNET_SCHEME_HTTPS = 2
    })
}

fn http_get_to_writer<W: Write, F: FnMut(u64, u64)>(
    url: &str,
    accept_header: &str,
    writer: &mut W,
    mut on_progress: F,
) -> Result<u32, String> {
    let parsed = crack_url(url)?;
    let ua = to_wide_null(&format!("PulseDesk/{CURRENT_VERSION}"));
    let host_w = to_wide_null(&parsed.host);
    let path_w = to_wide_null(&parsed.path);
    let method_w = to_wide_null("GET");
    let headers_w = to_wide_null(&format!("Accept: {accept_header}\r\n"));

    unsafe {
        let h_session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        );
        if h_session.is_null() {
            return Err("WinHttpOpen nie powiodło się".into());
        }

        let policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        WinHttpSetOption(
            h_session,
            WINHTTP_OPTION_REDIRECT_POLICY,
            (&policy as *const u32) as *const _,
            std::mem::size_of::<u32>() as u32,
        );

        let h_connect = WinHttpConnect(h_session, host_w.as_ptr(), parsed.port, 0);
        if h_connect.is_null() {
            WinHttpCloseHandle(h_session);
            return Err(format!("Nie udało się połączyć z {}", parsed.host));
        }

        let flags = if parsed.is_https {
            WINHTTP_FLAG_SECURE
        } else {
            0
        };
        let h_request = WinHttpOpenRequest(
            h_connect,
            method_w.as_ptr(),
            path_w.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            flags,
        );
        if h_request.is_null() {
            WinHttpCloseHandle(h_connect);
            WinHttpCloseHandle(h_session);
            return Err("WinHttpOpenRequest nie powiodło się".into());
        }

        let sent = WinHttpSendRequest(
            h_request,
            headers_w.as_ptr(),
            (headers_w.len() - 1) as u32,
            ptr::null(),
            0,
            0,
            0,
        );
        if sent == 0 || WinHttpReceiveResponse(h_request, ptr::null_mut()) == 0 {
            WinHttpCloseHandle(h_request);
            WinHttpCloseHandle(h_connect);
            WinHttpCloseHandle(h_session);
            return Err("Brak odpowiedzi z serwera GitHub (sprawdź połączenie internetowe)".into());
        }

        let mut status_code: u32 = 0;
        let mut status_len = std::mem::size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            h_request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            (&mut status_code as *mut u32) as *mut _,
            &mut status_len,
            ptr::null_mut(),
        );

        let mut content_length: u32 = 0;
        let mut cl_len = std::mem::size_of::<u32>() as u32;
        let has_cl = WinHttpQueryHeaders(
            h_request,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            (&mut content_length as *mut u32) as *mut _,
            &mut cl_len,
            ptr::null_mut(),
        );
        let total_bytes = if has_cl != 0 { content_length as u64 } else { 0 };

        let mut downloaded: u64 = 0;
        let mut buf = vec![0u8; 32 * 1024];

        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(h_request, &mut avail) == 0 {
                break;
            }
            if avail == 0 {
                break;
            }
            let to_read = (avail as usize).min(buf.len()) as u32;
            let mut read: u32 = 0;
            if WinHttpReadData(h_request, buf.as_mut_ptr() as *mut _, to_read, &mut read) == 0
                || read == 0
            {
                break;
            }
            writer
                .write_all(&buf[..read as usize])
                .map_err(|e| format!("Błąd zapisu pobieranego pliku: {e}"))?;
            downloaded += read as u64;
            on_progress(downloaded, total_bytes);
        }

        WinHttpCloseHandle(h_request);
        WinHttpCloseHandle(h_connect);
        WinHttpCloseHandle(h_session);

        Ok(status_code)
    }
}

pub fn check_latest_release() -> Result<UpdateInfo, String> {
    let url = format!(
        "https://api.github.com/repos/{GITHUB_OWNER}/{GITHUB_REPO}/releases/latest"
    );
    let mut body = Vec::new();
    let status = http_get_to_writer(&url, "application/vnd.github+json", &mut body, |_, _| {})?;

    if status == 404 {
        return Ok(UpdateInfo {
            current_version: CURRENT_VERSION.to_string(),
            latest_version: CURRENT_VERSION.to_string(),
            update_available: false,
            release_name: format!("v{CURRENT_VERSION}"),
            release_notes: String::new(),
            release_url: format!("https://github.com/{GITHUB_OWNER}/{GITHUB_REPO}/releases"),
            published_at: None,
            installer_url: None,
            installer_name: None,
            installer_size: None,
        });
    }

    if status != 200 {
        return Err(format!("GitHub API zwróciło kod HTTP {status}"));
    }

    let rel: GhRelease = serde_json::from_slice(&body)
        .map_err(|e| format!("Błąd parsowania odpowiedzi GitHub Releases: {e}"))?;

    let latest_clean = rel
        .tag_name
        .trim()
        .trim_start_matches('v')
        .trim_start_matches('V')
        .to_string();

    // Prefer Setup installer .exe, fallback to any .exe asset
    let installer = rel
        .assets
        .iter()
        .find(|a| {
            let lo = a.name.to_lowercase();
            lo.ends_with(".exe") && (lo.contains("setup") || lo.contains("installer"))
        })
        .or_else(|| rel.assets.iter().find(|a| a.name.to_lowercase().ends_with(".exe")));

    let update_available = is_newer_version(&latest_clean, CURRENT_VERSION);

    Ok(UpdateInfo {
        current_version: CURRENT_VERSION.to_string(),
        latest_version: latest_clean,
        update_available,
        release_name: rel.name.unwrap_or_else(|| rel.tag_name.clone()),
        release_notes: rel.body.unwrap_or_default(),
        release_url: rel.html_url,
        published_at: rel.published_at,
        installer_url: installer.map(|a| a.browser_download_url.clone()),
        installer_name: installer.map(|a| a.name.clone()),
        installer_size: installer.map(|a| a.size),
    })
}

pub fn download_and_launch_installer(
    app: &AppHandle,
    installer_url: &str,
    expected_size: Option<u64>,
    version: &str,
) -> Result<PathBuf, String> {
    let safe_ver: String = version
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' { c } else { '_' })
        .collect();
    let dest = std::env::temp_dir().join(format!("PulseDesk-Setup-v{safe_ver}.exe"));

    {
        let mut file = File::create(&dest)
            .map_err(|e| format!("Nie udało się utworzyć pliku instalatora: {e}"))?;
        let mut last_pct: u8 = 255;

        let status = http_get_to_writer(
            installer_url,
            "application/octet-stream",
            &mut file,
            |downloaded, header_total| {
                let total = if header_total > 0 {
                    header_total
                } else {
                    expected_size.unwrap_or(0)
                };
                let pct = if total > 0 {
                    ((downloaded * 100) / total).min(100) as u8
                } else {
                    0
                };
                if pct != last_pct {
                    last_pct = pct;
                    let _ = app.emit(
                        "updater:progress",
                        UpdateProgress {
                            downloaded_bytes: downloaded,
                            total_bytes: total,
                            percent: pct,
                            stage: "downloading".to_string(),
                        },
                    );
                }
            },
        )?;

        if status != 200 {
            let _ = std::fs::remove_file(&dest);
            return Err(format!("Nie udało się pobrać instalatora (HTTP {status})"));
        }
        file.flush().map_err(|e| e.to_string())?;
    }

    let _ = app.emit(
        "updater:progress",
        UpdateProgress {
            downloaded_bytes: expected_size.unwrap_or(0),
            total_bytes: expected_size.unwrap_or(0),
            percent: 100,
            stage: "launching".to_string(),
        },
    );

    Command::new(&dest)
        .spawn()
        .map_err(|e| format!("Nie udało się uruchomić pobranego instalatora: {e}"))?;

    // Give the installer a moment to start, then exit cleanly so it can replace pulsedesk.exe
    let app_clone = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(700));
        app_clone.exit(0);
    });

    Ok(dest)
}

pub fn open_external_url(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("Dozwolone są tylko adresy http/https".into());
    }
    Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn()
        .map_err(|e| format!("Nie udało się otworzyć przeglądarki: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_correctly() {
        assert!(is_newer_version("1.0.1", "1.0.0"));
        assert!(is_newer_version("v1.10.0", "1.2.9"));
        assert!(is_newer_version("v2.0.0", "1.9.9"));
        assert!(!is_newer_version("1.0.0", "1.0.0"));
        assert!(!is_newer_version("0.9.9", "1.0.0"));
    }
}
