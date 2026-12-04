use chrono::Local;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition};

use crate::models::WellnessPillPayload;
use crate::state::AppState;

pub fn tick_wellness(app: &AppHandle, state: &AppState, is_fullscreen: bool) {
    let settings = state.settings.read().clone();
    let today_str = Local::now().date_naive().format("%Y-%m-%d").to_string();
    let now_ts = chrono::Utc::now().timestamp();

    let mut trigger_payload: Option<WellnessPillPayload> = None;
    let mut should_check_goals = false;

    {
        let mut rt = state.wellness.lock();
        if rt.muted_today_date.as_deref() == Some(&today_str) {
            return;
        }
        if rt.current_pill.is_some() {
            // Pill is already displayed; don't stack another one
            return;
        }

        rt.goal_check_counter = rt.goal_check_counter.wrapping_add(1);
        if rt.goal_check_counter % 30 == 1 {
            should_check_goals = true;
        }

        if settings.wellness_enabled {
            if let Ok(rules) = state.db.list_reminders() {
                for r in rules {
                    if !r.enabled {
                        continue;
                    }
                    if let Some(&snooze_ts) = rt.snooze_until.get(&r.id) {
                        if now_ts < snooze_ts {
                            continue;
                        }
                    }

                    let sec = rt.active_seconds_map.entry(r.id).or_insert(0);
                    *sec += 1;

                    let threshold_sec = (r.interval_min.max(1)) * 60;
                    if *sec >= threshold_sec {
                        if settings.wellness_dnd_fullscreen && is_fullscreen {
                            // Defer until user exits fullscreen
                            continue;
                        }
                        let mins = *sec / 60;
                        *sec = 0;
                        let payload = WellnessPillPayload {
                            reminder_id: r.id,
                            title: r.title,
                            message: r.message,
                            icon: r.icon,
                            active_minutes: mins,
                        };
                        rt.current_pill = Some(payload.clone());
                        trigger_payload = Some(payload);
                        break;
                    }
                }
            }
        }
    }

    if let Some(payload) = trigger_payload {
        state.db.mark_reminder_triggered(payload.reminder_id, now_ts);
        show_pill_window(app, &payload);
        return;
    }

    // Check daily max_daily limits with notify_on_reach every ~30s
    if should_check_goals && !(settings.wellness_dnd_fullscreen && is_fullscreen) {
        if let Ok(goals) = state.db.list_goals_with_progress() {
            let mut goal_payload: Option<WellnessPillPayload> = None;
            {
                let mut rt = state.wellness.lock();
                if rt.current_pill.is_none() && rt.muted_today_date.as_deref() != Some(&today_str) {
                    for g in goals {
                        if !g.enabled || !g.notify_on_reach || g.goal_kind != "max_daily" {
                            continue;
                        }
                        if g.status != "exceeded" {
                            continue;
                        }
                        if rt.notified_goals_today.get(&g.id).map(|s| s.as_str()) == Some(&today_str) {
                            continue;
                        }
                        rt.notified_goals_today.insert(g.id, today_str.clone());
                        let payload = WellnessPillPayload {
                            reminder_id: -g.id,
                            title: format!("Przekroczono limit: {}", g.label),
                            message: format!(
                                "Dzisiejszy limit ({} min) został osiągnięty — czas na krótką przerwę lub zmianę aktywności.",
                                g.minutes_per_day
                            ),
                            icon: "activity".into(),
                            active_minutes: g.today_seconds / 60,
                        };
                        rt.current_pill = Some(payload.clone());
                        goal_payload = Some(payload);
                        break;
                    }
                }
            }
            if let Some(payload) = goal_payload {
                show_pill_window(app, &payload);
            }
        }
    }
}

pub fn show_pill_window(app: &AppHandle, payload: &WellnessPillPayload) {
    if let Some(win) = app.get_webview_window("wellness-pill") {
        // Position top-center on primary monitor (below Dynamic Island notch area)
        if let Ok(Some(monitor)) = win.primary_monitor() {
            let size = monitor.size();
            let scale = monitor.scale_factor();
            let pill_w = (472.0 * scale) as i32;
            let x = ((size.width as i32) - pill_w) / 2;
            let y = (54.0 * scale) as i32;
            let _ = win.set_position(PhysicalPosition::new(x, y));
        }
        let _ = win.show();
        let _ = win.emit("wellness:show", payload.clone());
    }
}

pub fn hide_pill_window(app: &AppHandle, state: &AppState, action: &str, reminder_id: i64) {
    let now_ts = chrono::Utc::now().timestamp();
    {
        let mut rt = state.wellness.lock();
        rt.current_pill = None;
        match action {
            "snooze" => {
                rt.snooze_until.insert(reminder_id, now_ts + 600); // +10 min
            }
            "mute_today" => {
                let today_str = Local::now().date_naive().format("%Y-%m-%d").to_string();
                rt.muted_today_date = Some(today_str);
            }
            _ => {
                rt.active_seconds_map.insert(reminder_id, 0);
                rt.snooze_until.remove(&reminder_id);
            }
        }
    }
    if let Some(win) = app.get_webview_window("wellness-pill") {
        let _ = win.hide();
    }
}
