mod autostart;
mod browser;
mod browser_bridge;
mod classifier;
mod commands;
mod db;
mod focus;
mod games;
mod icons;
mod models;
mod preexisting;
mod session_engine;
mod state;
mod tracker;
mod updater;
mod wellness;
mod windhawk;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::db::Database;
use crate::models::AccentThemeEvent;
use crate::state::AppState;
use crate::windhawk::Rgb;

const LIGHTWEIGHT_BROWSER_ARGS: &str =
    "--disable-features=msSmartScreenProtection,msEdgeOnRamp,Translate --disable-background-networking --disable-sync";

pub fn is_window_active(app: &AppHandle, label: &str) -> bool {
    app.get_webview_window(label)
        .map(|w| w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false))
        .unwrap_or(false)
}

pub fn hide_main_window(app: &AppHandle) {
    // Destroy the WebView2 completely when closing to tray -> 0 MB WebView2 RAM!
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.destroy();
    }
}

pub fn toggle_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let visible = win.is_visible().unwrap_or(false) && !win.is_minimized().unwrap_or(false);
        if visible {
            hide_main_window(app);
        } else {
            show_main_window(app);
        }
    } else {
        show_main_window(app);
    }
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        let _ = app.emit_to("main", "window:visibility", true);
        if let Some(st) = app.try_state::<Arc<AppState>>() {
            let ls = st.live_status.read().clone();
            let _ = app.emit_to("main", "tracker:live-status", ls.clone());
            let _ = app.emit_to(
                "main",
                "theme:accent-updated",
                AccentThemeEvent {
                    c1: ls.accent_c1,
                    c2: ls.accent_c2,
                    windhawk_connected: ls.windhawk_connected,
                    mod_key: ls.windhawk_mod_key,
                    from_album_art: ls.windhawk_from_art,
                },
            );
        }
        return;
    }

    // Create the main dashboard window lazily on demand
    let mut builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("PulseDesk — Czas, Gry i Zadania")
        .inner_size(1320.0, 840.0)
        .min_inner_size(980.0, 660.0)
        .center()
        .visible(true)
        .focused(true)
        .background_color(tauri::window::Color(9, 11, 16, 255))
        .additional_browser_args(LIGHTWEIGHT_BROWSER_ARGS);

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone()).unwrap_or_else(|_| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("PulseDesk — Czas, Gry i Zadania")
                .inner_size(1320.0, 840.0)
                .min_inner_size(980.0, 660.0)
                .center()
                .visible(true)
                .focused(true)
                .background_color(tauri::window::Color(9, 11, 16, 255))
                .additional_browser_args(LIGHTWEIGHT_BROWSER_ARGS)
        });
    }

    if let Ok(win) = builder.build() {
        let _ = win.set_focus();
    }
}

pub fn register_toggle_shortcut(app: &AppHandle, shortcut_str: &str) -> Result<(), String> {
    let app_handle = app.clone();
    app.global_shortcut()
        .on_shortcut(shortcut_str, move |_app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                toggle_main_window(&app_handle);
            }
        })
        .map_err(|e| format!("Nie udało się zarejestrować skrótu '{shortcut_str}': {e}"))
}

/// Zapamiętuje wynik, bo okno może się otworzyć długo po sprawdzeniu.
fn remember_update(app: &AppHandle, info: &updater::UpdateInfo) {
    if let Some(st) = app.try_state::<Arc<AppState>>() {
        *st.update.lock() = info.update_available.then(|| info.clone());
    }
}

