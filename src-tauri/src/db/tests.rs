use super::*;

#[test]
fn sqlite_seed_and_analytics_roundtrip() {
    let tmp = std::env::temp_dir().join(format!(
        "pulsedesk_test_{}.db",
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    let db = Database::open(tmp.clone()).expect("open db");
    let cats = db.list_categories().expect("cats");
    assert!(cats.len() >= 8);

    let prod_id = db.get_category_id_by_slug("productivity");
    let now = chrono::Utc::now().timestamp();
    let (app_id, _, _, _) = db
        .ensure_app(
            "exe:blender.exe",
            "Blender",
            "blender.exe",
            Some(r"C:\Program Files\Blender\blender.exe"),
            "desktop",
            None,
            None,
            None,
            prod_id,
            now - 1200,
        )
        .expect("ensure app");
    db.insert_session(app_id, "scene.blend - Blender", None, now - 1200, now, false, false)
        .expect("insert session");

    let today = Local::now().date_naive().format("%Y-%m-%d").to_string();
    let ov = db.get_dashboard_overview(&today, &today).expect("overview");
    assert!(ov.total_seconds >= 1199);
    assert_eq!(ov.top_apps.len(), 1);
    assert_eq!(ov.top_apps[0].all_time_seconds, 1200);

    let tod = db
        .get_time_of_day_analytics(&today, &today, None, None)
        .expect("tod");
    assert!(tod.total_seconds >= 1199);
    assert!(tod.peak_hour.is_some());

    // Kanban roundtrip
    let cols = db.get_kanban_board(false).expect("kanban");
    assert_eq!(cols.len(), 3);
    let card = db
        .create_kanban_card(cols[0].id, "Test task", "Desc", "high", &["Dev".into()], None)
        .expect("card");
    let sub = db.add_kanban_subtask(card.id, "Sub 1").expect("subtask");
    db.toggle_kanban_subtask(sub.id, true).expect("toggle");
    db.move_kanban_card(card.id, cols[1].id, 0).expect("move");
    let cols2 = db.get_kanban_board(false).expect("kanban2");
    assert_eq!(cols2[1].cards.len(), 1);
    assert!(cols2[1].cards[0].subtasks[0].done);

    // Kanban Focus Timer + Archive
    let tracked = db.add_kanban_card_time(card.id, 1500).expect("track time");
    assert_eq!(tracked, 1500);
    db.archive_kanban_card(card.id, true).expect("archive");
    let cols_active = db.get_kanban_board(false).expect("active board");
    assert_eq!(cols_active[1].cards.len(), 0);
    let cols_all = db.get_kanban_board(true).expect("archived board");
    assert_eq!(cols_all[1].cards.len(), 1);
    assert_eq!(cols_all[1].cards[0].tracked_seconds, 1500);

    // Manual session + delete + merge apps
    let manual_id = db
        .add_manual_session(app_id, "Offline Sketching", now - 3600, 1800)
        .expect("manual session");
    db.update_session_duration(manual_id, 900).expect("trim");
    db.delete_session(manual_id).expect("delete session");

    let custom_app_id = db
        .add_custom_app("Blender Duplicate", "blender_dup.exe", prod_id, "desktop")
        .expect("custom app");
    db.insert_session(custom_app_id, "dup.blend", None, now - 4000, now - 3500, false, false)
        .expect("dup session");
    let moved = db.merge_apps(custom_app_id, app_id).expect("merge apps");
    assert_eq!(moved, 1);

    // Goals + Focus Score
    let goals = db.list_goals_with_progress().expect("goals");
    assert!(goals.len() >= 2);
    let ov2 = db.get_dashboard_overview(&today, &today).expect("overview2");
    assert!(ov2.focus_score > 0);
    assert!(ov2.productivity_seconds >= 1200);

    // Wrapped report + Notifications
    let wrapped = db.get_wrapped_report("weekly", 0).expect("wrapped weekly");
    assert!(wrapped.total_seconds >= 1200);
    assert_eq!(wrapped.top_apps.len(), 1);
    assert!(!wrapped.persona_title.is_empty());
    db.mark_notification_read("wrapped:weekly:test").expect("mark read");
    let _notifs = db.list_notifications().expect("notifs");

    let _ = std::fs::remove_file(&tmp);
}

/// Tymczasowa baza kasowana po teście (także po panice).
pub(crate) struct TestDb {
    pub db: Database,
    dir: PathBuf,
}

impl TestDb {
    pub(crate) fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "pulsedesk_t_{}_{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let db = Database::open(dir.join("data.db")).expect("open db");
        Self { db, dir }
    }

    pub(crate) fn app(&self, exe: &str, slug: &str) -> i64 {
        let cat = self.db.get_category_id_by_slug(slug);
        self.db
            .ensure_app(&format!("exe:{exe}"), exe, exe, None, "desktop", None, None, None, cat, 1)
            .unwrap()
            .0
    }

    pub(crate) fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }
}

