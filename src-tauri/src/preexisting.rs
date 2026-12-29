use std::collections::HashMap;
use std::path::Path;

use chrono::{Duration, Local, TimeZone};
use serde::{Deserialize, Serialize};
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HWND, LPARAM, RECT};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
    IsWindowVisible,
};

use crate::classifier;
use crate::icons;
use crate::state::AppState;

/// Summary of apps discovered already running when PulseDesk started (or during manual scan).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreexistingScanResult {
    pub apps_found: usize,
    pub total_backfilled_seconds: i64,
    pub app_names: Vec<String>,
}

/// Tray-resident user apps we also want to detect even if their window is minimized to tray.
const BACKGROUND_TRAY_USER_EXES: &[&str] = &[
    "discord.exe",
    "spotify.exe",
    "telegram.exe",
    "obs64.exe",
    "robloxstudiobeta.exe",
    "robloxplayerbeta.exe",
    "blender.exe",
    "claude.exe",
    "antigravity.exe",
    "code.exe",
    "cursor.exe",
    "figma.exe",
    "chrome.exe",
    "msedge.exe",
    "brave.exe",
    "firefox.exe",
    "opera.exe",
    "opera_gx.exe",
    "zen.exe",
    "vivaldi.exe",
];

fn is_system_noise_exe(exe_lower: &str) -> bool {
    matches!(
        exe_lower,
        "" | "pulsedesk.exe"
            | "explorer.exe"
            | "applicationframehost.exe"
            | "textinputhost.exe"
            | "shellexperiencehost.exe"
            | "startmenuexperiencehost.exe"
            | "searchhost.exe"
            | "lockapp.exe"
            | "systemsettings.exe"
            | "widgetboard.exe"
            | "widgets.exe"
            | "taskmgr.exe"
            | "nvidia overlay.exe"
            | "nvcontainer.exe"
            | "rtss.exe"
            | "msiafterburner.exe"
            | "windhawk.exe"
            | "island-rgb-sync.exe"
            | "rainmeter.exe"
            | "wallpaper32.exe"
            | "wallpaper64.exe"
            | "ui32.exe"
            | "lively.exe"
            | "translucenttb.exe"
            | "svchost.exe"
            | "dwm.exe"
            | "conhost.exe"
            | "runtimebroker.exe"
            | "sihost.exe"
            | "ctfmon.exe"
            | "fontdrvhost.exe"
            | "securityhealthsystray.exe"
            | "phoneexperiencehost.exe"
            | "crossdeviceresume.exe"
    )
}

fn filetime_to_unix_sec(ft: FILETIME) -> Option<i64> {
    let ticks: u64 = ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64);
    const EPOCH_DIFF_SEC: u64 = 11_644_473_600;
    let secs = ticks / 10_000_000;
    if secs <= EPOCH_DIFF_SEC {
        return None;
    }
    Some((secs - EPOCH_DIFF_SEC) as i64)
}

fn inspect_pid(pid: u32) -> Option<(String, String, i64)> {
    unsafe {
        let hproc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if hproc.is_null() {
            return None;
        }

        let mut buf = vec![0u16; 1024];
        let mut size = buf.len() as u32;
        let ok_path = QueryFullProcessImageNameW(hproc, 0, buf.as_mut_ptr(), &mut size);

        let mut creation: FILETIME = std::mem::zeroed();
        let mut exit_t: FILETIME = std::mem::zeroed();
        let mut kernel_t: FILETIME = std::mem::zeroed();
        let mut user_t: FILETIME = std::mem::zeroed();
        let ok_time = GetProcessTimes(hproc, &mut creation, &mut exit_t, &mut kernel_t, &mut user_t);

        CloseHandle(hproc);

        if ok_path == 0 || size == 0 || ok_time == 0 {
            return None;
        }

        let exe_path = String::from_utf16_lossy(&buf[..size as usize]);
        let exe_name = Path::new(&exe_path)
            .file_name()
            .and_then(|n| n.to_str())?
            .to_string();
        let start_ts = filetime_to_unix_sec(creation)?;
        Some((exe_name, exe_path, start_ts))
    }
}

