//! Zamienia kolejne odczyty (co sekundę) na sesje w bazie.
//! Nie dotyka Win32, więc całą logikę czasu da się sprawdzić testami.

use std::collections::HashMap;

use crate::db::Database;

/// Dłuższa przerwa między odczytami oznacza uśpienie komputera.
const SLEEP_GAP_SEC: i64 = 30;
const FLUSH_EVERY_SEC: i64 = 15;
const MIN_SESSION_SEC: i64 = 2;
/// Jak długo pamiętać zamknięte sesje, żeby móc je przyciąć po wykryciu AFK.
const TRIM_MEMORY_SEC: i64 = 3600;
const MAX_TITLES: usize = 50;

#[derive(Debug, Clone)]
pub struct Activity {
    pub app_key: String,
    pub display_name: String,
    pub exe_name: String,
    pub exe_path: Option<String>,
    pub source: String,
    pub external_id: Option<String>,
    pub sub_context: Option<String>,
    pub cover_file: Option<String>,
    pub category_id: i64,
    pub title: String,
    pub fullscreen: bool,
}

pub enum Observed {
    Paused,
    /// Brak ruchu, blokada ekranu albo pusta powłoka.
    Away,
    /// Aplikacja wykluczona z liczenia.
    Ignored,
    Active(Activity),
}

pub struct Tick {
    pub now: i64,
    pub last_active: i64,
    pub merge_gap: i64,
    pub observed: Observed,
}

#[derive(Debug, Default)]
pub struct Outcome {
    pub switched: bool,
    /// Baza się zmieniła, więc sumę dnia trzeba policzyć od nowa.
    pub saved: bool,
    /// Zakończona nieobecność (od, do).
    pub away_ended: Option<(i64, i64)>,
    /// Sekundy, w których program nie działał (uśpienie).
    pub skipped: i64,
}

pub struct ActiveSession {
    pub session_id: i64,
    pub visit_id: i64,
    pub app_id: i64,
    pub app_key: String,
    pub display_name: String,
    pub category_name: String,
    pub category_color: String,
    pub source: String,
    pub title: String,
    pub start_ts: i64,
    pub last_flushed: i64,
    pub fullscreen: bool,
    hide_title: bool,
    titles: HashMap<String, i64>,
}

struct Closed {
    session_id: i64,
    visit_id: i64,
    app_id: i64,
    app_key: String,
    start: i64,
    end: i64,
}

/// Kiedy użytkownik był ostatnio przy komputerze.
#[derive(Debug, Default)]
pub struct Presence {
    last_active: i64,
}

impl Presence {
    /// `present` = pad, pełny ekran lub dźwięk, które mimo braku myszy oznaczają obecność.
    pub fn update(&mut self, now: i64, idle_sec: i64, present: bool) {
        let seen = if present { now } else { now - idle_sec };
        self.last_active = if self.last_active > now { seen } else { self.last_active.max(seen) };
    }

    pub fn is_away(&self, now: i64, threshold: i64) -> bool {
        now - self.last_active >= threshold
    }

    pub fn last_active(&self) -> i64 {
        self.last_active
    }
}

#[derive(Default)]
pub struct SessionEngine {
    active: Option<ActiveSession>,
    closed: Vec<Closed>,
    last_tick: Option<i64>,
    away_since: Option<i64>,
}

impl SessionEngine {
    pub fn active(&self) -> Option<&ActiveSession> {
        self.active.as_ref()
    }

    pub fn tick(
        &mut self,
        db: &Database,
        tick: Tick,
        icon_for: &dyn Fn(&Activity) -> Option<String>,
    ) -> Outcome {
        let mut out = Outcome::default();
        let now = tick.now;
        let prev = self.last_tick.replace(now).unwrap_or(now);
        let step = now - prev;

        if step < 0 || step > SLEEP_GAP_SEC {
            out.saved |= self.close_active(db, prev);
            self.closed.clear();
            if step > 0 {
                out.skipped = step;
                self.away_since.get_or_insert(prev);
            } else {
                self.away_since = None;
            }
        }
        self.closed.retain(|c| now - c.end <= TRIM_MEMORY_SEC);

        match tick.observed {
            Observed::Paused => {
                out.saved |= self.close_active(db, now);
                self.closed.clear();
                self.away_since = None;
            }
            Observed::Away => {
                let end = tick.last_active.min(now);
                if self.away_since.is_none() {
                    out.saved |= self.close_active(db, end);
                    out.saved |= self.trim_closed(db, end);
                    self.away_since = Some(end);
                }
            }
            Observed::Ignored => {
                self.end_away(now, &mut out);
                out.saved |= self.close_active(db, now);
            }
            Observed::Active(act) => {
                self.end_away(now, &mut out);
                self.track(db, act, now, step.clamp(0, SLEEP_GAP_SEC), tick.merge_gap, icon_for, &mut out);
            }
        }
        out
    }

