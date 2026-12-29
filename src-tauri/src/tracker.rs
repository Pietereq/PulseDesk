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
use crate::session_engine::{Activity, Observed, Presence, SessionEngine, Tick};
use crate::state::AppState;
use crate::{focus, wellness};

/// Dźwięk sprawdzamy dopiero po chwili bezczynności, bo pytanie WASAPI co sekundę jest zbędne.
const AUDIO_CHECK_IDLE_SEC: i64 = 5;

#[derive(Debug, Clone)]
struct ForegroundWindowInfo {
    exe_name: String,
    exe_path: Option<String>,
    window_title: String,
    is_fullscreen: bool,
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

        let mut wrect: RECT = std::mem::zeroed();
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let is_fullscreen = GetWindowRect(hwnd, &mut wrect) != 0
            && !hmon.is_null()
            && GetMonitorInfoW(hmon, &mut mi) != 0
            && covers_monitor(&exe_name, IsZoomed(hwnd) != 0, &wrect, &mi.rcMonitor);

        Some(ForegroundWindowInfo {
            exe_name,
            exe_path,
            window_title,
            is_fullscreen,
        })
    }
}

/// Pełny ekran gry lub filmu. Zmaksymalizowane okno i pulpit (też okno Eksploratora
/// na cały monitor) się nie liczą, bo wyłączałyby wykrywanie AFK.
fn covers_monitor(exe: &str, maximized: bool, win: &RECT, mon: &RECT) -> bool {
    let (mw, mh) = (mon.right - mon.left, mon.bottom - mon.top);
    !maximized
        && !exe.eq_ignore_ascii_case("explorer.exe")
        && mw > 0
        && mh > 0
        && win.right - win.left >= mw - 2
        && win.bottom - win.top >= mh - 2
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
            let mut engine = SessionEngine::default();
            let mut presence = Presence::default();
            let mut gamepad_packets = [0u32; 4];
            let mut tick_count: u64 = 0;
            let mut saved_today: i64 = state.db.get_today_total_seconds();
            let mut last_tray_text = String::new();

            loop {
                std::thread::sleep(Duration::from_secs(1));
                tick_count += 1;

                // Refresh rules if edited in UI
                if state.rules_version.swap(false, Ordering::Relaxed) {
                    rules = state.db.list_rules().unwrap_or_default();
                }

                // Skan gier czyta dużo plików, więc nie może wstrzymywać odczytów co sekundę
                if tick_count % 900 == 0 {
                    let st = state.clone();
                    std::thread::spawn(move || {
                        let fresh = GameCatalog::scan(&st.assets_dir);
                        *st.catalog.write() = fresh;
                    });
                }

                let now = chrono::Utc::now().timestamp();
                let settings = state.settings.read().clone();
                let fg = read_foreground_window();
                let fullscreen = fg.as_ref().is_some_and(|f| f.is_fullscreen);

                let threshold = settings.afk_threshold_sec.max(1) as i64;
                let idle = get_idle_seconds() as i64;
                let present = is_gamepad_active(&mut gamepad_packets)
                    || (settings.ignore_afk_on_fullscreen && fullscreen)
                    || (settings.ignore_afk_on_audio && idle >= AUDIO_CHECK_IDLE_SEC && is_system_audio_playing());
                presence.update(now, idle, present);

                let observed = if state.is_paused() {
                    Observed::Paused
                } else {
                    match fg {
                        Some(f)
                            if !presence.is_away(now, threshold)
                                && !should_skip_system_shell(&f.exe_name.to_lowercase(), &f.window_title) =>
                        {
                            observe(&state, &rules, f, settings.store_window_titles)
                        }
                        _ => Observed::Away,
                    }
                };
                let paused = matches!(observed, Observed::Paused);
                let away = matches!(observed, Observed::Away);
                let ignored = matches!(observed, Observed::Ignored);

                let out = engine.tick(
                    &state.db,
                    Tick {
                        now,
                        last_active: presence.last_active(),
                        merge_gap: settings.merge_gap_sec.clamp(0, 300),
                        observed,
                    },
                    &|a| {
                        a.exe_path
                            .as_deref()
                            .and_then(|p| icons::extract_exe_icon(p, &a.exe_name.to_lowercase(), &state.assets_dir))
                    },
                );
                // Odświeżanie co 30 s pilnuje też przejścia przez północ
                if out.saved || tick_count % 30 == 0 {
                    saved_today = state.db.get_today_total_seconds();
                }

                let tip = {
                    let mut ls = state.live_status.write();
                    ls.tracking_paused = paused;
                    ls.is_afk = away;
                    ls.is_fullscreen = fullscreen;
                    if let Some(s) = engine.active() {
                        ls.current_app_name = Some(s.display_name.clone());
                        ls.current_category_name = Some(s.category_name.clone());
                        ls.current_category_color = Some(s.category_color.clone());
                        ls.current_source = Some(s.source.clone());
                        ls.current_window_title = Some(s.title.clone());
                        ls.current_session_seconds = (now - s.start_ts).max(1);
                        ls.today_total_seconds = saved_today + (now - s.last_flushed).max(0);
                        format!(
                            "PulseDesk • Dzisiaj: {} • Aktywne: {} ({})",
                            format_tray_dur(ls.today_total_seconds),
                            s.display_name,
                            format_tray_dur(ls.current_session_seconds)
                        )
                    } else {
                        ls.current_session_seconds = 0;
                        ls.today_total_seconds = saved_today;
                        if ignored {
                            ls.current_app_name = None;
                            ls.current_category_name = Some("Wykluczona z liczenia".into());
                        }
                        format!(
                            "PulseDesk • {} • Dzisiaj: {}",
                            if paused { "Wstrzymane" } else if away { "AFK" } else { "Wykluczona" },
                            format_tray_dur(saved_today)
                        )
                    }
                };
                if tick_count % 2 == 0 && crate::is_window_active(&app, "main") {
                    let _ = app.emit_to("main", "tracker:live-status", state.live_status.read().clone());
                }
                if (out.switched || tick_count % 10 == 0 || engine.active().is_none()) && tip != last_tray_text {
                    update_tray_tooltip(&app, &tip);
                    last_tray_text = tip;
                }

                // Czas uśpienia nie może wliczać się do sesji skupienia
                focus::tick(&app, &state, now, out.skipped);
                if let Some((from, to)) = out.away_ended {
                    wellness::on_return_from_away(&app, &state, from, to, fullscreen);
                }
                wellness::expire_pill(&app, &state, now);
                if engine.active().is_some() {
                    wellness::tick_wellness(&app, &state, fullscreen);
                }
            }
        })
        .expect("Failed to spawn tracker thread");
}