struct EnumCollector {
    windows: Vec<(u32, String)>,
}

unsafe extern "system" fn enum_windows_cb(hwnd: HWND, lparam: LPARAM) -> i32 {
    if IsWindowVisible(hwnd) == 0 {
        return 1;
    }
    let len = GetWindowTextLengthW(hwnd);
    if len <= 0 {
        return 1;
    }
    let mut rect: RECT = std::mem::zeroed();
    if GetWindowRect(hwnd, &mut rect) == 0
        || (rect.right - rect.left) < 40
        || (rect.bottom - rect.top) < 40
    {
        return 1;
    }
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == 0 {
        return 1;
    }
    let mut buf = vec![0u16; (len + 1) as usize];
    let read = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
    let title = String::from_utf16_lossy(&buf[..read.max(0) as usize]);
    if !title.trim().is_empty() {
        let collector = &mut *(lparam as *mut EnumCollector);
        collector.windows.push((pid, title));
    }
    1
}

fn collect_visible_window_pids() -> Vec<(u32, String)> {
    let mut collector = EnumCollector {
        windows: Vec::new(),
    };
    unsafe {
        EnumWindows(
            Some(enum_windows_cb),
            (&mut collector as *mut EnumCollector) as LPARAM,
        );
    }
    collector.windows
}

pub fn collect_running_exe_names() -> std::collections::HashSet<String> {
    collect_all_process_pids()
        .into_iter()
        .map(|(_, name)| name.to_lowercase())
        .collect()
}

fn collect_all_process_pids() -> Vec<(u32, String)> {
    let mut out = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap.is_null() || snap as isize == -1 {
            return out;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let end = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..end]);
                out.push((entry.th32ProcessID, name));
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    out
}