    fn end_away(&mut self, now: i64, out: &mut Outcome) {
        out.away_ended = self.away_since.take().filter(|s| now > *s).map(|s| (s, now));
    }

    #[allow(clippy::too_many_arguments)]
    fn track(
        &mut self,
        db: &Database,
        act: Activity,
        now: i64,
        step: i64,
        merge_gap: i64,
        icon_for: &dyn Fn(&Activity) -> Option<String>,
        out: &mut Outcome,
    ) {
        if let Some(s) = self.active.as_mut().filter(|s| s.app_key == act.app_key) {
            // Czas od poprzedniego odczytu należy do tytułu, który był wtedy na ekranie.
            if !s.title.is_empty() {
                *s.titles.entry(s.title.clone()).or_insert(0) += step;
            }
            s.title = if s.hide_title { String::new() } else { clean_title(&act.title) };
            s.fullscreen = act.fullscreen;
            if now - s.last_flushed < FLUSH_EVERY_SEC {
                return;
            }
            out.saved = true;
            if !s.hide_title && db.titles_hidden(s.app_id) {
                s.hide_title = true;
                s.title.clear();
                s.titles.clear();
            }
            if save(db, s, now) {
                s.last_flushed = now;
                return;
            }
            // Wiersz zniknął (usunięty, scalony lub przywrócono kopię): zacznij od nowa.
            self.active = None;
        }

        out.switched = true;
        out.saved |= self.close_active(db, now);

        let icon = icon_for(&act);
        let Ok((app_id, _, display_name, meta)) = db.ensure_app(
            &act.app_key,
            &act.display_name,
            &act.exe_name,
            act.exe_path.as_deref(),
            &act.source,
            act.external_id.as_deref(),
            icon.as_deref(),
            act.cover_file.as_deref(),
            act.category_id,
            now,
        ) else {
            return;
        };
        let (category_name, category_color) = meta
            .split_once('|')
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .unwrap_or_else(|| ("Inne".into(), "#64748b".into()));
        let hide_title = db.titles_hidden(app_id);
        let title = if hide_title { String::new() } else { clean_title(&act.title) };

        let Ok(session_id) = db.insert_session(
            app_id,
            &title,
            act.sub_context.as_deref(),
            now,
            now + 1,
            false,
            act.fullscreen,
        ) else {
            return;
        };
        let visit_id = self
            .closed
            .iter()
            .rev()
            .find(|c| merge_gap > 0 && c.app_key == act.app_key && now - c.end <= merge_gap)
            .map(|c| c.visit_id)
            .unwrap_or(session_id);
        if visit_id != session_id {
            let _ = db.set_session_visit(session_id, visit_id);
        }
        self.active = Some(ActiveSession {
            session_id,
            visit_id,
            app_id,
            app_key: act.app_key,
            display_name,
            category_name,
            category_color,
            source: act.source,
            title,
            start_ts: now,
            last_flushed: now,
            fullscreen: act.fullscreen,
            hide_title,
            titles: HashMap::new(),
        });
    }

    fn close_active(&mut self, db: &Database, end: i64) -> bool {
        let Some(mut s) = self.active.take() else {
            return false;
        };
        if end - s.start_ts < MIN_SESSION_SEC {
            let _ = db.delete_tracked_session(s.session_id, s.app_id, s.start_ts);
            return true;
        }
        if db.titles_hidden(s.app_id) {
            s.title.clear();
            s.titles.clear();
        } else if !s.title.is_empty() {
            s.titles.entry(s.title.clone()).or_insert(1);
        }
        if save(db, &s, end) {
            self.closed.push(Closed {
                session_id: s.session_id,
                visit_id: s.visit_id,
                app_id: s.app_id,
                app_key: s.app_key,
                start: s.start_ts,
                end,
            });
        }
        true
    }

