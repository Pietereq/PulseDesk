use std::sync::Arc;

use tauri::{AppHandle, Emitter, State};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

use crate::autostart;
use crate::focus::{self, FocusStatus};
use crate::games::GameCatalog;
use crate::models::*;
use crate::preexisting::{self, PreexistingScanResult};
use crate::state::AppState;
use crate::updater::{self, UpdateInfo};
use crate::wellness;
use crate::windhawk::{self, Rgb};

#[tauri::command]
pub fn get_live_status(state: State<'_, Arc<AppState>>) -> LiveStatus {
    state.live_status.read().clone()
}

#[tauri::command]
pub fn toggle_tracking_pause(app: AppHandle, state: State<'_, Arc<AppState>>) -> bool {
    let paused = state.toggle_pause();
    let _ = app.emit("tracker:live-status", state.live_status.read().clone());
    paused
}

#[tauri::command]
pub fn get_dashboard_overview(
    state: State<'_, Arc<AppState>>,
    start_date: String,
    end_date: String,
) -> Result<DashboardOverview, String> {
    state.db.get_dashboard_overview(&start_date, &end_date)
}

#[tauri::command]
pub fn get_apps_ranking(
    state: State<'_, Arc<AppState>>,
    start_date: String,
    end_date: String,
    group_filter: Option<String>,
    source_filter: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<AppStatsRow>, String> {
    state.db.get_apps_ranking(
        &start_date,
        &end_date,
        group_filter.as_deref(),
        source_filter.as_deref(),
        limit,
    )
}

#[tauri::command]
pub fn get_day_timeline(
    state: State<'_, Arc<AppState>>,
    date: String,
) -> Result<Vec<SessionItem>, String> {
    state.db.get_day_timeline(&date)
}

#[tauri::command]
pub fn get_heatmap(
    state: State<'_, Arc<AppState>>,
    year: Option<i32>,
    category_id: Option<i64>,
    app_id: Option<i64>,
) -> Result<Vec<HeatmapDay>, String> {
    state.db.get_heatmap(year, category_id, app_id)
}

#[tauri::command]
pub fn get_time_of_day_analytics(
    state: State<'_, Arc<AppState>>,
    start_date: String,
    end_date: String,
    category_id: Option<i64>,
    app_id: Option<i64>,
) -> Result<TimeOfDayAnalytics, String> {
    state
        .db
        .get_time_of_day_analytics(&start_date, &end_date, category_id, app_id)
}

#[tauri::command]
pub fn get_app_detail(
    state: State<'_, Arc<AppState>>,
    app_id: i64,
    start_date: String,
    end_date: String,
) -> Result<AppDetailResponse, String> {
    state.db.get_app_detail(app_id, &start_date, &end_date)
}

#[tauri::command]
pub fn list_categories(state: State<'_, Arc<AppState>>) -> Result<Vec<Category>, String> {
    state.db.list_categories()
}

#[tauri::command]
pub fn create_category(
    state: State<'_, Arc<AppState>>,
    name: String,
    group_type: String,
    color: String,
    icon: String,
) -> Result<Category, String> {
    state.db.create_category(&name, &group_type, &color, &icon)
}

#[tauri::command]
pub fn set_app_category(
    state: State<'_, Arc<AppState>>,
    app_id: i64,
    category_id: i64,
) -> Result<(), String> {
    state.db.set_app_category(app_id, category_id)
}

#[tauri::command]
pub fn rename_app(
    state: State<'_, Arc<AppState>>,
    app_id: i64,
    new_name: String,
) -> Result<(), String> {
    state.db.rename_app(app_id, &new_name)
}

#[tauri::command]
pub fn set_app_ignored(
    state: State<'_, Arc<AppState>>,
    app_id: i64,
    ignored: bool,
) -> Result<(), String> {
    state.db.set_app_ignored(app_id, ignored)?;
    let today = state.db.get_today_total_seconds();
    state.live_status.write().today_total_seconds = today;
    Ok(())
}

#[tauri::command]
pub fn ignore_exe_by_name(
    state: State<'_, Arc<AppState>>,
    exe_name: String,
) -> Result<IgnoredAppItem, String> {
    let item = state.db.ignore_exe_by_name(&exe_name)?;
    let today = state.db.get_today_total_seconds();
    state.live_status.write().today_total_seconds = today;
    Ok(item)
}

#[tauri::command]
pub fn list_ignored_apps(state: State<'_, Arc<AppState>>) -> Result<Vec<IgnoredAppItem>, String> {
    state.db.list_ignored_apps()
}

fn collect_windows_app_paths_exes() -> std::collections::HashSet<String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE,
        KEY_ENUMERATE_SUB_KEYS, KEY_QUERY_VALUE, KEY_WOW64_64KEY,
    };

    let mut exes = std::collections::HashSet::new();
    let subkey: Vec<u16> = OsStr::new(r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    for root in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        let mut hkey: HKEY = ptr::null_mut();
        let st = unsafe {
            RegOpenKeyExW(
                root,
                subkey.as_ptr(),
                0,
                KEY_ENUMERATE_SUB_KEYS | KEY_QUERY_VALUE | KEY_WOW64_64KEY,
                &mut hkey,
            )
        };
        if st != ERROR_SUCCESS {
            continue;
        }
        let mut idx = 0u32;
        loop {
            let mut buf = [0u16; 260];
            let mut len = buf.len() as u32;
            let rc = unsafe {
                RegEnumKeyExW(
                    hkey,
                    idx,
                    buf.as_mut_ptr(),
                    &mut len,
                    ptr::null_mut(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                )
            };
            if rc != ERROR_SUCCESS {
                break;
            }
            idx += 1;
            let name = String::from_utf16_lossy(&buf[..len as usize]).to_lowercase();
            if name.ends_with(".exe") {
                exes.insert(name);
            }
        }
        unsafe { RegCloseKey(hkey) };
    }
    exes
}