impl std::ops::Deref for TestDb {
    type Target = Database;
    fn deref(&self) -> &Database {
        &self.db
    }
}

impl Drop for TestDb {
    fn drop(&mut self) {
        *self.db.conn.lock() = Connection::open_in_memory().unwrap();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Południe 10 marca 2026: z dala od północy i zmiany czasu.
fn noon() -> i64 {
    let d = NaiveDate::from_ymd_opt(2026, 3, 10).unwrap().and_hms_opt(12, 0, 0).unwrap();
    Local.from_local_datetime(&d).unwrap().timestamp()
}
const DAY: &str = "2026-03-10";

#[test]
fn overlapping_sessions_count_each_second_once() {
    let t = TestDb::new();
    let (code, chat) = (t.app("code.exe", "productivity"), t.app("chat.exe", "apps"));
    let n = noon();
    t.insert_session(code, "", None, n, n + 1500, false, false).unwrap();
    t.insert_session(chat, "", None, n + 100, n + 120, false, false).unwrap();

    let ov = t.get_dashboard_overview(DAY, DAY).unwrap();
    assert_eq!(ov.total_seconds, 1500);
    assert_eq!(ov.by_category.iter().map(|c| c.seconds).sum::<i64>(), 1500);
    assert_eq!(ov.daily_series[0].total_seconds, 1500);

    let rank = t.get_apps_ranking(DAY, DAY, None, None, None).unwrap();
    let sec = |id| rank.iter().find(|a| a.app_id == id).unwrap().range_seconds;
    assert_eq!((sec(code), sec(chat)), (1480, 20));
    assert_eq!(rank.iter().find(|a| a.app_id == code).unwrap().all_time_seconds, 1480);

    let tod = t.get_time_of_day_analytics(DAY, DAY, None, None).unwrap();
    assert_eq!(tod.total_seconds, 1500);
}

#[test]
fn background_sessions_stay_on_timeline_but_not_in_totals() {
    let t = TestDb::new();
    let chat = t.app("discord.exe", "apps");
    let n = noon();
    t.insert_background_session(chat, "", None, n, n + 3600).unwrap();

    assert_eq!(t.get_dashboard_overview(DAY, DAY).unwrap().total_seconds, 0);
    let rank = t.get_apps_ranking(DAY, DAY, None, None, None).unwrap();
    assert!(rank.iter().all(|a| a.range_seconds == 0));
    assert_eq!(t.get_day_timeline(DAY).unwrap().len(), 1);
}

#[test]
fn split_visit_counts_as_one_session_and_one_deep_work_block() {
    let t = TestDb::new();
    let code = t.app("code.exe", "productivity");
    let chat = t.app("chat.exe", "apps");
    let n = noon();
    let first = t.insert_session(code, "", None, n, n + 1000, false, false).unwrap();
    t.insert_session(chat, "", None, n + 1000, n + 1010, false, false).unwrap();
    let second = t.insert_session(code, "", None, n + 1010, n + 1610, false, false).unwrap();
    t.set_session_visit(second, first).unwrap();

    let ov = t.get_dashboard_overview(DAY, DAY).unwrap();
    assert_eq!(ov.deep_work_blocks, 1);
    assert_eq!(ov.longest_session_seconds, 1600);
    let rank = t.get_apps_ranking(DAY, DAY, None, None, None).unwrap();
    assert_eq!(rank.iter().find(|a| a.app_id == code).unwrap().session_count, 1);
}

#[test]
fn title_breakdown_uses_time_per_title() {
    let t = TestDb::new();
    let code = t.app("code.exe", "productivity");
    let n = noon();
    let s = t.insert_session(code, "B", None, n, n + 1000, false, false).unwrap();
    t.save_title_usage(s, &[("A".into(), 900), ("B".into(), 100)]).unwrap();

    let d = t.get_app_detail(code, DAY, DAY).unwrap();
    let got: Vec<_> = d.top_titles.iter().map(|x| (x.title.as_str(), x.seconds)).collect();
    assert_eq!(got, vec![("A", 900), ("B", 100)]);
}

#[test]
fn update_reports_missing_session_instead_of_touching_another() {
    let t = TestDb::new();
    let a = t.app("a.exe", "apps");
    let n = noon();
    let id = t.insert_session(a, "", None, n, n + 10, false, false).unwrap();
    assert!(t.update_tracked_session(id, a, n, n + 20, "", false).unwrap());
    // to samo id, ale inna sesja (np. po przywróceniu kopii)
    assert!(!t.update_tracked_session(id, a, n - 500, n + 9000, "", false).unwrap());
    assert_eq!(t.get_day_timeline(DAY).unwrap()[0].duration_sec, 20);
}

/// Podgląd surowych wierszy na potrzeby testów silnika sesji.
impl TestDb {
    pub(crate) fn tracked_rows(&self) -> Vec<(String, i64, i64)> {
        self.query("SELECT a.exe_name, s.start_ts, s.end_ts FROM sessions s JOIN apps a ON a.id = s.app_id ORDER BY s.start_ts, s.id",
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
    }
    pub(crate) fn tracked_visits(&self) -> Vec<i64> {
        self.query("SELECT COALESCE(visit_id, id) FROM sessions ORDER BY start_ts, id", |r| r.get(0))
    }
    pub(crate) fn titles_of_last_session(&self) -> Vec<(String, i64)> {
        self.query("SELECT title, seconds FROM title_usage WHERE session_id = (SELECT MAX(id) FROM sessions) ORDER BY seconds DESC",
            |r| Ok((r.get(0)?, r.get(1)?)))
    }
    fn query<T>(&self, sql: &str, f: impl FnMut(&rusqlite::Row) -> rusqlite::Result<T>) -> Vec<T> {
        let conn = self.db.conn.lock();
        let mut st = conn.prepare(sql).unwrap();
        let out = st.query_map([], f).unwrap().map(|r| r.unwrap()).collect();
        out
    }
}

#[test]
fn restore_replaces_data_and_keeps_safety_copy() {
    let t = TestDb::new();
    let settings = AppSettings {
        auto_backup_dir: t.path("kopie").to_string_lossy().into_owned(),
        ..Default::default()
    };
    let a = t.app("a.exe", "apps");
    let n = noon();
    t.insert_session(a, "", None, n, n + 60, false, false).unwrap();
    let backup = t.create_manual_backup(&settings).unwrap();
    t.insert_session(a, "", None, n + 100, n + 160, false, false).unwrap();

    let safety = t.restore_backup(&backup, &settings).unwrap();
    assert_eq!(t.tracked_rows().len(), 1);
    assert_eq!(rusqlite::Connection::open(safety).unwrap()
        .query_row("SELECT COUNT(*) FROM sessions", [], |r| r.get::<_, i64>(0)).unwrap(), 2);
}

#[test]
fn failed_restore_leaves_current_data_untouched() {
    let t = TestDb::new();
    let n = noon();
    let a = t.app("a.exe", "apps");
    t.insert_session(a, "", None, n, n + 60, false, false).unwrap();

    let junk = t.path("zla.db");
    std::fs::write(&junk, vec![7u8; 8192]).unwrap();
    let ok_dir = AppSettings { auto_backup_dir: t.path("k").to_string_lossy().into_owned(), ..Default::default() };
    assert!(t.restore_backup(&junk.to_string_lossy(), &ok_dir).is_err());

    // Kopii bezpieczeństwa nie da się zapisać: nie wolno zaczynać podmiany.
    let good = t.create_manual_backup(&ok_dir).unwrap();
    let blocked = t.path("plik");
    std::fs::write(&blocked, "x").unwrap();
    let bad_dir = AppSettings { auto_backup_dir: blocked.to_string_lossy().into_owned(), ..Default::default() };
    assert!(t.restore_backup(&good, &bad_dir).is_err());

    t.insert_session(a, "", None, n + 100, n + 160, false, false).unwrap();
    let on_disk = Connection::open(t.db_path()).unwrap();
    let count: i64 = on_disk.query_row("SELECT COUNT(*) FROM sessions", [], |r| r.get(0)).unwrap();
    assert_eq!(count, 2);
}

#[test]
fn hiding_titles_erases_saved_ones() {
    let t = TestDb::new();
    let (a, b) = (t.app("a.exe", "apps"), t.app("b.exe", "apps"));
    let n = noon();
    let s = t.insert_session(a, "Tajne", None, n, n + 60, false, false).unwrap();
    t.insert_session(b, "Jawne", None, n + 60, n + 120, false, false).unwrap();
    t.save_title_usage(s, &[("Tajne".into(), 60)]).unwrap();

    t.set_titles_hidden(a, true).unwrap();
    assert!(t.titles_hidden(a) && !t.titles_hidden(b));
    assert!(t.titles_of_last_session().is_empty());
    let titles: Vec<String> = t.query("SELECT window_title FROM sessions ORDER BY id", |r| r.get(0));
    assert_eq!(titles, vec!["", "Jawne"]);
}

#[test]
fn retention_deletes_only_old_sessions() {
    let t = TestDb::new();
    let a = t.app("a.exe", "apps");
    let now = noon();
    let old = t.insert_session(a, "", None, now - 40 * 86400, now - 40 * 86400 + 60, false, false).unwrap();
    t.save_title_usage(old, &[("x".into(), 60)]).unwrap();
    t.insert_session(a, "", None, now - 60, now, false, false).unwrap();

    assert_eq!(t.delete_older_than(0, now).unwrap(), 0);
    assert_eq!(t.count_older_than(30, now).unwrap(), 1);
    assert_eq!(t.delete_older_than(30, now).unwrap(), 1);
    assert_eq!(t.tracked_rows().len(), 1);
    assert_eq!(t.query("SELECT COUNT(*) FROM title_usage", |r| r.get::<_, i64>(0)), vec![0]);
}

#[test]
fn away_period_is_answered_once() {
    let t = TestDb::new();
    let n = noon();
    let cat = t.get_category_id_by_slug("productivity");
    let id = t.add_away_period(n, n + 1800).unwrap();
    let other = t.add_away_period(n + 5000, n + 6000).unwrap();
    assert_eq!(t.list_pending_away(n + 6000).unwrap().len(), 2);

    t.resolve_away(id, Some(("Spotkanie", cat))).unwrap();
    t.resolve_away(other, None).unwrap();
    assert!(t.resolve_away(id, Some(("Spotkanie", cat))).is_err());
    assert!(t.list_pending_away(n + 6000).unwrap().is_empty());

    let ov = t.get_dashboard_overview(DAY, DAY).unwrap();
    assert_eq!((ov.total_seconds, ov.productivity_seconds), (1800, 1800));
}

#[test]
fn app_limit_counts_only_that_app() {
    let t = TestDb::new();
    let (g, other) = (t.app("gra.exe", "games-other"), t.app("inna.exe", "games-other"));
    let start = date_range_to_timestamps(Local::now().date_naive(), Local::now().date_naive()).0;
    t.insert_session(g, "", None, start, start + 3700, false, false).unwrap();
    t.insert_session(other, "", None, start + 3700, start + 7000, false, false).unwrap();
    t.upsert_goal(None, "app", "exe:gra.exe", "Gra", "max_daily", 60, true, true).unwrap();
    let goals = t.list_goals_with_progress().unwrap();
    let goal = goals.iter().find(|x| x.target_type == "app").unwrap();
    assert_eq!((goal.today_seconds, goal.status.as_str()), (3700, "exceeded"));
}