fn start_windhawk_watcher(app: AppHandle, state: Arc<AppState>) {
    std::thread::Builder::new()
        .name("pulsedesk-windhawk".into())
        .spawn(move || {
            let mut last_c1 = String::new();
            let mut last_c2 = String::new();
            let mut last_connected = false;
            let mut last_from_art = false;

            loop {
                let settings = state.settings.read().clone();
                let fb1 =
                    Rgb::from_hex(&settings.manual_accent_c1).unwrap_or(Rgb::new(0x4C, 0x8B, 0xF5));
                let fb2 =
                    Rgb::from_hex(&settings.manual_accent_c2).unwrap_or(Rgb::new(0x7E, 0x57, 0xFF));
                let wh = windhawk::poll(fb1, fb2);

                let (c1, c2) = if settings.sync_windhawk_color && wh.connected {
                    (wh.primary.to_hex(), wh.secondary.to_hex())
                } else {
                    (
                        settings.manual_accent_c1.clone(),
                        settings.manual_accent_c2.clone(),
                    )
                };

                if c1 != last_c1
                    || c2 != last_c2
                    || wh.connected != last_connected
                    || wh.from_album_art != last_from_art
                {
                    last_c1 = c1.clone();
                    last_c2 = c2.clone();
                    last_connected = wh.connected;
                    last_from_art = wh.from_album_art;

                    {
                        let mut ls = state.live_status.write();
                        ls.accent_c1 = c1.clone();
                        ls.accent_c2 = c2.clone();
                        ls.windhawk_connected = wh.connected;
                        ls.windhawk_mod_key = wh.mod_key.clone();
                        ls.windhawk_from_art = wh.from_album_art;
                    }

                    let ev = AccentThemeEvent {
                        c1,
                        c2,
                        windhawk_connected: wh.connected,
                        mod_key: wh.mod_key,
                        from_album_art: wh.from_album_art,
                    };
                    if is_window_active(&app, "main") {
                        let _ = app.emit_to("main", "theme:accent-updated", ev.clone());
                    }
                    if is_window_active(&app, "wellness-pill") {
                        let _ = app.emit_to("wellness-pill", "theme:accent-updated", ev);
                    }
                }

                let any_visible =
                    is_window_active(&app, "main") || is_window_active(&app, "wellness-pill");
                std::thread::sleep(Duration::from_millis(if any_visible { 300 } else { 1500 }));
            }
        })
        .expect("Failed to spawn windhawk watcher");
}

