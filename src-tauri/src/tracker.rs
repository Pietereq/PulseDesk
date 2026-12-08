use std::collections::HashMap;
use std::path::Path;
use std::ptr;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use tauri::{AppHandle, Emitter};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
};
use windows_sys::Win32::Foundation::{CloseHandle, HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows_sys::Win32::UI::Input::XboxController::{XInputGetState, XINPUT_STATE};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowRect, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, IsZoomed,
};

use crate::classifier;
use crate::games::GameCatalog;
use crate::icons;
use crate::state::AppState;
use crate::wellness;

#[derive(Debug, Clone)]
struct ForegroundWindowInfo {
    exe_name: String,
    exe_path: Option<String>,
    window_title: String,
    is_fullscreen: bool,
}

struct ActiveSession {
    session_id: i64,
    app_id: i64,
    app_key: String,
    display_name: String,
    category_name: String,
    category_color: String,
    source: String,
    window_title: String,
    start_ts: i64,
    last_flushed_ts: i64,
    is_fullscreen: bool,
}

struct ClosedSession {
    session_id: i64,
    app_id: i64,
    display_name: String,
    category_name: String,
    category_color: String,
    source: String,
    start_ts: i64,
    closed_ts: i64,
}

fn format_tray_dur(sec: i64) -> String {
    let s = sec.max(0);
    let h = s / 3600;
    let m = (s % 3600) / 60;
    if h > 0 {
        format!("{h}g {m}m")
    } else if m > 0 {
        format!("{m}m")
    } else {
        format!("{s}s")
    }
}

fn update_tray_tooltip(app: &AppHandle, text: &str) {
    if let Some(tray) = app.tray_by_id("main-tray") {
        let _ = tray.set_tooltip(Some(text));
    }
}

fn get_idle_seconds() -> u32 {
    unsafe {
        let mut lii = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        if GetLastInputInfo(&mut lii) == 0 {
            return 0;
        }
        let now_tick = GetTickCount();
        now_tick.wrapping_sub(lii.dwTime) / 1000
    }
}

fn is_gamepad_active(last_packets: &mut [u32; 4]) -> bool {
    let mut changed = false;
    for idx in 0..4u32 {
        let mut state: XINPUT_STATE = unsafe { std::mem::zeroed() };
        let res = unsafe { XInputGetState(idx, &mut state) };
        if res == 0 {
            if last_packets[idx as usize] != 0 && state.dwPacketNumber != last_packets[idx as usize]
            {
                changed = true;
            }
            last_packets[idx as usize] = state.dwPacketNumber;
        }
    }
    changed
}

fn is_system_audio_playing() -> bool {
    unsafe {
        let enumerator: Result<IMMDeviceEnumerator, _> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL);
        let Ok(enumerator) = enumerator else {
            return false;
        };
        let Ok(device) = enumerator.GetDefaultAudioEndpoint(eRender, eConsole) else {
            return false;
        };
        let Ok(meter) = device.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None) else {
            return false;
        };
        meter.GetPeakValue().map(|v| v > 0.004).unwrap_or(false)
    }
}

fn read_foreground_window() -> Option<ForegroundWindowInfo> {
    unsafe {
        let hwnd: HWND = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }

        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return None;
        }

        // Window title
        let title_len = GetWindowTextLengthW(hwnd);
        let window_title = if title_len > 0 {
            let mut buf = vec![0u16; (title_len + 1) as usize];
            let read = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            String::from_utf16_lossy(&buf[..read.max(0) as usize])
        } else {
            String::new()
        };

        // Process executable path
        let hproc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        let exe_path = if !hproc.is_null() {
            let mut buf = vec![0u16; 1024];
            let mut size = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(hproc, 0, buf.as_mut_ptr(), &mut size);
            CloseHandle(hproc);
            if ok != 0 && size > 0 {
                Some(String::from_utf16_lossy(&buf[..size as usize]))
            } else {
                None
            }
        } else {
            None
        };

        let exe_name = exe_path
            .as_deref()
            .and_then(|p| Path::new(p).file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();

        if exe_name.is_empty() {
            return None;
        }

        // Fullscreen check (ignore normal maximized desktop windows via IsZoomed == 0,
        // so auto-hide / Windhawk taskbars don't falsely mark Chrome/VS Code as fullscreen)
        let mut is_fullscreen = false;
        let is_maximized = IsZoomed(hwnd) != 0;
        let mut wrect: RECT = std::mem::zeroed();
        if !is_maximized && GetWindowRect(hwnd, &mut wrect) != 0 {
            let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if !hmon.is_null() {
                let mut mi: MONITORINFO = std::mem::zeroed();
                mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                if GetMonitorInfoW(hmon, &mut mi) != 0 {
                    let mw = mi.rcMonitor.right - mi.rcMonitor.left;
                    let mh = mi.rcMonitor.bottom - mi.rcMonitor.top;
                    let ww = wrect.right - wrect.left;
                    let wh = wrect.bottom - wrect.top;
                    if ww >= mw - 2 && wh >= mh - 2 && mw > 0 && mh > 0 {
                        is_fullscreen = true;
                    }
                }
            }
        }

        Some(ForegroundWindowInfo {
            exe_name,
            exe_path,
            window_title,
            is_fullscreen,
        })
    }
}

