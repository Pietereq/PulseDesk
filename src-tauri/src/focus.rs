//! Timer skupienia liczony w tle, niezależnie od otwartego okna.

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::db::Database;
use crate::models::WellnessPillPayload;
use crate::state::AppState;
use crate::wellness;

const KEY: &str = "focus_timer";
const HEARTBEAT_SEC: i64 = 15;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FocusTimer {
    card_id: i64,
    card_title: String,
    mode: String, // pomodoro25 | deep50 | stopwatch
    banked: i64,
    running_since: Option<i64>,
    seen_at: i64,
    notified: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FocusStatus {
    pub card_id: i64,
    pub card_title: String,
    pub mode: String,
    pub running: bool,
    pub elapsed_sec: i64,
    pub target_sec: i64,
}

impl FocusTimer {
    pub fn start(card_id: i64, card_title: String, now: i64) -> Self {
        Self {
            card_id,
            card_title,
            mode: "pomodoro25".into(),
            banked: 0,
            running_since: Some(now),
            seen_at: now,
            notified: false,
        }
    }

    fn target(&self) -> i64 {
        match self.mode.as_str() {
            "pomodoro25" => 25 * 60,
            "deep50" => 50 * 60,
            _ => 0,
        }
    }

    fn elapsed(&self, now: i64) -> i64 {
        self.banked + self.running_since.map_or(0, |s| (now - s).max(0))
    }

    fn pause(&mut self, now: i64) {
        self.banked = self.elapsed(now);
        self.running_since = None;
    }

    fn toggle(&mut self, now: i64) {
        if self.running_since.is_some() {
            self.pause(now);
        } else {
            self.running_since = Some(now);
        }
        self.seen_at = now;
    }

    fn set_mode(&mut self, mode: &str, now: i64) {
        self.mode = mode.to_string();
        self.notified = self.target() > 0 && self.elapsed(now) >= self.target();
    }

    /// Pomija czas uśpienia komputera.
    fn skip(&mut self, sec: i64) {
        if let Some(s) = self.running_since.as_mut() {
            *s += sec;
        }
    }

    /// `true` dokładnie raz, w chwili osiągnięcia celu.
    fn just_finished(&mut self, now: i64) -> bool {
        let done = self.target() > 0 && self.elapsed(now) >= self.target();
        let fire = done && !self.notified;
        self.notified |= done;
        fire
    }

    /// Po ponownym uruchomieniu programu: czas przestoju się nie liczy.
    fn resume_paused(mut self) -> Self {
        self.pause(self.seen_at);
        self
    }

    fn status(&self, now: i64) -> FocusStatus {
        FocusStatus {
            card_id: self.card_id,
            card_title: self.card_title.clone(),
            mode: self.mode.clone(),
            running: self.running_since.is_some(),
            elapsed_sec: self.elapsed(now),
            target_sec: self.target(),
        }
    }
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

fn store(db: &Database, t: Option<&FocusTimer>) {
    let json = t.and_then(|t| serde_json::to_string(t).ok());
    let _ = db.set_value(KEY, json.as_deref());
}

pub fn load(db: &Database) -> Option<FocusTimer> {
    let raw = db.get_value(KEY)?;
    serde_json::from_str::<FocusTimer>(&raw).ok().map(FocusTimer::resume_paused)
}

pub fn status(state: &AppState) -> Option<FocusStatus> {
    state.focus.lock().as_ref().map(|t| t.status(now()))
}

/// Wykonuje zmianę, zapisuje ją i powiadamia okno.
fn change(app: &AppHandle, state: &AppState, f: impl FnOnce(&mut Option<FocusTimer>)) {
    let mut guard = state.focus.lock();
    f(&mut guard);
    store(&state.db, guard.as_ref());
    let st = guard.as_ref().map(|t| t.status(now()));
    drop(guard);
    let _ = app.emit("focus:changed", st);
}

pub fn start(app: &AppHandle, state: &AppState, card_id: i64, title: String) {
    change(app, state, |t| *t = Some(FocusTimer::start(card_id, title, now())));
}

pub fn toggle(app: &AppHandle, state: &AppState) {
    change(app, state, |t| {
        if let Some(t) = t {
            t.toggle(now());
        }
    });
}

pub fn set_mode(app: &AppHandle, state: &AppState, mode: &str) {
    change(app, state, |t| {
        if let Some(t) = t {
            t.set_mode(mode, now());
        }
    });
}

pub fn finish(app: &AppHandle, state: &AppState, save: bool) -> Result<(), String> {
    if save {
        // Najpierw zapis, potem czyszczenie: błąd bazy nie może skasować czasu.
        if let Some(st) = status(state) {
            state.db.add_kanban_card_time(st.card_id, st.elapsed_sec.max(1))?;
        }
    }
    change(app, state, |t| *t = None);
    Ok(())
}

pub fn tick(app: &AppHandle, state: &AppState, now: i64, skipped: i64) {
    let finished = {
        let mut guard = state.focus.lock();
        let Some(t) = guard.as_mut() else { return };
        t.skip(skipped);
        let fire = t.just_finished(now);
        if fire || skipped > 0 || (t.running_since.is_some() && now - t.seen_at >= HEARTBEAT_SEC) {
            t.seen_at = now;
            store(&state.db, Some(t));
        }
        fire.then(|| t.status(now))
    };
    if let Some(st) = finished {
        let _ = app.emit("focus:changed", Some(st.clone()));
        wellness::alert(
            app,
            state,
            WellnessPillPayload {
                kind: "focus".into(),
                reminder_id: 0,
                title: "Sesja skupienia ukończona".into(),
                message: format!("{} min na zadaniu „{}”. Zapisz czas w PulseDesk.", st.target_sec / 60, st.card_title),
                icon: "timer".into(),
                active_minutes: st.elapsed_sec / 60,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timer() -> FocusTimer {
        FocusTimer::start(1, "Zadanie".into(), 1000)
    }

    #[test]
    fn counts_only_while_running() {
        let mut t = timer();
        t.toggle(1060);
        assert_eq!(t.elapsed(5000), 60);
        t.toggle(5000);
        assert_eq!(t.elapsed(5010), 70);
    }

    #[test]
    fn sleep_is_excluded() {
        let mut t = timer();
        t.skip(3600);
        assert_eq!(t.elapsed(1000 + 3600 + 30), 30);
    }

    #[test]
    fn target_fires_once() {
        let mut t = timer();
        assert!(!t.just_finished(1000 + 1499));
        assert!(t.just_finished(1000 + 1500));
        assert!(!t.just_finished(1000 + 1501));
        t.set_mode("deep50", 1000 + 1501);
        assert!(t.just_finished(1000 + 3000));
    }

    #[test]
    fn restart_keeps_time_up_to_last_heartbeat() {
        let mut t = timer();
        t.seen_at = 1100;
        let t = t.resume_paused();
        assert_eq!(t.elapsed(99_999), 100);
        assert!(!t.status(99_999).running);
    }
}