#[tauri::command]
pub fn list_rules(
    state: State<'_, Arc<AppState>>,
    only_present: Option<bool>,
) -> Result<Vec<CategoryRule>, String> {
    let mut rules = state.db.list_rules()?;
    let (mut known_exes, mut known_names, known_paths) = state.db.list_known_app_fingerprints();

    // Add currently running processes
    for e in preexisting::collect_running_exe_names() {
        known_exes.insert(e);
    }
    // Add Windows App Paths registered executables
    for e in collect_windows_app_paths_exes() {
        known_exes.insert(e);
    }
    // Add discovered games (Steam/Epic/Riot)
    {
        let cat = state.catalog.read();
        for g in &cat.games {
            known_names.push(g.display_name.to_lowercase());
            for e in &g.exe_names_lower {
                known_exes.insert(e.clone());
            }
        }
    }

    for r in &mut rules {
        let pat_lo = r.pattern.trim().to_lowercase();
        r.present_on_pc = match r.match_type.as_str() {
            "exe" => known_exes.contains(&pat_lo),
            "path" => known_paths.iter().any(|p| p.contains(&pat_lo)),
            "title_contains" => {
                known_names.iter().any(|n| n.contains(&pat_lo))
                    || known_exes.iter().any(|e| e.contains(&pat_lo))
            }
            "title_regex" => regex::Regex::new(&r.pattern)
                .map(|re| known_names.iter().any(|n| re.is_match(n)))
                .unwrap_or(false),
            "source" | "domain" => true,
            _ => false,
        };
    }

    if only_present.unwrap_or(false) {
        rules.retain(|r| r.present_on_pc);
    }
    Ok(rules)
}

#[tauri::command]
pub fn upsert_rule(
    state: State<'_, Arc<AppState>>,
    id: Option<i64>,
    match_type: String,
    pattern: String,
    category_id: i64,
    override_display_name: Option<String>,
    priority: i64,
    enabled: bool,
) -> Result<i64, String> {
    let rid = state.db.upsert_rule(
        id,
        &match_type,
        &pattern,
        category_id,
        override_display_name.clone(),
        priority,
        enabled,
    )?;
    if enabled {
        state.db.apply_rule_retroactively(
            &match_type,
            &pattern,
            category_id,
            override_display_name.as_deref(),
        );
    }
    state.mark_rules_changed();
    Ok(rid)
}