    /// Przycina sesje zapisane już po ostatnim ruchu użytkownika.
    fn trim_closed(&mut self, db: &Database, end: i64) -> bool {
        let mut changed = false;
        self.closed.retain_mut(|c| {
            if c.end <= end {
                return true;
            }
            changed = true;
            if end - c.start < MIN_SESSION_SEC {
                let _ = db.delete_tracked_session(c.session_id, c.app_id, c.start);
                return false;
            }
            let _ = db.trim_tracked_session(c.session_id, c.app_id, c.start, end);
            c.end = end;
            true
        });
        changed
    }
}

fn save(db: &Database, s: &ActiveSession, end: i64) -> bool {
    let mut titles: Vec<(String, i64)> = s
        .titles
        .iter()
        .filter(|(_, sec)| **sec > 0)
        .map(|(t, sec)| (t.clone(), *sec))
        .collect();
    titles.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    titles.truncate(MAX_TITLES);
    let main_title = titles.first().map(|t| t.0.as_str()).unwrap_or(&s.title);
    let ok = db
        .update_tracked_session(s.session_id, s.app_id, s.start_ts, end, main_title, s.fullscreen)
        .unwrap_or(true); // chwilowy błąd bazy to nie powód, by dzielić sesję
    if ok && !titles.is_empty() {
        let _ = db.save_title_usage(s.session_id, &titles);
    }
    ok
}