/// `PULSEDESK_DATA_DIR` pozwala uruchomić program na osobnych danych, np. testowych.
fn resolve_data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("PULSEDESK_DATA_DIR").filter(|d| !d.is_empty()) {
        return dir.into();
    }
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("TimeHabitsDashboard")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let data_dir = resolve_data_dir();
    let db_path = data_dir.join("data.db");
    let assets_dir = data_dir.join("assets");
    let _ = std::fs::create_dir_all(&assets_dir);

    let db = Arc::new(Database::open(db_path).expect("Nie udało się zainicjalizować SQLite"));
    let app_state = Arc::new(AppState::new(db, assets_dir.clone()));

    let start_minimized_arg = std::env::args().any(|a| a == "--minimized");
    let assets_dir_for_proto = assets_dir.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .register_uri_scheme_protocol("media", move |_ctx, request| {
            let raw_path = request.uri().path().trim_start_matches('/');
            // Prevent path traversal
            let safe_name = raw_path
                .rsplit('/')
                .next()
                .unwrap_or("")
                .replace("..", "");
            let full = assets_dir_for_proto.join(&safe_name);
            if !safe_name.is_empty() && full.exists() {
                if let Ok(bytes) = std::fs::read(&full) {
                    let mime = if safe_name.ends_with(".jpg") || safe_name.ends_with(".jpeg") {
                        "image/jpeg"
                    } else {
                        "image/png"
                    };
                    return tauri::http::Response::builder()
                        .status(200)
                        .header("Content-Type", mime)
                        .header("Access-Control-Allow-Origin", "*")
                        .header("Cache-Control", "public, max-age=86400")
                        .body(bytes)
                        .unwrap();
                }
            }
            tauri::http::Response::builder()
                .status(404)
                .body(Vec::new())
                .unwrap()
        })
        .manage(app_state.clone())
        .setup(move |app| {
            let handle = app.handle().clone();

            // System Tray setup
            let open_item = MenuItem::with_id(app, "open", "Otwórz PulseDesk", true, None::<&str>)?;
            let pause_item = MenuItem::with_id(app, "pause", "Pauza / Wznów śledzenie", true, None::<&str>)?;
            let pill_item = MenuItem::with_id(app, "toggle_wellness", "Włącz/Wyłącz przypomnienia", true, None::<&str>)?;
            let update_item = MenuItem::with_id(app, "check_updates", "Sprawdź aktualizacje (GitHub)", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Zamknij całkowicie", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_item, &pause_item, &pill_item, &update_item, &quit_item])?;

            let state_for_menu = app_state.clone();
            let mut tray_builder = TrayIconBuilder::with_id("main-tray")
                .tooltip("PulseDesk — Tracker czasu, gier i zadań")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(move |app_h, event| match event.id.as_ref() {
                    "open" => show_main_window(app_h),
                    "pause" => {
                        let _ = state_for_menu.toggle_pause();
                        let _ = app_h.emit("tracker:live-status", state_for_menu.live_status.read().clone());
                    }
                    "toggle_wellness" => {
                        let mut s = state_for_menu.settings.read().clone();
                        s.wellness_enabled = !s.wellness_enabled;
                        if s.wellness_enabled {
                            wellness::unmute_wellness_today(&state_for_menu);
                        }
                        let _ = state_for_menu.db.save_settings(&s);
                        *state_for_menu.settings.write() = s.clone();
                        let _ = app_h.emit("settings:updated", s);
                    }
                    "check_updates" => {
                        show_main_window(app_h);
                        let h = app_h.clone();
                        std::thread::spawn(move || {
                            if let Ok(info) = updater::check_latest_release() {
                                remember_update(&h, &info);
                                let _ = h.emit("updater:checked", info);
                            }
                        });
                    }
                    "quit" => {
                        app_h.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        toggle_main_window(tray.app_handle());
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let _ = tray_builder.build(app)?;

            // Global shortcut
            let shortcut = app_state.settings.read().global_shortcut.clone();
            if !shortcut.trim().is_empty() {
                let _ = register_toggle_shortcut(&handle, &shortcut);
            }

            // Show main window unless launched with --minimized
            if !start_minimized_arg {
                show_main_window(&handle);
            }

            // Scan already-running apps/games at startup (backfills today's pre-startup uptime without double-counting)
            if app_state.settings.read().track_preexisting_on_startup {
                let st_pre = app_state.clone();
                let h_pre = handle.clone();
                std::thread::Builder::new()
                    .name("pulsedesk-preexisting".into())
                    .spawn(move || {
                        let res = preexisting::scan_and_record_preexisting(&st_pre);
                        let today = st_pre.db.get_today_total_seconds();
                        st_pre.live_status.write().today_total_seconds = today;
                        let _ = h_pre.emit("tracker:preexisting-scanned", res);
                    })
                    .ok();
            }

            // Kopia zapasowa i porządki: co godzinę, bo program potrafi działać wiele dni
            {
                let st = app_state.clone();
                std::thread::Builder::new()
                    .name("pulsedesk-maintenance".into())
                    .spawn(move || loop {
                        let settings = st.settings.read().clone();
                        let _ = st.db.run_auto_backup_if_due(&settings);
                        let _ = st.db.delete_older_than(settings.retention_days, chrono::Utc::now().timestamp());
                        std::thread::sleep(Duration::from_secs(3600));
                    })
                    .ok();
            }

            // Start background daemons
            start_windhawk_watcher(handle.clone(), app_state.clone());
            tracker::start_tracker_thread(handle.clone(), app_state.clone());
            browser_bridge::start(app_state.clone());

            {
                let h_upd = handle.clone();
                let st_upd = app_state.clone();
                std::thread::Builder::new()
                    .name("pulsedesk-updater".into())
                    .spawn(move || {
                        std::thread::sleep(Duration::from_secs(5));
                        loop {
                            if st_upd.settings.read().auto_check_updates {
                                if let Ok(info) = updater::check_latest_release() {
                                    remember_update(&h_upd, &info);
                                    if info.update_available {
                                        let _ = h_upd.emit("updater:available", info);
                                    }
                                }
                            }
                            std::thread::sleep(Duration::from_secs(12 * 3600));
                        }
                    })
                    .ok();
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { .. } = event {
                if window.label() == "wellness-pill" {
                    if let Some(st) = window.try_state::<Arc<AppState>>() {
                        let mut rt = st.wellness.lock();
                        rt.current_pill = None;
                        rt.pill_shown_ts = 0;
                    }
                }
                // Let both "main" and "wellness-pill" close & destroy cleanly so WebView2 releases 100% RAM!
                // RunEvent::ExitRequested below keeps the native Rust tray daemon running.
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_live_status,
            commands::toggle_tracking_pause,
            commands::get_dashboard_overview,
            commands::get_apps_ranking,
            commands::get_day_timeline,
            commands::get_heatmap,
            commands::get_time_of_day_analytics,
            commands::get_app_detail,
            commands::list_categories,
            commands::create_category,
            commands::set_app_category,
            commands::rename_app,
            commands::set_app_ignored,
            commands::ignore_exe_by_name,
            commands::list_ignored_apps,
            commands::list_rules,
            commands::upsert_rule,
            commands::delete_rule,
            commands::rescan_games,
            commands::get_discovered_games_count,
            commands::scan_preexisting_apps,
            commands::get_kanban_board,
            commands::create_kanban_column,
            commands::update_kanban_column,
            commands::delete_kanban_column,
            commands::create_kanban_card,
            commands::update_kanban_card,
            commands::move_kanban_card,
            commands::delete_kanban_card,
            commands::add_kanban_subtask,
            commands::toggle_kanban_subtask,
            commands::delete_kanban_subtask,
            commands::list_reminders,
            commands::upsert_reminder,
            commands::delete_reminder,
            commands::get_wellness_status,
            commands::unmute_wellness_today,
            commands::test_wellness_pill,
            commands::get_current_pill,
            commands::dismiss_wellness_pill,
            commands::get_settings,
            commands::save_settings,
            commands::suspend_global_shortcut,
            commands::resume_global_shortcut,
            commands::export_csv,
            commands::backup_sqlite,
            commands::list_backups,
            commands::restore_backup,
            commands::delete_session,
            commands::update_session_duration,
            commands::add_manual_session,
            commands::merge_apps,
            commands::add_custom_app,
            commands::add_kanban_card_time,
            commands::archive_kanban_card,
            commands::list_goals,
            commands::upsert_goal,
            commands::delete_goal,
            commands::get_wrapped_report,
            commands::list_notifications,
            commands::mark_notification_read,
            commands::mark_all_notifications_read,
            commands::get_database_path,
            commands::get_app_version,
            commands::check_for_updates,
            commands::get_pending_update,
            commands::download_and_install_update,
            commands::get_focus,
            commands::start_focus,
            commands::toggle_focus,
            commands::set_focus_mode,
            commands::finish_focus,
            commands::set_titles_hidden,
            commands::count_old_sessions,
            commands::list_pending_away,
            commands::take_open_away,
            commands::resolve_away,
            commands::open_external_url,
        ])
        .build(tauri::generate_context!())
        .expect("Błąd podczas budowania aplikacji PulseDesk")
        .run(|_app_handle, event| {
            // Keep the tiny native Rust tray daemon alive when all WebView2 windows are destroyed
            if let RunEvent::ExitRequested { api, code, .. } = event {
                if code.is_none() {
                    api.prevent_exit();
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;
    use tauri_plugin_global_shortcut::Shortcut;

    #[test]
    fn shortcut_recorder_formats_parse_in_tauri() {
        let samples = [
            "Ctrl+Shift+Space",
            "Alt+A",
            "F9",
            "F12",
            "Ctrl+Alt+0",
            "Ctrl+Shift+Up",
            "Ctrl+Backquote",
            "Ctrl+Numpad1",
            "Super+Shift+K",
        ];
        for s in samples {
            assert!(
                Shortcut::from_str(s).is_ok(),
                "Shortcut failed to parse: {s}"
            );
        }
    }
}