#[tauri::command]
pub fn delete_rule(state: State<'_, Arc<AppState>>, id: i64) -> Result<(), String> {
    state.db.delete_rule(id)?;
    state.mark_rules_changed();
    Ok(())
}

#[tauri::command]
pub async fn rescan_games(state: State<'_, Arc<AppState>>) -> Result<GameScanResult, String> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let fresh = GameCatalog::scan(&st.assets_dir);
        let steam_count = fresh.games.iter().filter(|g| g.source == "steam").count();
        let epic_count = fresh.games.iter().filter(|g| g.source == "epic").count();
        let riot_count = fresh.games.iter().filter(|g| g.source == "riot").count();
        let total_games = fresh.games.len();
        let newly_added = st.db.sync_discovered_games(&fresh.games)?;
        *st.catalog.write() = fresh;
        Ok(GameScanResult {
            total_games,
            newly_added,
            steam_count,
            epic_count,
            riot_count,
        })
    })
    .await
    .map_err(|e| format!("Błąd skanowania gier: {e}"))?
}

#[tauri::command]
pub fn get_discovered_games_count(state: State<'_, Arc<AppState>>) -> usize {
    state.catalog.read().games.len()
}

#[tauri::command]
pub async fn scan_preexisting_apps(
    state: State<'_, Arc<AppState>>,
) -> Result<PreexistingScanResult, String> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let res = preexisting::scan_and_record_preexisting(&st);
        let today = st.db.get_today_total_seconds();
        st.live_status.write().today_total_seconds = today;
        res
    })
    .await
    .map_err(|e| format!("Błąd skanowania uruchomionych aplikacji: {e}"))
}

// ==================== KANBAN ====================

#[tauri::command]
pub fn get_kanban_board(
    state: State<'_, Arc<AppState>>,
    include_archived: Option<bool>,
) -> Result<Vec<KanbanColumn>, String> {
    state.db.get_kanban_board(include_archived.unwrap_or(false))
}

#[tauri::command]
pub fn create_kanban_column(
    state: State<'_, Arc<AppState>>,
    title: String,
    color: String,
) -> Result<KanbanColumn, String> {
    state.db.create_kanban_column(&title, &color)
}

#[tauri::command]
pub fn update_kanban_column(
    state: State<'_, Arc<AppState>>,
    id: i64,
    title: String,
    color: String,
) -> Result<(), String> {
    state.db.update_kanban_column(id, &title, &color)
}

#[tauri::command]
pub fn delete_kanban_column(state: State<'_, Arc<AppState>>, id: i64) -> Result<(), String> {
    state.db.delete_kanban_column(id)
}

#[tauri::command]
pub fn create_kanban_card(
    state: State<'_, Arc<AppState>>,
    column_id: i64,
    title: String,
    description: String,
    priority: String,
    labels: Vec<String>,
    due_date: Option<String>,
) -> Result<KanbanCard, String> {
    state
        .db
        .create_kanban_card(column_id, &title, &description, &priority, &labels, due_date)
}

#[tauri::command]
pub fn update_kanban_card(
    state: State<'_, Arc<AppState>>,
    id: i64,
    title: String,
    description: String,
    priority: String,
    labels: Vec<String>,
    due_date: Option<String>,
    archived: bool,
) -> Result<(), String> {
    state
        .db
        .update_kanban_card(id, &title, &description, &priority, &labels, due_date, archived)
}

#[tauri::command]
pub fn move_kanban_card(
    state: State<'_, Arc<AppState>>,
    card_id: i64,
    target_column_id: i64,
    target_index: i64,
) -> Result<(), String> {
    state
        .db
        .move_kanban_card(card_id, target_column_id, target_index)
}

#[tauri::command]
pub fn delete_kanban_card(state: State<'_, Arc<AppState>>, id: i64) -> Result<(), String> {
    state.db.delete_kanban_card(id)
}

#[tauri::command]
pub fn add_kanban_subtask(
    state: State<'_, Arc<AppState>>,
    card_id: i64,
    title: String,
) -> Result<KanbanSubtask, String> {
    state.db.add_kanban_subtask(card_id, &title)
}