/// Usuwa liczniki „(3)” i animowane znaczki, które zmieniają tytuł co sekundę.
pub fn clean_title(raw: &str) -> String {
    let mut t = raw.trim();
    loop {
        let before = t;
        if let Some(rest) = t.strip_prefix('(') {
            if let Some((num, tail)) = rest.split_once(')') {
                if !num.is_empty() && num.chars().all(|c| c.is_ascii_digit() || c == '+') {
                    t = tail.trim_start();
                }
            }
        }
        t = t.trim_start_matches(|c: char| {
            !c.is_alphanumeric() && !"([{<\"'#@/\\.~$_„".contains(c)
        });
        if t == before {
            break;
        }
    }
    if t.is_empty() { raw.trim().to_string() } else { t.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::tests::TestDb;

    const T0: i64 = 1_773_000_000;

    struct Rig {
        t: TestDb,
        e: SessionEngine,
    }

    impl Rig {
        fn new() -> Self {
            Self { t: TestDb::new(), e: SessionEngine::default() }
        }
        fn at(&mut self, sec: i64, last_active: i64, observed: Observed) -> Outcome {
            self.e.tick(
                &self.t,
                Tick { now: T0 + sec, last_active: T0 + last_active, merge_gap: 25, observed },
                &|_| None,
            )
        }
        fn use_app(&mut self, exe: &str, title: &str, range: std::ops::Range<i64>) {
            for s in range {
                self.at(s, s, Observed::Active(act(&self.t, exe, title)));
            }
        }
        /// (exe, start, koniec) względem T0
        fn rows(&self) -> Vec<(String, i64, i64)> {
            self.t
                .tracked_rows()
                .into_iter()
                .map(|(e, s, n)| (e, s - T0, n - T0))
                .collect()
        }
    }

    fn act(t: &TestDb, exe: &str, title: &str) -> Activity {
        Activity {
            app_key: format!("exe:{exe}"),
            display_name: exe.into(),
            exe_name: exe.into(),
            exe_path: None,
            source: "desktop".into(),
            external_id: None,
            sub_context: None,
            cover_file: None,
            category_id: t.get_category_id_by_slug("other"),
            title: title.into(),
            fullscreen: false,
        }
    }

    #[test]
    fn afk_ends_session_at_last_input() {
        let mut r = Rig::new();
        r.use_app("a", "", 0..100);
        for s in 100..280 {
            let o = Observed::Active(act(&r.t, "a", ""));
            r.at(s, 100, o);
        }
        r.at(280, 100, Observed::Away);
        assert_eq!(r.rows(), vec![("a".into(), 0, 100)]);
    }

    #[test]
    fn popup_during_idle_does_not_keep_time_after_last_input() {
        let mut r = Rig::new();
        r.use_app("a", "", 0..100);
        for s in 100..200 {
            let o = Observed::Active(act(&r.t, "a", ""));
            r.at(s, 60, o);
        }
        for s in 200..240 {
            let o = Observed::Active(act(&r.t, "popup", ""));
            r.at(s, 60, o);
        }
        r.at(240, 60, Observed::Away);
        assert_eq!(r.rows(), vec![("a".into(), 0, 60)]);
    }

    #[test]
    fn sleep_is_not_counted_and_is_reported_as_away() {
        let mut r = Rig::new();
        r.use_app("a", "", 0..60);
        let o = Observed::Active(act(&r.t, "a", ""));
        let out = r.at(8 * 3600, 8 * 3600, o);
        assert_eq!(out.away_ended, Some((T0 + 59, T0 + 8 * 3600)));
        assert_eq!(out.skipped, 8 * 3600 - 59);
        assert_eq!(r.rows()[0], ("a".into(), 0, 59));
        assert_eq!(r.rows()[1].1, 8 * 3600);
    }

    #[test]
    fn clock_moved_back_does_not_break_sessions() {
        let mut r = Rig::new();
        r.use_app("a", "", 100..160);
        let o = Observed::Active(act(&r.t, "a", ""));
        let out = r.at(10, 10, o);
        assert_eq!(out.away_ended, None);
        assert_eq!(r.rows().iter().filter(|x| x.2 < x.1).count(), 0);
    }

    #[test]
    fn quick_switch_keeps_one_visit_without_overlap() {
        let mut r = Rig::new();
        r.use_app("a", "", 0..60);
        r.use_app("b", "", 60..70);
        r.use_app("a", "", 70..100);
        r.at(100, 100, Observed::Paused);
        assert_eq!(
            r.rows(),
            vec![("a".into(), 0, 60), ("b".into(), 60, 70), ("a".into(), 70, 100)]
        );
        let v = r.t.tracked_visits();
        assert_eq!(v[0], v[2]);
        assert_ne!(v[0], v[1]);
    }

    #[test]
    fn return_after_merge_gap_starts_new_visit() {
        let mut r = Rig::new();
        r.use_app("a", "", 0..60);
        r.use_app("b", "", 60..100);
        r.use_app("a", "", 100..120);
        let v = r.t.tracked_visits();
        assert_ne!(v[0], v[2]);
    }

    #[test]
    fn flicker_under_two_seconds_is_dropped() {
        let mut r = Rig::new();
        r.use_app("a", "", 0..60);
        r.use_app("b", "", 60..61);
        r.use_app("a", "", 61..90);
        assert!(r.rows().iter().all(|x| x.0 == "a"));
    }

    #[test]
    fn time_is_split_between_titles_and_longest_wins() {
        let mut r = Rig::new();
        r.use_app("a", "(3) ⠋ Projekt", 0..60);
        r.use_app("a", "⠙ Projekt", 60..80);
        r.use_app("a", "Inny", 80..100);
        r.at(100, 100, Observed::Paused);
        assert_eq!(r.rows().len(), 1);
        let titles = r.t.titles_of_last_session();
        assert_eq!(titles[0].0, "Projekt");
        assert!((78..=81).contains(&titles[0].1), "{titles:?}");
        assert_eq!(titles[1].0, "Inny");
    }

    #[test]
    fn deleted_live_session_is_restarted() {
        let mut r = Rig::new();
        r.use_app("a", "", 0..20);
        let id = r.e.active().unwrap().session_id;
        r.t.delete_session(id).unwrap();
        r.use_app("a", "", 20..60);
        assert_ne!(r.e.active().unwrap().session_id, id);
        assert_eq!(r.rows().len(), 1);
    }

    #[test]
    fn presence_waits_full_threshold_after_exemption_ends() {
        let mut p = Presence::default();
        p.update(1000, 0, false);
        p.update(2000, 1000, true); // film gra, brak ruchu
        assert!(!p.is_away(2100, 180));
        assert!(p.is_away(2180, 180));
        assert_eq!(p.last_active(), 2000);
    }
}
