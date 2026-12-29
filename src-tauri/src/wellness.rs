use chrono::Local;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};

use windows_sys::Win32::System::Diagnostics::Debug::MessageBeep;
use windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONASTERISK;

use crate::models::{GoalItem, ReminderCountdown, WellnessPillPayload, WellnessStatus};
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

        if rt.current_pill.is_some() {
            // Pill is genuinely active right now; don't stack another one
            return;
        }

        rt.goal_check_counter = rt.goal_check_counter.wrapping_add(1);
        if rt.goal_check_counter % 30 == 1 {
            should_check_goals = true;
        }

        let muted = rt.muted_today_date.as_deref() == Some(&today_str);
        if settings.wellness_enabled && !muted {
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
                            kind: "reminder".into(),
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
                            kind: "reminder".into(),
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

    if should_check_goals {
        check_goals(app, state, settings.wellness_dnd_fullscreen && is_fullscreen, now_ts, &today_str);
    }
}

const GOAL_SNOOZE_SEC: i64 = 600;
const WARN_BEFORE_SEC: i64 = 600;
/// Po tym czasie znikają pigułki bez odpowiedzi (przypomnienia zostają).
const PILL_TTL_SEC: i64 = 60;
/// Dłuższa nieobecność to raczej noc niż spotkanie, więc o nią nie pytamy.
const MAX_AWAY_SEC: i64 = 4 * 3600;

/// Co trzeba teraz powiedzieć o celu. Klucz nie pozwala powtórzyć tego samego dnia.
fn goal_notice(g: &GoalItem) -> Option<(&'static str, String, String)> {
    if !g.enabled || !g.notify_on_reach {
        return None;
    }
    let limit = g.minutes_per_day.max(1) * 60;
    let left = limit - g.today_seconds;
    if g.goal_kind != "max_daily" {
        return (left <= 0).then(|| {
            ("done", format!("Cel osiągnięty: {}", g.label), format!("{} min na dziś zrobione.", g.minutes_per_day))
        });
    }
    if left <= 0 {
        return Some((
            "over",
            format!("Limit wykorzystany: {}", g.label),
            format!("Dzisiejszy limit to {} min. Czas na przerwę albo zmianę zajęcia.", g.minutes_per_day),
        ));
    }
    // Uprzedzamy tylko wtedy, gdy limit jest wyraźnie dłuższy niż samo ostrzeżenie
    (left <= WARN_BEFORE_SEC && limit >= 3 * WARN_BEFORE_SEC).then(|| {
        (
            "warn",
            format!("Kończy się limit: {}", g.label),
            format!("Zostało {} min z {} min na dziś.", (left + 59) / 60, g.minutes_per_day),
        )
    })
}

fn check_goals(app: &AppHandle, state: &AppState, quiet: bool, now_ts: i64, today: &str) {
    let Ok(goals) = state.db.list_goals_with_progress() else { return };
    for g in goals {
        // Limit konkretnej gry ma działać właśnie wtedy, gdy gra zajmuje cały ekran
        if quiet && g.target_type != "app" {
            continue;
        }
        let Some((stage, title, message)) = goal_notice(&g) else { continue };
        {
            let mut rt = state.wellness.lock();
            let snoozed = rt.goal_snooze.get(&g.id).copied();
            if snoozed.is_some_and(|t| now_ts < t) || rt.goal_muted.get(&g.id).is_some_and(|d| d == today) {
                continue;
            }
            let key = format!("{today}:{stage}");
            if snoozed.is_none() && rt.notified_goals.get(&g.id) == Some(&key) {
                continue;
            }
            rt.goal_snooze.remove(&g.id);
            rt.notified_goals.insert(g.id, key);
        }
        alert(
            app,
            state,
            WellnessPillPayload {
                kind: "goal".into(),
                reminder_id: -g.id,
                title,
                message,
                icon: "activity".into(),
                active_minutes: g.today_seconds / 60,
            },
        );
        return;
    }
}

/// Pokazuje pigułkę od razu albo ustawia ją w kolejce za obecną.
pub fn alert(app: &AppHandle, state: &AppState, payload: WellnessPillPayload) {
    {
        let mut rt = state.wellness.lock();
        if rt.current_pill.is_some() {
            rt.queue.retain(|p| (&p.kind, p.reminder_id) != (&payload.kind, payload.reminder_id));
            rt.queue.push_back(payload);
            return;
        }
        rt.current_pill = Some(payload.clone());
        rt.pill_shown_ts = chrono::Utc::now().timestamp();
    }
    if payload.kind != "away" {
        // Gra na wyłączność ekranu zasłoni pigułkę, ale dźwięk będzie słychać
        unsafe { MessageBeep(MB_ICONASTERISK) };
    }
    show_pill_window(app, &payload);
}