#[tauri::command]
pub fn toggle_kanban_subtask(
    state: State<'_, Arc<AppState>>,
    id: i64,
    done: bool,
) -> Result<(), String> {
    state.db.toggle_kanban_subtask(id, done)
}

#[tauri::command]
pub fn delete_kanban_subtask(state: State<'_, Arc<AppState>>, id: i64) -> Result<(), String> {
    state.db.delete_kanban_subtask(id)
}

// ==================== WELLNESS / REMINDERS ====================

#[tauri::command]
pub fn list_reminders(state: State<'_, Arc<AppState>>) -> Result<Vec<ReminderRule>, String> {
    state.db.list_reminders()
}

#[tauri::command]
pub fn upsert_reminder(
    state: State<'_, Arc<AppState>>,
    id: Option<i64>,
    title: String,
    message: String,
    icon: String,
    interval_min: i64,
    enabled: bool,
) -> Result<i64, String> {
    let rid = state
        .db
        .upsert_reminder(id, &title, &message, &icon, interval_min, enabled)?;
    wellness::on_reminder_updated(&state, rid, interval_min, enabled);
    Ok(rid)
}

#[tauri::command]
pub fn delete_reminder(state: State<'_, Arc<AppState>>, id: i64) -> Result<(), String> {
    state.db.delete_reminder(id)
}

