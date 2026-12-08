use chrono::Local;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};

use crate::models::{ReminderCountdown, WellnessPillPayload, WellnessStatus};
use crate::state::AppState;

const LIGHTWEIGHT_BROWSER_ARGS: &str =
    "--disable-features=msSmartScreenProtection,msEdgeOnRamp,Translate --disable-background-networking --disable-sync";

pub fn tick_wellness(app: &AppHandle, state: &AppState, is_fullscreen: bool) {
    let settings = state.settings.read().clone();
    let today_str = Local::now().date_naive().format("%Y-%m-%d").to_string();
    let now_ts = chrono::Utc::now().timestamp();

    // Self-heal deadlock: if state thinks a pill is shown (>5s ago), verify the window actually exists
    let window_actually_exists = app.get_webview_window("wellness-pill").is_some();

    let mut trigger_payload: Option<WellnessPillPayload> = None;
    let mut should_check_goals = false;

    {
        let mut rt = state.wellness.lock();

        if rt.current_pill.is_some()
            && !window_actually_exists
            && now_ts - rt.pill_shown_ts > 5
        {
            rt.current_pill = None;
        }

        if rt.muted_today_date.as_deref() == Some(&today_str) {
            return;
        }
        if rt.current_pill.is_some() {
            // Pill is genuinely active right now; don't stack another one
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

                    // Handle active snooze properly: once snooze expires, fire immediately!
                    if let Some(&snooze_ts) = rt.snooze_until.get(&r.id) {
                        if now_ts < snooze_ts {
                            continue;
                        }
                        if settings.wellness_dnd_fullscreen && is_fullscreen {
                            // Defer until user exits fullscreen
                            continue;
                        }
                        rt.snooze_until.remove(&r.id);
                        rt.active_seconds_map.insert(r.id, 0);
                        let payload = WellnessPillPayload {
                            reminder_id: r.id,
                            title: r.title,
                            message: r.message,
                            icon: r.icon,
                            active_minutes: r.interval_min.max(1),
                        };
                        rt.current_pill = Some(payload.clone());
                        rt.pill_shown_ts = now_ts;
                        trigger_payload = Some(payload);
                        break;
                    }

                    let sec = rt.active_seconds_map.entry(r.id).or_insert(0);
                    *sec += 1;

                    let threshold_sec = (r.interval_min.max(1)) * 60;
                    if *sec >= threshold_sec {
                        if settings.wellness_dnd_fullscreen && is_fullscreen {
                            // Defer until user exits fullscreen (cap at threshold so it fires right away after)
                            *sec = threshold_sec;
                            continue;
                        }
                        let mins = (*sec / 60).max(1);
                        *sec = 0;
                        let payload = WellnessPillPayload {
                            reminder_id: r.id,
                            title: r.title,
                            message: r.message,
                            icon: r.icon,
                            active_minutes: mins,
                        };
                        rt.current_pill = Some(payload.clone());
                        rt.pill_shown_ts = now_ts;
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
                        rt.pill_shown_ts = now_ts;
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

pub fn get_wellness_status(app: &AppHandle, state: &AppState) -> WellnessStatus {
    let settings = state.settings.read().clone();
    let is_fs = state.live_status.read().is_fullscreen;
    let today_str = Local::now().date_naive().format("%Y-%m-%d").to_string();
    let now_ts = chrono::Utc::now().timestamp();
    let rules = state.db.list_reminders().unwrap_or_default();

    let pill_visible = app
        .get_webview_window("wellness-pill")
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false);

    let rt = state.wellness.lock();
    let muted_today = rt.muted_today_date.as_deref() == Some(&today_str);

    let countdowns: Vec<ReminderCountdown> = rules
        .into_iter()
        .filter(|r| r.enabled)
        .map(|r| {
            let snoozed_seconds = rt
                .snooze_until
                .get(&r.id)
                .map(|&ts| (ts - now_ts).max(0))
                .unwrap_or(0);
            let elapsed = *rt.active_seconds_map.get(&r.id).unwrap_or(&0);
            let threshold = (r.interval_min.max(1)) * 60;
            let remaining_seconds = if snoozed_seconds > 0 {
                snoozed_seconds
            } else {
                (threshold - elapsed).max(0)
            };
            ReminderCountdown {
                reminder_id: r.id,
                remaining_seconds,
                snoozed_seconds,
            }
        })
        .collect();

    WellnessStatus {
        enabled: settings.wellness_enabled,
        muted_today,
        blocked_by_fullscreen: settings.wellness_dnd_fullscreen && is_fs,
        pill_visible,
        countdowns,
    }
}

pub fn unmute_wellness_today(state: &AppState) {
    let mut rt = state.wellness.lock();
    rt.muted_today_date = None;
}

pub fn on_reminder_updated(state: &AppState, id: i64, interval_min: i64, enabled: bool) {
    let mut rt = state.wellness.lock();
    if !enabled {
        rt.active_seconds_map.insert(id, 0);
        rt.snooze_until.remove(&id);
        return;
    }
    // Reset snooze & clamp elapsed seconds if interval was shortened
    rt.snooze_until.remove(&id);
    let max_sec = (interval_min.max(1)) * 60;
    if let Some(sec) = rt.active_seconds_map.get_mut(&id) {
        if *sec >= max_sec {
            *sec = max_sec.saturating_sub(5);
        }
    }
}

pub fn show_pill_window(app: &AppHandle, payload: &WellnessPillPayload) {
    // Reuse existing pill window if open, otherwise create on demand (0 MB RAM when idle!)
    let win = if let Some(existing) = app.get_webview_window("wellness-pill") {
        existing
    } else {
        let builder = WebviewWindowBuilder::new(
            app,
            "wellness-pill",
            WebviewUrl::App("pill.html".into()),
        )
        .title("PulseDesk Reminder")
        .inner_size(472.0, 100.0)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false)
        .visible(false)
        .additional_browser_args(LIGHTWEIGHT_BROWSER_ARGS);

        match builder.build() {
            Ok(w) => w,
            Err(_) => return,
        }
    };

    // Position top-center on primary monitor (below Dynamic Island notch area)
    if let Ok(Some(monitor)) = win.primary_monitor() {
        let size = monitor.size();
        let scale = monitor.scale_factor();
        let pill_w = (472.0 * scale) as i32;
        let x = ((size.width as i32) - pill_w) / 2;
        let y = (54.0 * scale) as i32;
        let _ = win.set_position(PhysicalPosition::new(x, y));
    }
    let _ = win.unminimize();
    let _ = win.set_always_on_top(true);
    let _ = win.show();
    let _ = win.emit("wellness:show", payload.clone());
}

pub fn hide_pill_window(app: &AppHandle, state: &AppState, action: &str, reminder_id: i64) {
    let now_ts = chrono::Utc::now().timestamp();
    {
        let mut rt = state.wellness.lock();
        rt.current_pill = None;
        rt.pill_shown_ts = 0;
        // Ignore test pills (id == 0) for snooze/mute so testing never silences real reminders!
        if reminder_id > 0 {
            match action {
                "snooze" => {
                    rt.snooze_until.insert(reminder_id, now_ts + 600); // +10 min
                    rt.active_seconds_map.insert(reminder_id, 0);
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
        } else if reminder_id < 0 && action == "mute_today" {
            let today_str = Local::now().date_naive().format("%Y-%m-%d").to_string();
            rt.muted_today_date = Some(today_str);
        }
    }
    // Destroy pill WebView completely so it consumes 0 MB RAM between reminders
    if let Some(win) = app.get_webview_window("wellness-pill") {
        let _ = win.destroy();
    }
}