/// Zdejmuje pigułki bez odpowiedzi i pokazuje następną z kolejki.
pub fn expire_pill(app: &AppHandle, state: &AppState, now: i64) {
    let (close, next) = {
        let mut rt = state.wellness.lock();
        let close = rt
            .current_pill
            .as_ref()
            .is_some_and(|p| p.kind != "reminder" && now - rt.pill_shown_ts >= PILL_TTL_SEC);
        if close {
            rt.current_pill = None;
        }
        let next = if rt.current_pill.is_none() { rt.queue.pop_front() } else { None };
        (close, next)
    };
    if let Some(p) = next {
        alert(app, state, p);
    } else if close {
        destroy_pill(app);
    }
}

fn worth_asking(from: i64, to: i64, min_minutes: u32) -> bool {
    let len = to - from;
    len >= min_minutes.max(1) as i64 * 60 && len <= MAX_AWAY_SEC
}

pub fn on_return_from_away(app: &AppHandle, state: &AppState, from: i64, to: i64, is_fullscreen: bool) {
    let settings = state.settings.read().clone();
    if !settings.ask_after_away || !worth_asking(from, to, settings.away_min_minutes) {
        return;
    }
    let Ok(id) = state.db.add_away_period(from, to) else { return };
    let _ = app.emit("away:changed", ());
    if settings.wellness_dnd_fullscreen && is_fullscreen {
        return; // pytanie poczeka w oknie programu
    }
    alert(
        app,
        state,
        WellnessPillPayload {
            kind: "away".into(),
            reminder_id: id,
            title: format!("Nie było Cię {} min. Co robiłeś?", (to - from) / 60),
            message: "Dopisz ten czas do historii albo go odrzuć.".into(),
            icon: "clock".into(),
            active_minutes: (to - from) / 60,
        },
    );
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
        // Pigułka nie może zabrać klawiatury grze ani edytorowi
        .focused(false)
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

pub fn hide_pill_window(app: &AppHandle, state: &AppState, action: &str, kind: &str, id: i64) {
    let now_ts = chrono::Utc::now().timestamp();
    let today = Local::now().date_naive().format("%Y-%m-%d").to_string();
    {
        let mut rt = state.wellness.lock();
        rt.current_pill = None;
        rt.pill_shown_ts = 0;
        match (kind, action) {
            ("reminder", "mute_today") => rt.muted_today_date = Some(today),
            ("reminder", _) => {
                rt.active_seconds_map.insert(id, 0);
                if action == "snooze" {
                    rt.snooze_until.insert(id, now_ts + 600);
                } else {
                    rt.snooze_until.remove(&id);
                }
            }
            // „Wycisz” przy celu dotyczy tylko tego celu: ostatni etap uznajemy za pokazany
            ("goal", "mute_today") => {
                rt.goal_snooze.remove(&-id);
                rt.goal_muted.insert(-id, today);
            }
            ("goal", "snooze") => {
                rt.goal_snooze.insert(-id, now_ts + GOAL_SNOOZE_SEC);
            }
            _ => {}
        }
    }
    destroy_pill(app);
    match (kind, action) {
        ("away", "discard") => {
            let _ = state.db.resolve_away(id, None);
            let _ = app.emit("away:changed", ());
        }
        ("away", "open") | ("focus", "open") => {
            if kind == "away" {
                *state.open_away.lock() = Some(id);
            }
            crate::show_main_window(app);
            let _ = app.emit("away:changed", ());
        }
        _ => {}
    }
}

/// Usuwa okno pigułki, żeby nie zajmowało pamięci.
fn destroy_pill(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("wellness-pill") {
        let _ = win.destroy();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn goal(kind: &str, limit_min: i64, used_sec: i64) -> GoalItem {
        GoalItem {
            id: 1,
            target_type: "app".into(),
            target_key: "exe:gra.exe".into(),
            label: "Gra".into(),
            goal_kind: kind.into(),
            minutes_per_day: limit_min,
            enabled: true,
            notify_on_reach: true,
            today_seconds: used_sec,
            progress_percent: 0.0,
            streak_days: 0,
            status: String::new(),
        }
    }
    fn stage(g: GoalItem) -> Option<&'static str> {
        goal_notice(&g).map(|n| n.0)
    }

    #[test]
    fn limit_warns_ten_minutes_early_then_reports_end() {
        assert_eq!(stage(goal("max_daily", 60, 49 * 60)), None);
        assert_eq!(stage(goal("max_daily", 60, 50 * 60)), Some("warn"));
        assert_eq!(stage(goal("max_daily", 60, 60 * 60)), Some("over"));
    }

    #[test]
    fn short_limit_has_no_early_warning() {
        assert_eq!(stage(goal("max_daily", 15, 60 * 6)), None);
    }

    #[test]
    fn disabled_notifications_stay_silent() {
        let mut g = goal("max_daily", 60, 7200);
        g.notify_on_reach = false;
        assert_eq!(stage(g), None);
    }

    #[test]
    fn asks_only_about_reasonable_absence() {
        assert!(!worth_asking(0, 300, 10));
        assert!(worth_asking(0, 600, 10));
        assert!(!worth_asking(0, 8 * 3600, 10));
    }
}