#[tauri::command]
pub fn get_wellness_status(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> WellnessStatus {
    wellness::get_wellness_status(&app, &state)
}

#[tauri::command]
pub fn unmute_wellness_today(state: State<'_, Arc<AppState>>) {
    wellness::unmute_wellness_today(&state);
}

// async: tworzenie okna w zwykłej komendzie potrafi zawiesić program na Windows
#[tauri::command]
pub async fn test_wellness_pill(app: AppHandle, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let payload = WellnessPillPayload {
        kind: "test".to_string(),
        reminder_id: 0,
        title: "Napij się wody i rozciągnij!".to_string(),
        message: "Krótka przerwa na regenerację — podgląd testowy (nie wycisza prawdziwych przypomnień).".to_string(),
        icon: "droplets".to_string(),
        active_minutes: 45,
    };
    {
        let mut rt = state.wellness.lock();
        rt.current_pill = Some(payload.clone());
        rt.pill_shown_ts = chrono::Utc::now().timestamp();
    }
    wellness::show_pill_window(&app, &payload);
    Ok(())
}

#[tauri::command]
pub fn get_current_pill(state: State<'_, Arc<AppState>>) -> Option<WellnessPillPayload> {
    state.wellness.lock().current_pill.clone()
}

#[tauri::command]
pub async fn dismiss_wellness_pill(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    action: String,
    kind: String,
    reminder_id: i64,
) -> Result<(), String> {
    wellness::hide_pill_window(&app, &state, &action, &kind, reminder_id);
    Ok(())
}

// ==================== SETTINGS & EXPORT ====================

#[tauri::command]
pub fn get_settings(state: State<'_, Arc<AppState>>) -> AppSettings {
    let mut s = state.settings.read().clone();
    s.autostart_enabled = autostart::is_enabled();
    s
}

#[tauri::command]
pub fn suspend_global_shortcut(app: AppHandle) {
    let _ = app.global_shortcut().unregister_all();
}

#[tauri::command]
pub fn resume_global_shortcut(app: AppHandle, state: State<'_, Arc<AppState>>) {
    let shortcut = state.settings.read().global_shortcut.clone();
    let _ = app.global_shortcut().unregister_all();
    if !shortcut.trim().is_empty() {
        let _ = crate::register_toggle_shortcut(&app, &shortcut);
    }
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    let prev = state.settings.read().clone();
    let old_shortcut = prev.global_shortcut.clone();

    // Only touch Windows autostart registry when autostart settings actually changed
    if prev.autostart_enabled != settings.autostart_enabled
        || prev.start_minimized != settings.start_minimized
    {
        autostart::set_enabled(settings.autostart_enabled, settings.start_minimized)?;
    }

    // Always re-apply global shortcut when changed (also handles clearing to "" or resuming after recorder suspend)
    let new_sc = settings.global_shortcut.trim().to_string();
    let old_sc = old_shortcut.trim().to_string();
    if old_sc != new_sc {
        let _ = app.global_shortcut().unregister_all();
        if !new_sc.is_empty() {
            if let Err(err) = crate::register_toggle_shortcut(&app, &new_sc) {
                if !old_sc.is_empty() {
                    let _ = crate::register_toggle_shortcut(&app, &old_sc);
                }
                return Err(err);
            }
        }
    }

    // Clear mute_today whenever user re-enables wellness reminders
    if !prev.wellness_enabled && settings.wellness_enabled {
        wellness::unmute_wellness_today(&state);
    }

    state.db.save_settings(&settings)?;
    *state.settings.write() = settings.clone();

    // Immediately broadcast accent color update
    let c1_fb = Rgb::from_hex(&settings.manual_accent_c1).unwrap_or(Rgb::new(0x4C, 0x8B, 0xF5));
    let c2_fb = Rgb::from_hex(&settings.manual_accent_c2).unwrap_or(Rgb::new(0x7E, 0x57, 0xFF));
    let wh = windhawk::poll(c1_fb, c2_fb);
    let (c1, c2) = if settings.sync_windhawk_color && wh.connected {
        (wh.primary.to_hex(), wh.secondary.to_hex())
    } else {
        (settings.manual_accent_c1.clone(), settings.manual_accent_c2.clone())
    };
    {
        let mut ls = state.live_status.write();
        ls.accent_c1 = c1.clone();
        ls.accent_c2 = c2.clone();
        ls.windhawk_connected = wh.connected;
        ls.windhawk_mod_key = wh.mod_key.clone();
        ls.windhawk_from_art = wh.from_album_art;
    }
    let _ = app.emit(
        "theme:accent-updated",
        AccentThemeEvent {
            c1,
            c2,
            windhawk_connected: wh.connected,
            mod_key: wh.mod_key,
            from_album_art: wh.from_album_art,
        },
    );

    let _ = app.emit("settings:updated", settings.clone());

    Ok(settings)
}

#[tauri::command]
pub fn export_csv(
    state: State<'_, Arc<AppState>>,
    start_date: String,
    end_date: String,
) -> Result<String, String> {
    let csv = state.db.export_sessions_csv(&start_date, &end_date)?;
    let exports_dir = dirs::document_dir()
        .unwrap_or_else(|| state.assets_dir.clone())
        .join("PulseDesk Exports");
    std::fs::create_dir_all(&exports_dir).map_err(|e| e.to_string())?;
    let filename = format!("pulsedesk_{}_{}.csv", start_date, end_date);
    let out = exports_dir.join(filename);
    std::fs::write(&out, csv).map_err(|e| e.to_string())?;
    Ok(out.to_string_lossy().to_string())
}

#[tauri::command]
pub fn backup_sqlite(state: State<'_, Arc<AppState>>) -> Result<String, String> {
    let settings = state.settings.read().clone();
    state.db.create_manual_backup(&settings)
}

#[tauri::command]
pub fn list_backups(state: State<'_, Arc<AppState>>) -> Result<Vec<BackupFileInfo>, String> {
    let settings = state.settings.read().clone();
    state.db.list_backups(&settings)
}

#[tauri::command]
pub fn restore_backup(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    backup_path: String,
) -> Result<String, String> {
    let settings = state.settings.read().clone();
    let safety = state.db.restore_backup(&backup_path, &settings)?;
    let today = state.db.get_today_total_seconds();
    state.live_status.write().today_total_seconds = today;
    let restored = state.db.get_settings();
    *state.settings.write() = restored.clone();
    let _ = app.emit("settings:updated", restored);
    state.mark_rules_changed();
    Ok(safety)
}

// ==================== SESSIONS & APPS (v1.1.0) ====================

#[tauri::command]
pub fn delete_session(state: State<'_, Arc<AppState>>, session_id: i64) -> Result<(), String> {
    state.db.delete_session(session_id)?;
    let today = state.db.get_today_total_seconds();
    state.live_status.write().today_total_seconds = today;
    Ok(())
}

#[tauri::command]
pub fn update_session_duration(
    state: State<'_, Arc<AppState>>,
    session_id: i64,
    new_duration_sec: i64,
) -> Result<(), String> {
    state.db.update_session_duration(session_id, new_duration_sec)?;
    let today = state.db.get_today_total_seconds();
    state.live_status.write().today_total_seconds = today;
    Ok(())
}

#[tauri::command]
pub fn add_manual_session(
    state: State<'_, Arc<AppState>>,
    app_id: i64,
    window_title: String,
    start_ts: i64,
    duration_sec: i64,
) -> Result<i64, String> {
    let id = state
        .db
        .add_manual_session(app_id, &window_title, start_ts, duration_sec)?;
    let today = state.db.get_today_total_seconds();
    state.live_status.write().today_total_seconds = today;
    Ok(id)
}

#[tauri::command]
pub fn merge_apps(
    state: State<'_, Arc<AppState>>,
    source_app_id: i64,
    target_app_id: i64,
) -> Result<usize, String> {
    state.db.merge_apps(source_app_id, target_app_id)
}

#[tauri::command]
pub fn add_custom_app(
    state: State<'_, Arc<AppState>>,
    display_name: String,
    exe_name: String,
    category_id: i64,
    source: String,
) -> Result<i64, String> {
    state
        .db
        .add_custom_app(&display_name, &exe_name, category_id, &source)
}

// ==================== KANBAN TIMER & ARCHIVE (v1.1.0) ====================

#[tauri::command]
pub fn add_kanban_card_time(
    state: State<'_, Arc<AppState>>,
    card_id: i64,
    seconds: i64,
) -> Result<i64, String> {
    state.db.add_kanban_card_time(card_id, seconds)
}

#[tauri::command]
pub fn archive_kanban_card(
    state: State<'_, Arc<AppState>>,
    card_id: i64,
    archived: bool,
) -> Result<(), String> {
    state.db.archive_kanban_card(card_id, archived)
}

// ==================== DAILY GOALS & LIMITS (v1.1.0) ====================

#[tauri::command]
pub fn list_goals(state: State<'_, Arc<AppState>>) -> Result<Vec<GoalItem>, String> {
    state.db.list_goals_with_progress()
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn upsert_goal(
    state: State<'_, Arc<AppState>>,
    id: Option<i64>,
    target_type: String,
    target_key: String,
    label: String,
    goal_kind: String,
    minutes_per_day: i64,
    enabled: bool,
    notify_on_reach: bool,
) -> Result<i64, String> {
    state.db.upsert_goal(
        id,
        &target_type,
        &target_key,
        &label,
        &goal_kind,
        minutes_per_day,
        enabled,
        notify_on_reach,
    )
}

#[tauri::command]
pub fn delete_goal(state: State<'_, Arc<AppState>>, id: i64) -> Result<(), String> {
    state.db.delete_goal(id)
}

// ==================== WRAPPED REPORTS & NOTIFICATIONS (v1.2.0) ====================

#[tauri::command]
pub fn get_wrapped_report(
    state: State<'_, Arc<AppState>>,
    period_kind: String,
    offset: Option<i32>,
) -> Result<WrappedReport, String> {
    state.db.get_wrapped_report(&period_kind, offset.unwrap_or(0))
}

#[tauri::command]
pub fn list_notifications(
    state: State<'_, Arc<AppState>>,
) -> Result<Vec<AppNotification>, String> {
    state.db.list_notifications()
}

#[tauri::command]
pub fn mark_notification_read(
    state: State<'_, Arc<AppState>>,
    id: String,
) -> Result<(), String> {
    state.db.mark_notification_read(&id)
}

#[tauri::command]
pub fn mark_all_notifications_read(
    state: State<'_, Arc<AppState>>,
    ids: Vec<String>,
) -> Result<(), String> {
    state.db.mark_all_notifications_read(&ids)
}

#[tauri::command]
pub fn get_database_path(state: State<'_, Arc<AppState>>) -> String {
    state.db.db_path().to_string_lossy().to_string()
}

// ==================== GITHUB UPDATER ====================

#[tauri::command]
pub fn get_app_version() -> String {
    updater::CURRENT_VERSION.to_string()
}

#[tauri::command]
pub async fn check_for_updates(state: State<'_, Arc<AppState>>) -> Result<UpdateInfo, String> {
    let info = tauri::async_runtime::spawn_blocking(updater::check_latest_release)
        .await
        .map_err(|e| format!("Błąd zadania sprawdzania aktualizacji: {e}"))??;
    *state.update.lock() = info.update_available.then(|| info.clone());
    Ok(info)
}

#[tauri::command]
pub fn get_pending_update(state: State<'_, Arc<AppState>>) -> Option<UpdateInfo> {
    state.update.lock().clone()
}

/// Adres i suma pochodzą z danych sprawdzonych w Rust, a nie z okna.
#[tauri::command]
pub async fn download_and_install_update(app: AppHandle, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let info = state.update.lock().clone().ok_or("Najpierw sprawdź aktualizacje.")?;
    tauri::async_runtime::spawn_blocking(move || updater::download_and_launch_installer(&app, &info))
        .await
        .map_err(|e| format!("Błąd zadania pobierania aktualizacji: {e}"))?
}

// ==================== FOCUS TIMER ====================

#[tauri::command]
pub fn get_focus(state: State<'_, Arc<AppState>>) -> Option<FocusStatus> {
    focus::status(&state)
}

#[tauri::command]
pub fn start_focus(app: AppHandle, state: State<'_, Arc<AppState>>, card_id: i64, title: String) -> Result<(), String> {
    // Zapis poprzedniego zadania, żeby przełączenie nie gubiło czasu
    if focus::status(&state).is_some_and(|f| f.card_id != card_id) {
        focus::finish(&app, &state, true)?;
    }
    focus::start(&app, &state, card_id, title);
    Ok(())
}

#[tauri::command]
pub fn toggle_focus(app: AppHandle, state: State<'_, Arc<AppState>>) {
    focus::toggle(&app, &state);
}

#[tauri::command]
pub fn set_focus_mode(app: AppHandle, state: State<'_, Arc<AppState>>, mode: String) {
    focus::set_mode(&app, &state, &mode);
}

#[tauri::command]
pub fn finish_focus(app: AppHandle, state: State<'_, Arc<AppState>>, save: bool) -> Result<(), String> {
    focus::finish(&app, &state, save)
}

// ==================== PRYWATNOŚĆ I NIEOBECNOŚCI ====================

#[tauri::command]
pub fn set_titles_hidden(state: State<'_, Arc<AppState>>, app_id: i64, hidden: bool) -> Result<(), String> {
    state.db.set_titles_hidden(app_id, hidden)
}

#[tauri::command]
pub fn count_old_sessions(state: State<'_, Arc<AppState>>, days: u32) -> Result<i64, String> {
    state.db.count_older_than(days, chrono::Utc::now().timestamp())
}

#[tauri::command]
pub fn list_pending_away(state: State<'_, Arc<AppState>>) -> Result<Vec<AwayPeriod>, String> {
    state.db.list_pending_away(chrono::Utc::now().timestamp())
}

/// Nieobecność wybrana w pigułce; odczyt ją kasuje.
#[tauri::command]
pub fn take_open_away(state: State<'_, Arc<AppState>>) -> Option<i64> {
    state.open_away.lock().take()
}

#[tauri::command]
pub fn resolve_away(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    id: i64,
    name: Option<String>,
    category_id: Option<i64>,
) -> Result<(), String> {
    let activity = match (name.as_deref(), category_id) {
        (Some(n), Some(c)) => Some((n, c)),
        (None, _) => None,
        _ => return Err("Wybierz kategorię.".into()),
    };
    state.db.resolve_away(id, activity)?;
    state.live_status.write().today_total_seconds = state.db.get_today_total_seconds();
    let _ = app.emit("away:changed", ());
    Ok(())
}

#[tauri::command]
pub fn open_external_url(url: String) -> Result<(), String> {
    updater::open_external_url(&url)
}