/// Scans all user apps and Steam/Epic/Riot games currently running on Windows,
/// calculates how long they've been running today using Win32 `GetProcessTimes`,
/// and records non-overlapping backfill sessions (never double-counting on restarts).
pub fn scan_and_record_preexisting(state: &AppState) -> PreexistingScanResult {
    let now_ts = chrono::Utc::now().timestamp();
    let today_start_naive = Local::now().date_naive().and_hms_opt(0, 0, 0).unwrap();
    let today_start_ts = Local
        .from_local_datetime(&today_start_naive)
        .earliest()
        .map(|d| d.timestamp())
        .unwrap_or(now_ts - 3600);
    // Cap backfill window to today (and at most 12h back) so sleep/hibernation doesn't inflate stats
    let min_allowed_start = today_start_ts.max(now_ts - Duration::hours(12).num_seconds());

    let rules = state.db.list_rules().unwrap_or_default();
    let catalog = state.catalog.read().clone();

    // Map app_key -> (display_name, exe_name, exe_path, source, external_id, cover_file, category_id, window_title, earliest_start_ts)
    struct Candidate {
        display_name: String,
        exe_name: String,
        exe_path: String,
        source: String,
        external_id: Option<String>,
        cover_file: Option<String>,
        category_id: i64,
        window_title: String,
        earliest_start_ts: i64,
    }

    let mut candidates: HashMap<String, Candidate> = HashMap::new();
    let mut seen_pids: std::collections::HashSet<u32> = std::collections::HashSet::new();

    // 1. Visible desktop windows (all user apps, browsers, games)
    for (pid, title) in collect_visible_window_pids() {
        seen_pids.insert(pid);
        let Some((exe_name, exe_path, proc_start)) = inspect_pid(pid) else {
            continue;
        };
        let exe_lo = exe_name.to_lowercase();
        if is_system_noise_exe(&exe_lo) {
            continue;
        }
        let classified = classifier::classify_window(
            &exe_name,
            Some(&exe_path),
            &title,
            None,
            &catalog,
            &rules,
            &state.db,
        );
        candidates
            .entry(classified.app_key)
            .and_modify(|c| {
                if proc_start < c.earliest_start_ts {
                    c.earliest_start_ts = proc_start;
                }
            })
            .or_insert(Candidate {
                display_name: classified.display_name,
                exe_name: classified.exe_name,
                exe_path,
                source: classified.source,
                external_id: classified.external_id,
                cover_file: classified.cover_file,
                category_id: classified.category_id,
                window_title: title,
                earliest_start_ts: proc_start,
            });
    }

    // 2. Running processes matching known games (Steam/Epic/Riot) or tray apps (Discord, Spotify, etc.)
    for (pid, proc_name) in collect_all_process_pids() {
        if seen_pids.contains(&pid) {
            continue;
        }
        let exe_lo = proc_name.to_lowercase();
        if is_system_noise_exe(&exe_lo) {
            continue;
        }
        let is_known_tray = BACKGROUND_TRAY_USER_EXES.contains(&exe_lo.as_str());
        let Some((exe_name, exe_path, proc_start)) = inspect_pid(pid) else {
            continue;
        };
        let is_known_game = catalog.match_process(&exe_lo, Some(&exe_path)).is_some();
        if !is_known_tray && !is_known_game {
            continue;
        }

        let classified = classifier::classify_window(
            &exe_name,
            Some(&exe_path),
            "",
            None,
            &catalog,
            &rules,
            &state.db,
        );
        candidates
            .entry(classified.app_key)
            .and_modify(|c| {
                if proc_start < c.earliest_start_ts {
                    c.earliest_start_ts = proc_start;
                }
            })
            .or_insert(Candidate {
                display_name: classified.display_name,
                exe_name: classified.exe_name,
                exe_path,
                source: classified.source,
                external_id: classified.external_id,
                cover_file: classified.cover_file,
                category_id: classified.category_id,
                window_title: String::new(),
                earliest_start_ts: proc_start,
            });
    }

    let mut apps_found = 0usize;
    let mut total_backfilled_seconds = 0i64;
    let mut app_names = Vec::new();

    for (app_key, cand) in candidates {
        if state.db.is_app_key_ignored(&app_key, &cand.exe_name) {
            continue;
        }
        let icon_file = icons::extract_exe_icon(
            &cand.exe_path,
            &cand.exe_name.to_lowercase(),
            &state.assets_dir,
        );
        let Ok((app_id, _cat_id, resolved_name, _meta)) = state.db.ensure_app(
            &app_key,
            &cand.display_name,
            &cand.exe_name,
            Some(&cand.exe_path),
            &cand.source,
            cand.external_id.as_deref(),
            icon_file.as_deref(),
            cand.cover_file.as_deref(),
            cand.category_id,
            now_ts,
        ) else {
            continue;
        };

        // Clamp against today's window AND the last already-recorded session end_ts (zero double-counting!)
        let last_end = state.db.get_last_session_end_for_app(app_id).unwrap_or(0);
        let effective_start = cand
            .earliest_start_ts
            .max(min_allowed_start)
            .max(last_end);

        let duration = now_ts - effective_start;
        if duration < 15 {
            continue;
        }

        let hide = !state.settings.read().store_window_titles || state.db.titles_hidden(app_id);
        let title = if hide || cand.window_title.is_empty() {
            format!("{} (uruchomione przed startem)", resolved_name)
        } else {
            cand.window_title
        };

        if state
            .db
            .insert_background_session(
                app_id,
                &title,
                Some("Przed startem"),
                effective_start,
                now_ts,
            )
            .is_ok()
        {
            apps_found += 1;
            total_backfilled_seconds += duration;
            app_names.push(resolved_name);
        }
    }

    app_names.sort();

    PreexistingScanResult {
        apps_found,
        total_backfilled_seconds,
        app_names,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enumerates_live_visible_windows_and_process_times() {
        let wins = collect_visible_window_pids();
        eprintln!("Visible desktop windows found: {}", wins.len());
        let mut inspected = 0;
        for (pid, title) in wins.iter().take(8) {
            if let Some((exe, _path, start_ts)) = inspect_pid(*pid) {
                eprintln!("  pid={pid} exe={exe} start_ts={start_ts} title={title}");
                inspected += 1;
            }
        }
        assert!(inspected > 0 || wins.is_empty());
    }
}