fn observe(
    state: &AppState,
    rules: &[crate::models::CategoryRule],
    fg: ForegroundWindowInfo,
    store_titles: bool,
) -> Observed {
    let host = state.browser_tab.host_for(&fg.exe_name, &fg.window_title);
    let c = {
        let catalog = state.catalog.read();
        classifier::classify_window(
            &fg.exe_name,
            fg.exe_path.as_deref(),
            &fg.window_title,
            host.as_deref(),
            &catalog,
            rules,
            &state.db,
        )
    };
    // Respect user-excluded/ignored apps (e.g. Rainmeter, Wallpaper Engine)
    if state.db.is_app_key_ignored(&c.app_key, &c.exe_name) {
        return Observed::Ignored;
    }
    Observed::Active(Activity {
        app_key: c.app_key,
        display_name: c.display_name,
        exe_name: c.exe_name,
        exe_path: fg.exe_path,
        source: c.source,
        external_id: c.external_id,
        sub_context: c.sub_context,
        cover_file: c.cover_file,
        category_id: c.category_id,
        title: if store_titles { fg.window_title } else { String::new() },
        fullscreen: fg.is_fullscreen,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MON: RECT = RECT { left: 0, top: 0, right: 2560, bottom: 1440 };

    #[test]
    fn game_covering_monitor_is_fullscreen() {
        assert!(covers_monitor("game.exe", false, &MON, &MON));
    }

    #[test]
    fn desktop_and_maximized_windows_are_not_fullscreen() {
        assert!(!covers_monitor("Explorer.EXE", false, &MON, &MON));
        assert!(!covers_monitor("code.exe", true, &MON, &MON));
        let half = RECT { right: 1280, ..MON };
        assert!(!covers_monitor("code.exe", false, &half, &MON));
    }
}