fn should_skip_system_shell(exe_lower: &str, title: &str) -> bool {
    matches!(
        exe_lower,
        "lockapp.exe" | "shellexperiencehost.exe" | "searchhost.exe" | "startmenuexperiencehost.exe"
    ) || (exe_lower == "explorer.exe" && title.trim().is_empty())
}

pub fn start_tracker_thread(app: AppHandle, state: Arc<AppState>) {
    std::thread::Builder::new()
        .name("pulsedesk-tracker".into())
        .spawn(move || {
            unsafe {
                let _ = CoInitializeEx(Some(ptr::null()), COINIT_MULTITHREADED);
            }

            let mut rules = state.db.list_rules().unwrap_or_default();
            let mut active: Option<ActiveSession> = None;
            let mut recent_closed: HashMap<String, ClosedSession> = HashMap::new();
            let mut gamepad_packets = [0u32; 4];
            let mut last_gamepad_ts: i64 = 0;
            let mut tick_count: u64 = 0;
            let mut cached_today_base: i64 = state.db.get_today_total_seconds();
            let mut last_tray_text = String::new();

            // Helper closure to close/finalize an active session with <2s flicker drop & merge cache
            let finalize_session = |sess: ActiveSession,
                                    now_ts: i64,
                                    keep_for_merge: bool,
                                    recent_closed: &mut HashMap<String, ClosedSession>,
                                    db: &crate::db::Database| {
                let dur = now_ts - sess.start_ts;
                if dur < 2 {
                    // Drop accidental <2s Alt+Tab flicker
                    let _ = db.delete_session(sess.session_id);
                } else {
                    let _ = db.update_session_end(
                        sess.session_id,
                        sess.app_id,
                        now_ts,
                        &sess.window_title,
                        sess.is_fullscreen,
                    );
                    if keep_for_merge {
                        recent_closed.insert(
                            sess.app_key,
                            ClosedSession {
                                session_id: sess.session_id,
                                app_id: sess.app_id,
                                display_name: sess.display_name,
                                category_name: sess.category_name,
                                category_color: sess.category_color,
                                source: sess.source,
                                start_ts: sess.start_ts,
                                closed_ts: now_ts,
                            },
                        );
                    }
                }
            };

            loop {
                std::thread::sleep(Duration::from_secs(1));
                tick_count += 1;

                // Refresh rules if edited in UI
                if state.rules_version.swap(false, Ordering::Relaxed) {
                    rules = state.db.list_rules().unwrap_or_default();
                }

                // Re-scan installed games every 15 minutes
                if tick_count % 900 == 0 {
                    let fresh = GameCatalog::scan(&state.assets_dir);
                    *state.catalog.write() = fresh;
                }

                let now_ts = chrono::Utc::now().timestamp();
                let settings = state.settings.read().clone();
                let merge_gap = settings.merge_gap_sec.clamp(0, 300);

                // Evict stale closed sessions beyond merge_gap
                recent_closed.retain(|_, c| now_ts - c.closed_ts <= merge_gap.max(1));

                // Periodic baseline refresh for accurate midnight rollover
                if tick_count % 30 == 0 {
                    cached_today_base = state.db.get_today_total_seconds();
                }

                // Handle manual pause
                if state.is_paused() {
                    if let Some(sess) = active.take() {
                        finalize_session(sess, now_ts, false, &mut recent_closed, &state.db);
                        cached_today_base = state.db.get_today_total_seconds();
                    }
                    recent_closed.clear();
                    {
                        let mut ls = state.live_status.write();
                        ls.tracking_paused = true;
                        ls.is_afk = false;
                        ls.current_session_seconds = 0;
                        ls.today_total_seconds = cached_today_base;
                    }
                    let tip = format!(
                        "PulseDesk • Wstrzymane • Dzisiaj: {}",
                        format_tray_dur(cached_today_base)
                    );
                    if tip != last_tray_text {
                        update_tray_tooltip(&app, &tip);
                        last_tray_text = tip;
                    }
                    continue;
                }

                let fg_opt = read_foreground_window();
                let is_fullscreen = fg_opt.as_ref().map(|f| f.is_fullscreen).unwrap_or(false);

                // Gamepad activity resets idle
                if is_gamepad_active(&mut gamepad_packets) {
                    last_gamepad_ts = now_ts;
                }

                // Smart AFK detection
                let raw_idle_sec = get_idle_seconds();
                let gamepad_recent = (now_ts - last_gamepad_ts) < settings.afk_threshold_sec as i64;
                let mut is_afk = raw_idle_sec >= settings.afk_threshold_sec && !gamepad_recent;

                if is_afk && settings.ignore_afk_on_fullscreen && is_fullscreen {
                    is_afk = false;
                }
                if is_afk && settings.ignore_afk_on_audio && is_system_audio_playing() {
                    is_afk = false;
                }

                // Check if screen is locked or empty shell
                let locked_or_shell = match &fg_opt {
                    None => true,
                    Some(fg) => should_skip_system_shell(&fg.exe_name.to_lowercase(), &fg.window_title),
                };

                if is_afk || locked_or_shell {
                    if let Some(sess) = active.take() {
                        finalize_session(sess, now_ts, false, &mut recent_closed, &state.db);
                        cached_today_base = state.db.get_today_total_seconds();
                    }
                    recent_closed.clear();
                    {
                        let mut ls = state.live_status.write();
                        ls.tracking_paused = false;
                        ls.is_afk = true;
                        ls.is_fullscreen = is_fullscreen;
                        ls.current_session_seconds = 0;
                        ls.today_total_seconds = cached_today_base;
                    }
                    let tip = format!(
                        "PulseDesk • AFK • Dzisiaj: {}",
                        format_tray_dur(cached_today_base)
                    );
                    if tip != last_tray_text {
                        update_tray_tooltip(&app, &tip);
                        last_tray_text = tip;
                    }
                    continue;
                }

                let fg = fg_opt.unwrap();
                let catalog_guard = state.catalog.read();
                let classified = classifier::classify_window(
                    &fg.exe_name,
                    fg.exe_path.as_deref(),
                    &fg.window_title,
                    &catalog_guard,
                    &rules,
                    &state.db,
                );
                drop(catalog_guard);

                // Respect user-excluded/ignored apps (e.g. Rainmeter, Wallpaper Engine)
                if state
                    .db
                    .is_app_key_ignored(&classified.app_key, &classified.exe_name)
                {
                    if let Some(prev) = active.take() {
                        finalize_session(prev, now_ts, true, &mut recent_closed, &state.db);
                        cached_today_base = state.db.get_today_total_seconds();
                    }
                    let mut ls = state.live_status.write();
                    ls.current_app_name = None;
                    ls.current_category_name = Some("Wykluczona z liczenia".into());
                    ls.current_session_seconds = 0;
                    ls.today_total_seconds = cached_today_base;
                    continue;
                }

                let same_app = active
                    .as_ref()
                    .map(|s| s.app_key == classified.app_key)
                    .unwrap_or(false);

                let mut app_switched = false;

                if same_app {
                    if let Some(ref mut sess) = active {
                        sess.window_title = fg.window_title.clone();
                        sess.is_fullscreen = fg.is_fullscreen;
                        if now_ts - sess.last_flushed_ts >= 15 {
                            let _ = state.db.update_session_end(
                                sess.session_id,
                                sess.app_id,
                                now_ts,
                                &sess.window_title,
                                sess.is_fullscreen,
                            );
                            sess.last_flushed_ts = now_ts;
                        }
                    }
                } else {
                    app_switched = true;
                    // Close previous session (keeping in recent_closed for Alt+Tab merge smoothing)
                    if let Some(prev) = active.take() {
                        finalize_session(prev, now_ts, merge_gap > 0, &mut recent_closed, &state.db);
                        cached_today_base = state.db.get_today_total_seconds();
                    }

                    // Check if we can smoothly resume a recently-closed session for this app_key
                    let resumed = if merge_gap > 0 {
                        recent_closed.remove(&classified.app_key).filter(|c| now_ts - c.closed_ts <= merge_gap)
                    } else {
                        None
                    };

                    if let Some(prev_closed) = resumed {
                        let _ = state.db.update_session_end(
                            prev_closed.session_id,
                            prev_closed.app_id,
                            now_ts,
                            &fg.window_title,
                            fg.is_fullscreen,
                        );
                        active = Some(ActiveSession {
                            session_id: prev_closed.session_id,
                            app_id: prev_closed.app_id,
                            app_key: classified.app_key,
                            display_name: prev_closed.display_name,
                            category_name: prev_closed.category_name,
                            category_color: prev_closed.category_color,
                            source: prev_closed.source,
                            window_title: fg.window_title,
                            start_ts: prev_closed.start_ts,
                            last_flushed_ts: now_ts,
                            is_fullscreen: fg.is_fullscreen,
                        });
                    } else {
                        // Extract exe icon if not cached
                        let icon_file = fg.exe_path.as_deref().and_then(|p| {
                            icons::extract_exe_icon(p, &fg.exe_name.to_lowercase(), &state.assets_dir)
                        });

                        if let Ok((app_id, _cat_id, resolved_name, cat_meta)) = state.db.ensure_app(
                            &classified.app_key,
                            &classified.display_name,
                            &classified.exe_name,
                            fg.exe_path.as_deref(),
                            &classified.source,
                            classified.external_id.as_deref(),
                            icon_file.as_deref(),
                            classified.cover_file.as_deref(),
                            classified.category_id,
                            now_ts,
                        ) {
                            let (cat_name, cat_color) = cat_meta
                                .split_once('|')
                                .map(|(a, b)| (a.to_string(), b.to_string()))
                                .unwrap_or_else(|| ("Inne".into(), "#64748b".into()));

                            if let Ok(session_id) = state.db.insert_session(
                                app_id,
                                &fg.window_title,
                                classified.sub_context.as_deref(),
                                now_ts,
                                now_ts + 1,
                                false,
                                fg.is_fullscreen,
                            ) {
                                active = Some(ActiveSession {
                                    session_id,
                                    app_id,
                                    app_key: classified.app_key,
                                    display_name: resolved_name,
                                    category_name: cat_name,
                                    category_color: cat_color,
                                    source: classified.source,
                                    window_title: fg.window_title,
                                    start_ts: now_ts,
                                    last_flushed_ts: now_ts,
                                    is_fullscreen: fg.is_fullscreen,
                                });
                            }
                        }
                    }
                }

                // Update live status snapshot & System Tray tooltip
                if let Some(ref sess) = active {
                    let unsaved_delta = (now_ts - sess.last_flushed_ts).max(0);
                    let sess_sec = (now_ts - sess.start_ts).max(1);
                    let today_sec = cached_today_base + unsaved_delta;

                    let mut ls = state.live_status.write();
                    ls.tracking_paused = false;
                    ls.is_afk = false;
                    ls.is_fullscreen = sess.is_fullscreen;
                    ls.current_app_name = Some(sess.display_name.clone());
                    ls.current_category_name = Some(sess.category_name.clone());
                    ls.current_category_color = Some(sess.category_color.clone());
                    ls.current_source = Some(sess.source.clone());
                    ls.current_window_title = Some(sess.window_title.clone());
                    ls.current_session_seconds = sess_sec;
                    ls.today_total_seconds = today_sec;

                    if tick_count % 2 == 0 && crate::is_window_active(&app, "main") {
                        let _ = app.emit_to("main", "tracker:live-status", ls.clone());
                    }

                    if app_switched || tick_count % 10 == 0 {
                        let tip = format!(
                            "PulseDesk • Dzisiaj: {} • Aktywne: {} ({})",
                            format_tray_dur(today_sec),
                            sess.display_name,
                            format_tray_dur(sess_sec)
                        );
                        if tip != last_tray_text {
                            update_tray_tooltip(&app, &tip);
                            last_tray_text = tip;
                        }
                    }
                }

                // Tick Wellness Reminder scheduler (only counts active non-AFK time)
                wellness::tick_wellness(&app, &state, is_fullscreen);
            }
        })
        .expect("Failed to spawn tracker thread");
}
