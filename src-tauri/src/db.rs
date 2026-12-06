use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone, Timelike};
use parking_lot::Mutex;
use rusqlite::{params, Connection, OptionalExtension};

use crate::models::*;

pub struct Database {
    conn: Mutex<Connection>,
    db_path: PathBuf,
}

impl Database {
    pub fn open(db_path: PathBuf) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Nie udało się utworzyć katalogu bazy: {e}"))?;
        }
        let conn = Connection::open(&db_path)
            .map_err(|e| format!("Nie udało się otworzyć SQLite: {e}"))?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )
        .map_err(|e| format!("Błąd PRAGMA SQLite: {e}"))?;

        let db = Self {
            conn: Mutex::new(conn),
            db_path,
        };
        db.migrate()?;
        db.seed_defaults()?;
        Ok(db)
    }

    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    fn migrate(&self) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS categories (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                slug TEXT NOT NULL UNIQUE,
                name TEXT NOT NULL,
                group_type TEXT NOT NULL DEFAULT 'other',
                color TEXT NOT NULL DEFAULT '#64748b',
                icon TEXT NOT NULL DEFAULT 'layers',
                sort_order INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS apps (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                app_key TEXT NOT NULL UNIQUE,
                display_name TEXT NOT NULL,
                exe_name TEXT NOT NULL,
                exe_path TEXT,
                source TEXT NOT NULL DEFAULT 'desktop',
                external_id TEXT,
                icon_file TEXT,
                cover_file TEXT,
                category_id INTEGER NOT NULL REFERENCES categories(id),
                is_ignored INTEGER NOT NULL DEFAULT 0,
                first_seen_ts INTEGER NOT NULL,
                last_seen_ts INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                app_id INTEGER NOT NULL REFERENCES apps(id) ON DELETE CASCADE,
                window_title TEXT NOT NULL DEFAULT '',
                sub_context TEXT,
                start_ts INTEGER NOT NULL,
                end_ts INTEGER NOT NULL,
                duration_sec INTEGER NOT NULL,
                is_afk INTEGER NOT NULL DEFAULT 0,
                is_fullscreen INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_sessions_start_ts ON sessions(start_ts);
            CREATE INDEX IF NOT EXISTS idx_sessions_end_ts ON sessions(end_ts);
            CREATE INDEX IF NOT EXISTS idx_sessions_app_start ON sessions(app_id, start_ts);

            CREATE TABLE IF NOT EXISTS category_rules (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                match_type TEXT NOT NULL,
                pattern TEXT NOT NULL,
                category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
                override_display_name TEXT,
                priority INTEGER NOT NULL DEFAULT 50,
                enabled INTEGER NOT NULL DEFAULT 1
            );

            CREATE TABLE IF NOT EXISTS kanban_columns (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                color TEXT NOT NULL DEFAULT '#4C8BF5',
                position INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS kanban_cards (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                column_id INTEGER NOT NULL REFERENCES kanban_columns(id) ON DELETE CASCADE,
                title TEXT NOT NULL,
                description TEXT NOT NULL DEFAULT '',
                priority TEXT NOT NULL DEFAULT 'medium',
                labels_json TEXT NOT NULL DEFAULT '[]',
                due_date TEXT,
                position INTEGER NOT NULL DEFAULT 0,
                archived INTEGER NOT NULL DEFAULT 0,
                created_ts INTEGER NOT NULL,
                updated_ts INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS kanban_subtasks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                card_id INTEGER NOT NULL REFERENCES kanban_cards(id) ON DELETE CASCADE,
                title TEXT NOT NULL,
                done INTEGER NOT NULL DEFAULT 0,
                position INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS reminders (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                key TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL,
                message TEXT NOT NULL,
                icon TEXT NOT NULL DEFAULT 'bell',
                interval_min INTEGER NOT NULL DEFAULT 45,
                enabled INTEGER NOT NULL DEFAULT 1,
                last_triggered_ts INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value_json TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS goals (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                target_type TEXT NOT NULL DEFAULT 'group',
                target_key TEXT NOT NULL,
                label TEXT NOT NULL,
                goal_kind TEXT NOT NULL DEFAULT 'min_daily',
                minutes_per_day INTEGER NOT NULL DEFAULT 60,
                enabled INTEGER NOT NULL DEFAULT 1,
                notify_on_reach INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS notification_reads (
                id TEXT PRIMARY KEY,
                read_ts INTEGER NOT NULL
            );
            ",
        )
        .map_err(|e| format!("Błąd migracji SQLite: {e}"))?;

        // Idempotent schema upgrades for existing databases
        let _ = conn.execute(
            "ALTER TABLE sessions ADD COLUMN is_background INTEGER NOT NULL DEFAULT 0",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE kanban_cards ADD COLUMN tracked_seconds INTEGER NOT NULL DEFAULT 0",
            [],
        );

        Ok(())
    }

    fn seed_defaults(&self) -> Result<(), String> {
        let conn = self.conn.lock();

        // 1. Default categories
        let cat_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM categories", [], |r| r.get(0))
            .unwrap_or(0);

        if cat_count == 0 {
            let defaults = [
                ("games-steam", "Gry — Steam", "gaming", "#3b82f6", "gamepad-2", 10),
                ("games-epic", "Gry — Epic", "gaming", "#a855f7", "gamepad-2", 11),
                ("games-riot", "Gry — Riot", "gaming", "#ef4444", "swords", 12),
                ("games-other", "Gry — Inne", "gaming", "#ec4899", "joystick", 13),
                ("productivity", "Produktywność & Tworzenie", "productivity", "#10b981", "code-2", 20),
                ("apps", "Aplikacje & Komunikacja", "apps", "#06b6d4", "app-window", 30),
                ("entertainment", "Rozrywka & Wideo", "entertainment", "#f59e0b", "play-circle", 40),
                ("other", "System & Inne", "other", "#64748b", "layers", 90),
            ];
            for (slug, name, gtype, color, icon, sort) in defaults {
                conn.execute(
                    "INSERT INTO categories (slug, name, group_type, color, icon, sort_order) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![slug, name, gtype, color, icon, sort],
                )
                .map_err(|e| e.to_string())?;
            }
        }

        // Helper to resolve category id by slug
        let cat_id = |slug: &str| -> i64 {
            conn.query_row(
                "SELECT id FROM categories WHERE slug = ?1",
                params![slug],
                |r| r.get(0),
            )
            .unwrap_or(1)
        };

        // 2. Default classification rules
        let rule_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM category_rules", [], |r| r.get(0))
            .unwrap_or(0);

        if rule_count == 0 {
            let prod = cat_id("productivity");
            let apps = cat_id("apps");
            let ent = cat_id("entertainment");
            let g_riot = cat_id("games-riot");
            let g_other = cat_id("games-other");

            let rules: Vec<(&str, &str, i64, Option<&str>, i64)> = vec![
                // Productivity & Creation
                ("exe", "robloxstudiobeta.exe", prod, Some("Roblox Studio"), 95),
                ("exe", "blender.exe", prod, Some("Blender"), 95),
                ("exe", "claude.exe", prod, Some("Claude"), 95),
                ("exe", "antigravity.exe", prod, Some("Antigravity"), 95),
                ("title_contains", "antigravity", prod, Some("Antigravity"), 88),
                ("exe", "code.exe", prod, Some("VS Code"), 95),
                ("exe", "cursor.exe", prod, Some("Cursor"), 95),
                ("exe", "devenv.exe", prod, Some("Visual Studio"), 95),
                ("exe", "figma.exe", prod, Some("Figma"), 95),
                ("exe", "unity.exe", prod, Some("Unity"), 95),
                ("exe", "unrealeditor.exe", prod, Some("Unreal Engine"), 95),
                ("exe", "windowsterminal.exe", prod, Some("Windows Terminal"), 90),
                ("exe", "obsidian.exe", prod, Some("Obsidian"), 90),
                ("exe", "notion.exe", prod, Some("Notion"), 90),
                ("exe", "photoshop.exe", prod, Some("Adobe Photoshop"), 92),
                ("exe", "afterfx.exe", prod, Some("After Effects"), 92),
                ("exe", "premiere pro.exe", prod, Some("Premiere Pro"), 92),
                ("exe", "resolve.exe", prod, Some("DaVinci Resolve"), 92),
                // Web productivity
                ("title_contains", "claude", prod, None, 80),
                ("title_contains", "chatgpt", prod, None, 80),
                ("title_contains", "github", prod, None, 80),
                ("title_contains", "stack overflow", prod, None, 75),
                ("title_contains", "figma", prod, None, 80),
                ("title_contains", "localhost", prod, None, 72),
                // Apps & Communication
                ("exe", "discord.exe", apps, Some("Discord"), 95),
                ("exe", "spotify.exe", apps, Some("Spotify"), 95),
                ("exe", "telegram.exe", apps, Some("Telegram"), 90),
                ("exe", "obs64.exe", apps, Some("OBS Studio"), 90),
                ("exe", "chrome.exe", apps, Some("Google Chrome"), 40),
                ("exe", "msedge.exe", apps, Some("Microsoft Edge"), 40),
                ("exe", "brave.exe", apps, Some("Brave"), 40),
                ("exe", "firefox.exe", apps, Some("Firefox"), 40),
                ("exe", "opera.exe", apps, Some("Opera"), 40),
                ("exe", "zen.exe", apps, Some("Zen Browser"), 40),
                ("exe", "vivaldi.exe", apps, Some("Vivaldi"), 40),
                // Entertainment & Video
                ("title_contains", "youtube", ent, None, 82),
                ("title_contains", "twitch", ent, None, 82),
                ("title_contains", "netflix", ent, None, 82),
                ("title_contains", "kick", ent, None, 80),
                ("exe", "vlc.exe", ent, Some("VLC Media Player"), 85),
                // Known games outside manifest matching
                ("exe", "valorant-win64-shipping.exe", g_riot, Some("VALORANT"), 98),
                ("exe", "league of legends.exe", g_riot, Some("League of Legends"), 98),
                ("exe", "leagueclientux.exe", g_riot, Some("League of Legends"), 96),
                ("exe", "robloxplayerbeta.exe", g_other, Some("Roblox"), 96),
                ("exe", "javaw.exe", g_other, Some("Minecraft"), 70),
                ("exe", "minecraft.windows.exe", g_other, Some("Minecraft"), 95),
            ];

            for (mtype, pat, cid, ov, prio) in rules {
                conn.execute(
                    "INSERT INTO category_rules (match_type, pattern, category_id, override_display_name, priority, enabled) VALUES (?1, ?2, ?3, ?4, ?5, 1)",
                    params![mtype, pat, cid, ov, prio],
                )
                .map_err(|e| e.to_string())?;
            }
        }

        // 3. Default Kanban columns (Trello-style)
        let col_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM kanban_columns", [], |r| r.get(0))
            .unwrap_or(0);
        if col_count == 0 {
            let cols = [
                ("Do zrobienia", "#4C8BF5", 0),
                ("W trakcie", "#f59e0b", 1),
                ("Gotowe", "#10b981", 2),
            ];
            for (title, color, pos) in cols {
                conn.execute(
                    "INSERT INTO kanban_columns (title, color, position) VALUES (?1, ?2, ?3)",
                    params![title, color, pos],
                )
                .map_err(|e| e.to_string())?;
            }
        }

        // 4. Default Wellness Reminders
        let rem_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM reminders", [], |r| r.get(0))
            .unwrap_or(0);
        if rem_count == 0 {
            let rems = [
                ("water", "Napij się wody", "Mała przerwa na kilka łyków wody — mózg podziękuje!", "droplets", 45, 1),
                ("eyes", "Przerwa dla oczu (20-20-20)", "Spójrz przez 20 sekund na obiekt oddalony o min. 6 metrów.", "eye", 20, 1),
                ("stretch", "Wstań i się rozciągnij", "2 minuty ruchu dla pleców, karku i nadgarstków.", "activity", 60, 1),
            ];
            for (key, title, msg, icon, interval, enabled) in rems {
                conn.execute(
                    "INSERT INTO reminders (key, title, message, icon, interval_min, enabled, last_triggered_ts) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)",
                    params![key, title, msg, icon, interval, enabled],
                )
                .map_err(|e| e.to_string())?;
            }
        }

        // 5. Default Settings
        let settings_exists: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM settings WHERE key = 'app_settings')",
                [],
                |r| r.get(0),
            )
            .unwrap_or(false);
        if !settings_exists {
            let json = serde_json::to_string(&AppSettings::default()).unwrap();
            conn.execute(
                "INSERT INTO settings (key, value_json) VALUES ('app_settings', ?1)",
                params![json],
            )
            .map_err(|e| e.to_string())?;
        }

        // 6. Default Daily Goals & Limits
        let goal_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM goals", [], |r| r.get(0))
            .unwrap_or(0);
        if goal_count == 0 {
            let defaults = [
                ("group", "productivity", "Produktywność dziennie", "min_daily", 120i64, 1i64, 0i64),
                ("group", "entertainment", "Limit rozrywki", "max_daily", 180i64, 1i64, 1i64),
            ];
            for (ttype, tkey, label, kind, mins, en, notify) in defaults {
                conn.execute(
                    "INSERT INTO goals (target_type, target_key, label, goal_kind, minutes_per_day, enabled, notify_on_reach) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![ttype, tkey, label, kind, mins, en, notify],
                )
                .map_err(|e| e.to_string())?;
            }
        }

        Ok(())
    }

    // ==================== SETTINGS ====================

    pub fn get_settings(&self) -> AppSettings {
        let conn = self.conn.lock();
        let raw: Option<String> = conn
            .query_row(
                "SELECT value_json FROM settings WHERE key = 'app_settings'",
                [],
                |r| r.get(0),
            )
            .optional()
            .unwrap_or(None);
        raw.and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), String> {
        let conn = self.conn.lock();
        let json = serde_json::to_string(settings).map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO settings (key, value_json) VALUES ('app_settings', ?1)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
            params![json],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    // ==================== CATEGORIES & RULES ====================

    pub fn list_categories(&self) -> Result<Vec<Category>, String> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare("SELECT id, slug, name, group_type, color, icon, sort_order FROM categories ORDER BY sort_order ASC, id ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(Category {
                    id: r.get(0)?,
                    slug: r.get(1)?,
                    name: r.get(2)?,
                    group_type: r.get(3)?,
                    color: r.get(4)?,
                    icon: r.get(5)?,
                    sort_order: r.get(6)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn get_category_id_by_slug(&self, slug: &str) -> i64 {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT id FROM categories WHERE slug = ?1",
            params![slug],
            |r| r.get(0),
        )
        .unwrap_or_else(|_| {
            conn.query_row("SELECT id FROM categories ORDER BY id ASC LIMIT 1", [], |r| r.get(0))
                .unwrap_or(1)
        })
    }

    pub fn create_category(
        &self,
        name: &str,
        group_type: &str,
        color: &str,
        icon: &str,
    ) -> Result<Category, String> {
        let conn = self.conn.lock();
        let slug_base: String = name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let slug = format!("custom-{}-{}", slug_base.trim_matches('-'), chrono::Utc::now().timestamp());
        let max_order: i64 = conn
            .query_row("SELECT COALESCE(MAX(sort_order), 50) FROM categories", [], |r| r.get(0))
            .unwrap_or(50);
        conn.execute(
            "INSERT INTO categories (slug, name, group_type, color, icon, sort_order) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![slug, name, group_type, color, icon, max_order + 1],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        Ok(Category {
            id,
            slug,
            name: name.to_string(),
            group_type: group_type.to_string(),
            color: color.to_string(),
            icon: icon.to_string(),
            sort_order: max_order + 1,
        })
    }

    pub fn list_rules(&self) -> Result<Vec<CategoryRule>, String> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare("SELECT id, match_type, pattern, category_id, override_display_name, priority, enabled FROM category_rules ORDER BY priority DESC, id ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(CategoryRule {
                    id: r.get(0)?,
                    match_type: r.get(1)?,
                    pattern: r.get(2)?,
                    category_id: r.get(3)?,
                    override_display_name: r.get(4)?,
                    priority: r.get(5)?,
                    enabled: r.get::<_, i64>(6)? != 0,
                    present_on_pc: false,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn upsert_rule(
        &self,
        id: Option<i64>,
        match_type: &str,
        pattern: &str,
        category_id: i64,
        override_display_name: Option<String>,
        priority: i64,
        enabled: bool,
    ) -> Result<i64, String> {
        let conn = self.conn.lock();
        if let Some(rule_id) = id {
            conn.execute(
                "UPDATE category_rules SET match_type=?1, pattern=?2, category_id=?3, override_display_name=?4, priority=?5, enabled=?6 WHERE id=?7",
                params![match_type, pattern, category_id, override_display_name, priority, enabled as i64, rule_id],
            )
            .map_err(|e| e.to_string())?;
            Ok(rule_id)
        } else {
            conn.execute(
                "INSERT INTO category_rules (match_type, pattern, category_id, override_display_name, priority, enabled) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![match_type, pattern, category_id, override_display_name, priority, enabled as i64],
            )
            .map_err(|e| e.to_string())?;
            Ok(conn.last_insert_rowid())
        }
    }

    pub fn delete_rule(&self, id: i64) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM category_rules WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    // ==================== APPS & SESSIONS (TRACKER WRITES) ====================

    #[allow(clippy::too_many_arguments)]
    pub fn ensure_app(
        &self,
        app_key: &str,
        display_name: &str,
        exe_name: &str,
        exe_path: Option<&str>,
        source: &str,
        external_id: Option<&str>,
        icon_file: Option<&str>,
        cover_file: Option<&str>,
        default_category_id: i64,
        now_ts: i64,
    ) -> Result<(i64, i64, String, String), String> {
        let conn = self.conn.lock();
        let existing: Option<(i64, i64, String, Option<String>, Option<String>)> = conn
            .query_row(
                "SELECT id, category_id, display_name, icon_file, cover_file FROM apps WHERE app_key = ?1",
                params![app_key],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        if let Some((id, cat_id, cur_name, cur_icon, cur_cover)) = existing {
            let new_icon = cur_icon.or_else(|| icon_file.map(|s| s.to_string()));
            let new_cover = cur_cover.or_else(|| cover_file.map(|s| s.to_string()));
            conn.execute(
                "UPDATE apps SET last_seen_ts = ?1, icon_file = COALESCE(icon_file, ?2), cover_file = COALESCE(cover_file, ?3), exe_path = COALESCE(exe_path, ?4) WHERE id = ?5",
                params![now_ts, new_icon, new_cover, exe_path, id],
            )
            .map_err(|e| e.to_string())?;
            let (cat_name, cat_color): (String, String) = conn
                .query_row(
                    "SELECT name, color FROM categories WHERE id = ?1",
                    params![cat_id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .unwrap_or_else(|_| ("Inne".to_string(), "#64748b".to_string()));
            return Ok((id, cat_id, cur_name, format!("{cat_name}|{cat_color}")));
        }

        conn.execute(
            "INSERT INTO apps (app_key, display_name, exe_name, exe_path, source, external_id, icon_file, cover_file, category_id, is_ignored, first_seen_ts, last_seen_ts)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0, ?10, ?10)",
            params![
                app_key,
                display_name,
                exe_name,
                exe_path,
                source,
                external_id,
                icon_file,
                cover_file,
                default_category_id,
                now_ts
            ],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        let (cat_name, cat_color): (String, String) = conn
            .query_row(
                "SELECT name, color FROM categories WHERE id = ?1",
                params![default_category_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap_or_else(|_| ("Inne".to_string(), "#64748b".to_string()));

        Ok((
            id,
            default_category_id,
            display_name.to_string(),
            format!("{cat_name}|{cat_color}"),
        ))
    }

    pub fn insert_session(
        &self,
        app_id: i64,
        window_title: &str,
        sub_context: Option<&str>,
        start_ts: i64,
        end_ts: i64,
        is_afk: bool,
        is_fullscreen: bool,
    ) -> Result<i64, String> {
        let duration = (end_ts - start_ts).max(1);
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO sessions (app_id, window_title, sub_context, start_ts, end_ts, duration_sec, is_afk, is_fullscreen)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                app_id,
                window_title,
                sub_context,
                start_ts,
                end_ts,
                duration,
                is_afk as i64,
                is_fullscreen as i64
            ],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        conn.execute(
            "UPDATE apps SET last_seen_ts = MAX(last_seen_ts, ?1) WHERE id = ?2",
            params![end_ts, app_id],
        )
        .ok();
        Ok(id)
    }

    pub fn update_session_end(
        &self,
        session_id: i64,
        app_id: i64,
        end_ts: i64,
        window_title: &str,
        is_fullscreen: bool,
    ) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE sessions SET end_ts = ?1, duration_sec = MAX(1, ?1 - start_ts), window_title = ?2, is_fullscreen = ?3 WHERE id = ?4",
            params![end_ts, window_title, is_fullscreen as i64, session_id],
        )
        .map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE apps SET last_seen_ts = MAX(last_seen_ts, ?1) WHERE id = ?2",
            params![end_ts, app_id],
        )
        .ok();
        Ok(())
    }

    pub fn set_app_category(&self, app_id: i64, category_id: i64) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE apps SET category_id = ?1 WHERE id = ?2",
            params![category_id, app_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn rename_app(&self, app_id: i64, new_name: &str) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE apps SET display_name = ?1 WHERE id = ?2",
            params![new_name.trim(), app_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn is_app_key_ignored(&self, app_key: &str, exe_name: &str) -> bool {
        let exe_lo = exe_name.to_lowercase();
        let exe_key = format!("exe:{exe_lo}");
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT EXISTS(
                SELECT 1 FROM apps
                WHERE is_ignored = 1 AND (app_key = ?1 OR app_key = ?2 OR LOWER(exe_name) = ?3)
            )",
            params![app_key, exe_key, exe_lo],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0)
            != 0
    }

    pub fn set_app_ignored(&self, app_id: i64, ignored: bool) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE apps SET is_ignored = ?1 WHERE id = ?2",
            params![ignored as i64, app_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn ignore_exe_by_name(&self, raw_exe: &str) -> Result<IgnoredAppItem, String> {
        let trimmed = raw_exe.trim();
        if trimmed.is_empty() {
            return Err("Podaj nazwę procesu (np. rainmeter.exe)".into());
        }
        let exe_name = if trimmed.to_lowercase().ends_with(".exe") {
            trimmed.to_string()
        } else {
            format!("{trimmed}.exe")
        };
        let exe_lo = exe_name.to_lowercase();
        let app_key = format!("exe:{exe_lo}");
        let now_ts = chrono::Utc::now().timestamp();
        let other_cat = self.get_category_id_by_slug("other");

        let conn = self.conn.lock();
        let existing: Option<(i64, String, String, String, Option<String>)> = conn
            .query_row(
                "SELECT id, app_key, display_name, source, icon_file FROM apps WHERE app_key = ?1 OR LOWER(exe_name) = ?2 LIMIT 1",
                params![app_key, exe_lo],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        if let Some((id, key, name, src, icon)) = existing {
            conn.execute("UPDATE apps SET is_ignored = 1 WHERE id = ?1", params![id])
                .map_err(|e| e.to_string())?;
            return Ok(IgnoredAppItem {
                app_id: id,
                app_key: key,
                display_name: name,
                exe_name,
                source: src,
                icon_file: icon,
            });
        }

        let display = crate::classifier::prettify_exe_name(&exe_name);
        conn.execute(
            "INSERT INTO apps (app_key, display_name, exe_name, exe_path, source, external_id, icon_file, cover_file, category_id, is_ignored, first_seen_ts, last_seen_ts)
             VALUES (?1, ?2, ?3, NULL, 'desktop', NULL, NULL, NULL, ?4, 1, ?5, ?5)",
            params![app_key, display, exe_name, other_cat, now_ts],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        Ok(IgnoredAppItem {
            app_id: id,
            app_key,
            display_name: display,
            exe_name,
            source: "desktop".to_string(),
            icon_file: None,
        })
    }

    pub fn list_ignored_apps(&self) -> Result<Vec<IgnoredAppItem>, String> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare(
                "SELECT id, app_key, display_name, exe_name, source, icon_file
                 FROM apps WHERE is_ignored = 1 ORDER BY display_name ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(IgnoredAppItem {
                    app_id: r.get(0)?,
                    app_key: r.get(1)?,
                    display_name: r.get(2)?,
                    exe_name: r.get(3)?,
                    source: r.get(4)?,
                    icon_file: r.get(5)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn sync_discovered_games(&self, games: &[crate::games::DiscoveredGame]) -> Result<usize, String> {
        let now_ts = chrono::Utc::now().timestamp();
        let mut newly_added = 0usize;
        for g in games {
            let slug = match g.source.as_str() {
                "steam" => "games-steam",
                "epic" => "games-epic",
                "riot" => "games-riot",
                _ => "games-other",
            };
            let cat_id = self.get_category_id_by_slug(slug);
            let exe_name = g
                .exe_names_lower
                .first()
                .cloned()
                .unwrap_or_else(|| format!("{}.exe", g.display_name.to_lowercase().replace(' ', "_")));
            let conn = self.conn.lock();
            let exists: Option<i64> = conn
                .query_row(
                    "SELECT id FROM apps WHERE app_key = ?1",
                    params![g.app_key],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if let Some(id) = exists {
                if g.cover_file.is_some() {
                    conn.execute(
                        "UPDATE apps SET cover_file = COALESCE(cover_file, ?1) WHERE id = ?2",
                        params![g.cover_file, id],
                    )
                    .ok();
                }
            } else {
                conn.execute(
                    "INSERT INTO apps (app_key, display_name, exe_name, exe_path, source, external_id, icon_file, cover_file, category_id, is_ignored, first_seen_ts, last_seen_ts)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL, ?7, ?8, 0, ?9, 0)",
                    params![
                        g.app_key,
                        g.display_name,
                        exe_name,
                        if g.install_dir_lower.is_empty() { None } else { Some(&g.install_dir_lower) },
                        g.source,
                        g.external_id,
                        g.cover_file,
                        cat_id,
                        now_ts
                    ],
                )
                .map_err(|e| e.to_string())?;
                newly_added += 1;
            }
        }
        Ok(newly_added)
    }

    pub fn list_known_app_fingerprints(
        &self,
    ) -> (std::collections::HashSet<String>, Vec<String>, Vec<String>) {
        let conn = self.conn.lock();
        let mut exes = std::collections::HashSet::new();
        let mut names = Vec::new();
        let mut paths = Vec::new();
        if let Ok(mut stmt) =
            conn.prepare("SELECT LOWER(exe_name), LOWER(display_name), LOWER(COALESCE(exe_path, '')) FROM apps")
        {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            }) {
                for (e, n, p) in rows.flatten() {
                    if !e.is_empty() {
                        exes.insert(e);
                    }
                    if !n.is_empty() {
                        names.push(n);
                    }
                    if !p.is_empty() {
                        paths.push(p);
                    }
                }
            }
        }
        (exes, names, paths)
    }

    pub fn apply_rule_retroactively(
        &self,
        match_type: &str,
        pattern: &str,
        category_id: i64,
        override_display_name: Option<&str>,
    ) -> usize {
        let pat_lo = pattern.trim().to_lowercase();
        if pat_lo.is_empty() {
            return 0;
        }
        let conn = self.conn.lock();
        let mut matched_ids = Vec::new();
        if let Ok(mut stmt) = conn.prepare(
            "SELECT id, LOWER(exe_name), LOWER(COALESCE(exe_path, '')), LOWER(display_name), LOWER(source) FROM apps",
        ) {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            }) {
                for (id, exe, path, name, src) in rows.flatten() {
                    let hit = match match_type {
                        "exe" => exe == pat_lo,
                        "path" => path.contains(&pat_lo),
                        "title_contains" => name.contains(&pat_lo) || exe.contains(&pat_lo),
                        "title_regex" => regex::Regex::new(pattern)
                            .map(|re| re.is_match(&name))
                            .unwrap_or(false),
                        "source" => src == pat_lo,
                        _ => false,
                    };
                    if hit {
                        matched_ids.push(id);
                    }
                }
            }
        }
        for id in &matched_ids {
            conn.execute(
                "UPDATE apps SET category_id = ?1 WHERE id = ?2",
                params![category_id, id],
            )
            .ok();
            if let Some(ov) = override_display_name {
                if !ov.trim().is_empty() {
                    conn.execute(
                        "UPDATE apps SET display_name = ?1 WHERE id = ?2",
                        params![ov.trim(), id],
                    )
                    .ok();
                }
            }
        }
        matched_ids.len()
    }

    pub fn get_last_session_end_for_app(&self, app_id: i64) -> Option<i64> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT MAX(end_ts) FROM sessions WHERE app_id = ?1",
            params![app_id],
            |r| r.get::<_, Option<i64>>(0),
        )
        .ok()
        .flatten()
    }

    pub fn insert_background_session(
        &self,
        app_id: i64,
        window_title: &str,
        sub_context: Option<&str>,
        start_ts: i64,
        end_ts: i64,
    ) -> Result<i64, String> {
        let duration = (end_ts - start_ts).max(1);
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO sessions (app_id, window_title, sub_context, start_ts, end_ts, duration_sec, is_afk, is_fullscreen, is_background)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, 0, 1)",
            params![app_id, window_title, sub_context, start_ts, end_ts, duration],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        conn.execute(
            "UPDATE apps SET last_seen_ts = MAX(last_seen_ts, ?1) WHERE id = ?2",
            params![end_ts, app_id],
        )
        .ok();
        Ok(id)
    }

    pub fn get_today_total_seconds(&self) -> i64 {
        let today = Local::now().date_naive();
        let (start_ts, end_ts) = date_range_to_timestamps(today, today);
        let conn = self.conn.lock();
        let Ok(mut stmt) = conn.prepare(
            "SELECT s.start_ts, s.end_ts
             FROM sessions s
             JOIN apps a ON a.id = s.app_id
             WHERE s.is_afk = 0 AND a.is_ignored = 0 AND s.end_ts > ?1 AND s.start_ts < ?2",
        ) else {
            return 0;
        };
        let intervals: Vec<(i64, i64)> = stmt
            .query_map(params![start_ts, end_ts], |r| {
                let s = r.get::<_, i64>(0)?.max(start_ts);
                let e = r.get::<_, i64>(1)?.min(end_ts);
                Ok((s, e))
            })
            .ok()
            .map(|rows| rows.flatten().filter(|(s, e)| e > s).collect())
            .unwrap_or_default();
        merge_intervals_duration(intervals)
    }

    // ==================== ANALYTICS QUERIES ====================

    pub fn get_dashboard_overview(
        &self,
        start_date_str: &str,
        end_date_str: &str,
    ) -> Result<DashboardOverview, String> {
        let (start_date, end_date) = parse_date_bounds(start_date_str, end_date_str)?;
        let (start_ts, end_ts) = date_range_to_timestamps(start_date, end_date);

        let span_days = (end_date - start_date).num_days() + 1;
        let prev_end_date = start_date - Duration::days(1);
        let prev_start_date = prev_end_date - Duration::days(span_days - 1);
        let (prev_start_ts, prev_end_ts) = date_range_to_timestamps(prev_start_date, prev_end_date);

        let conn = self.conn.lock();

        // Previous period total & productivity (overlap-safe wall-clock union)
        let (previous_period_seconds, previous_productivity_seconds): (i64, i64) = {
            let mut pstmt = conn
                .prepare(
                    "SELECT s.start_ts, s.end_ts, c.group_type
                     FROM sessions s
                     JOIN apps a ON a.id = s.app_id
                     JOIN categories c ON c.id = a.category_id
                     WHERE s.is_afk = 0 AND a.is_ignored = 0 AND s.end_ts > ?1 AND s.start_ts < ?2",
                )
                .map_err(|e| e.to_string())?;
            let mut all_ivs: Vec<(i64, i64)> = Vec::new();
            let mut prod_ivs: Vec<(i64, i64)> = Vec::new();
            let rows = pstmt
                .query_map(params![prev_start_ts, prev_end_ts], |r| {
                    Ok((
                        r.get::<_, i64>(0)?.max(prev_start_ts),
                        r.get::<_, i64>(1)?.min(prev_end_ts),
                        r.get::<_, String>(2)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for item in rows.flatten() {
                if item.1 > item.0 {
                    all_ivs.push((item.0, item.1));
                    if item.2 == "productivity" {
                        prod_ivs.push((item.0, item.1));
                    }
                }
            }
            (
                merge_intervals_duration(all_ivs),
                merge_intervals_duration(prod_ivs),
            )
        };

        // Fetch all overlapping sessions for exact day splitting + category breakdown
        let mut stmt = conn
            .prepare(
                "SELECT s.start_ts, s.end_ts, c.id, c.slug, c.name, c.group_type, c.color, s.is_background
                 FROM sessions s
                 JOIN apps a ON a.id = s.app_id
                 JOIN categories c ON c.id = a.category_id
                 WHERE s.is_afk = 0 AND a.is_ignored = 0 AND s.end_ts > ?1 AND s.start_ts < ?2",
            )
            .map_err(|e| e.to_string())?;

        let mut raw_intervals: Vec<(i64, i64)> = Vec::new();
        let mut prod_intervals: Vec<(i64, i64)> = Vec::new();
        let mut deep_work_blocks: i64 = 0;
        let mut category_sum_seconds: i64 = 0;
        let mut longest_session_seconds: i64 = 0;
        let mut cat_totals: HashMap<i64, (String, String, String, String, i64)> = HashMap::new();
        let mut group_totals: HashMap<String, i64> = HashMap::new();
        let mut daily_map: BTreeMap<String, DailyPoint> = BTreeMap::new();

        // Pre-populate daily map if range <= 120 days so charts have smooth zero-filled days
        if span_days <= 120 {
            for offset in 0..span_days {
                let d = start_date + Duration::days(offset);
                let ds = d.format("%Y-%m-%d").to_string();
                daily_map.insert(
                    ds.clone(),
                    DailyPoint {
                        date: ds,
                        total_seconds: 0,
                        gaming_seconds: 0,
                        productivity_seconds: 0,
                        apps_seconds: 0,
                        entertainment_seconds: 0,
                        other_seconds: 0,
                    },
                );
            }
        }

        let rows = stmt
            .query_map(params![start_ts, end_ts], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, i64>(7).unwrap_or(0) != 0,
                ))
            })
            .map_err(|e| e.to_string())?;

        for row in rows {
            let (s_start, s_end, cid, slug, cname, gtype, ccolor, is_bg) = row.map_err(|e| e.to_string())?;
            let clamped_start = s_start.max(start_ts);
            let clamped_end = s_end.min(end_ts);
            if clamped_end <= clamped_start {
                continue;
            }
            let dur = clamped_end - clamped_start;
            raw_intervals.push((clamped_start, clamped_end));
            if gtype == "productivity" {
                prod_intervals.push((clamped_start, clamped_end));
                if !is_bg && dur >= 1500 {
                    deep_work_blocks += 1;
                }
            }
            category_sum_seconds += dur;
            if dur > longest_session_seconds {
                longest_session_seconds = dur;
            }

            cat_totals
                .entry(cid)
                .and_modify(|e| e.4 += dur)
                .or_insert((slug, cname, gtype.clone(), ccolor, dur));

            *group_totals.entry(gtype.clone()).or_insert(0) += dur;

            // Split across local days
            for (day_str, day_sec) in split_interval_by_local_day(clamped_start, clamped_end) {
                let entry = daily_map.entry(day_str.clone()).or_insert(DailyPoint {
                    date: day_str,
                    total_seconds: 0,
                    gaming_seconds: 0,
                    productivity_seconds: 0,
                    apps_seconds: 0,
                    entertainment_seconds: 0,
                    other_seconds: 0,
                });
                entry.total_seconds += day_sec;
                match gtype.as_str() {
                    "gaming" => entry.gaming_seconds += day_sec,
                    "productivity" => entry.productivity_seconds += day_sec,
                    "apps" => entry.apps_seconds += day_sec,
                    "entertainment" => entry.entertainment_seconds += day_sec,
                    _ => entry.other_seconds += day_sec,
                }
            }
        }

        let total_seconds = merge_intervals_duration(raw_intervals);
        let productivity_seconds = merge_intervals_duration(prod_intervals);
        let pct_denom = category_sum_seconds.max(1);

        let active_days = daily_map.values().filter(|d| d.total_seconds > 0).count() as i64;
        let daily_average_seconds = if active_days > 0 {
            total_seconds / active_days
        } else {
            0
        };

        let delta_percent = if previous_period_seconds > 0 {
            Some(((total_seconds - previous_period_seconds) as f64 / previous_period_seconds as f64) * 100.0)
        } else {
            None
        };

        let productivity_delta_percent = if previous_productivity_seconds > 0 {
            Some(
                ((productivity_seconds - previous_productivity_seconds) as f64
                    / previous_productivity_seconds as f64)
                    * 100.0,
            )
        } else {
            None
        };

        // Focus score (0-100): weighted share of productivity + deep work blocks bonus
        let focus_score: u8 = if total_seconds == 0 {
            0
        } else {
            let prod_ratio = (productivity_seconds as f64 / total_seconds.max(1) as f64).min(1.0);
            let apps_sec = *group_totals.get("apps").unwrap_or(&0);
            let apps_ratio = (apps_sec as f64 / category_sum_seconds.max(1) as f64).min(1.0);
            let deep_bonus = (deep_work_blocks as f64 * 6.0).min(24.0);
            let raw = (prod_ratio * 76.0) + (apps_ratio * 12.0) + deep_bonus;
            raw.round().clamp(0.0, 100.0) as u8
        };

        let mut by_category: Vec<CategoryBreakdown> = cat_totals
            .into_iter()
            .map(|(cid, (slug, name, group_type, color, seconds))| CategoryBreakdown {
                category_id: cid,
                slug,
                name,
                group_type,
                color,
                seconds,
                percentage: if category_sum_seconds > 0 {
                    (seconds as f64 / pct_denom as f64) * 100.0
                } else {
                    0.0
                },
            })
            .collect();
        by_category.sort_by(|a, b| b.seconds.cmp(&a.seconds));

        let (top_category_name, top_category_color, top_category_seconds) = by_category
            .first()
            .map(|c| (Some(c.name.clone()), Some(c.color.clone()), c.seconds))
            .unwrap_or((None, None, 0));

        let group_meta = [
            ("gaming", "Gry", "#3b82f6"),
            ("productivity", "Produktywność", "#10b981"),
            ("apps", "Aplikacje", "#06b6d4"),
            ("entertainment", "Rozrywka", "#f59e0b"),
            ("other", "Inne", "#64748b"),
        ];
        let mut by_group: Vec<GroupBreakdown> = group_meta
            .iter()
            .filter_map(|(k, label, color)| {
                let sec = *group_totals.get(*k).unwrap_or(&0);
                if sec > 0 {
                    Some(GroupBreakdown {
                        group_type: (*k).to_string(),
                        label: (*label).to_string(),
                        color: (*color).to_string(),
                        seconds: sec,
                        percentage: if category_sum_seconds > 0 {
                            (sec as f64 / pct_denom as f64) * 100.0
                        } else {
                            0.0
                        },
                    })
                } else {
                    None
                }
            })
            .collect();
        by_group.sort_by(|a, b| b.seconds.cmp(&a.seconds));

        drop(stmt);
        drop(conn);

        let top_apps: Vec<AppStatsRow> = self
            .get_apps_ranking(start_date_str, end_date_str, None, None, None)?
            .into_iter()
            .filter(|a| a.range_seconds > 0)
            .take(10)
            .collect();

        // Human-readable Polish insights
        let mut insights: Vec<String> = Vec::new();
        if let Some(pd) = productivity_delta_percent {
            if pd >= 5.0 {
                insights.push(format!(
                    "Produktywność wzrosła o {:.0}% względem poprzedniego okresu.",
                    pd
                ));
            } else if pd <= -5.0 {
                insights.push(format!(
                    "Produktywność spadła o {:.0}% względem poprzedniego okresu.",
                    pd.abs()
                ));
            } else {
                insights.push("Produktywność utrzymuje się na stabilnym poziomie.".into());
            }
        }
        if deep_work_blocks > 0 {
            let block_word = if deep_work_blocks == 1 {
                "blok głębokiej pracy"
            } else if deep_work_blocks < 5 {
                "bloki głębokiej pracy"
            } else {
                "bloków głębokiej pracy"
            };
            insights.push(format!(
                "Zaliczone {} {} (sesje produktywne >= 25 min).",
                deep_work_blocks, block_word
            ));
        }
        if let Some(first_app) = top_apps.first() {
            let share = if total_seconds > 0 {
                ((first_app.range_seconds as f64 / total_seconds as f64) * 100.0).min(100.0)
            } else {
                0.0
            };
            insights.push(format!(
                "Najwięcej czasu pochłonęło {} ({:.0}% całego okresu).",
                first_app.display_name, share
            ));
        }

        Ok(DashboardOverview {
            start_date: start_date.format("%Y-%m-%d").to_string(),
            end_date: end_date.format("%Y-%m-%d").to_string(),
            total_seconds,
            previous_period_seconds,
            delta_percent,
            active_days,
            daily_average_seconds,
            longest_session_seconds,
            top_category_name,
            top_category_color,
            top_category_seconds,
            by_category,
            by_group,
            daily_series: daily_map.into_values().collect(),
            top_apps,
            focus_score,
            productivity_seconds,
            previous_productivity_seconds,
            productivity_delta_percent,
            deep_work_blocks,
            insights,
        })
    }

    pub fn get_apps_ranking(
        &self,
        start_date_str: &str,
        end_date_str: &str,
        group_filter: Option<&str>,
        source_filter: Option<&str>,
        limit: Option<usize>,
    ) -> Result<Vec<AppStatsRow>, String> {
        let (start_date, end_date) = parse_date_bounds(start_date_str, end_date_str)?;
        let (start_ts, end_ts) = date_range_to_timestamps(start_date, end_date);
        let conn = self.conn.lock();

        let mut stmt = conn
            .prepare(
                "SELECT
                    a.id, a.app_key, a.display_name, a.exe_name, a.exe_path, a.source,
                    a.external_id, a.icon_file, a.cover_file,
                    c.id, c.name, c.color, c.group_type,
                    COALESCE(SUM(CASE WHEN s.is_afk = 0 AND s.end_ts > ?1 AND s.start_ts < ?2
                        THEN MIN(s.end_ts, ?2) - MAX(s.start_ts, ?1) ELSE 0 END), 0) AS range_sec,
                    COALESCE(SUM(CASE WHEN s.is_afk = 0 THEN s.duration_sec ELSE 0 END), 0) AS all_time_sec,
                    COALESCE(SUM(CASE WHEN s.is_afk = 0 AND s.end_ts > ?1 AND s.start_ts < ?2 THEN 1 ELSE 0 END), 0) AS sess_cnt,
                    COALESCE(MAX(CASE WHEN s.is_afk = 0 AND s.end_ts > ?1 AND s.start_ts < ?2
                        THEN MIN(s.end_ts, ?2) - MAX(s.start_ts, ?1) ELSE 0 END), 0) AS max_sess,
                    a.last_seen_ts
                 FROM apps a
                 JOIN categories c ON c.id = a.category_id
                 LEFT JOIN sessions s ON s.app_id = a.id
                 WHERE a.is_ignored = 0
                 GROUP BY a.id
                 HAVING range_sec > 0 OR all_time_sec > 0 OR a.source IN ('steam', 'epic', 'riot')
                 ORDER BY range_sec DESC, all_time_sec DESC, a.display_name ASC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map(params![start_ts, end_ts], |r| {
                let range_sec: i64 = r.get(13)?;
                let sess_cnt: i64 = r.get(15)?;
                Ok(AppStatsRow {
                    app_id: r.get(0)?,
                    app_key: r.get(1)?,
                    display_name: r.get(2)?,
                    exe_name: r.get(3)?,
                    exe_path: r.get(4)?,
                    source: r.get(5)?,
                    external_id: r.get(6)?,
                    icon_file: r.get(7)?,
                    cover_file: r.get(8)?,
                    category_id: r.get(9)?,
                    category_name: r.get(10)?,
                    category_color: r.get(11)?,
                    group_type: r.get(12)?,
                    range_seconds: range_sec,
                    all_time_seconds: r.get(14)?,
                    session_count: sess_cnt,
                    avg_session_seconds: if sess_cnt > 0 { range_sec / sess_cnt } else { 0 },
                    longest_session_seconds: r.get(16)?,
                    last_seen_ts: r.get(17)?,
                })
            })
            .map_err(|e| e.to_string())?;

        let mut list = Vec::new();
        for r in rows {
            let item = r.map_err(|e| e.to_string())?;
            if let Some(gf) = group_filter {
                if !gf.is_empty() && gf != "all" && item.group_type != gf {
                    continue;
                }
            }
            if let Some(sf) = source_filter {
                if !sf.is_empty() && sf != "all" && item.source != sf {
                    continue;
                }
            }
            list.push(item);
        }

        if let Some(lim) = limit {
            list.truncate(lim);
        }
        Ok(list)
    }

    pub fn get_day_timeline(&self, date_str: &str) -> Result<Vec<SessionItem>, String> {
        let day = NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
            .map_err(|e| format!("Błędna data {date_str}: {e}"))?;
        let (start_ts, end_ts) = date_range_to_timestamps(day, day);
        let conn = self.conn.lock();

        let mut stmt = conn
            .prepare(
                "SELECT s.id, a.id, a.app_key, a.display_name, a.exe_name, a.source,
                        a.icon_file, a.cover_file, c.id, c.name, c.color, c.group_type,
                        s.window_title, s.sub_context, s.start_ts, s.end_ts, s.is_fullscreen, s.is_background
                 FROM sessions s
                 JOIN apps a ON a.id = s.app_id
                 JOIN categories c ON c.id = a.category_id
                 WHERE s.is_afk = 0 AND a.is_ignored = 0 AND s.end_ts > ?1 AND s.start_ts < ?2
                 ORDER BY s.start_ts ASC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map(params![start_ts, end_ts], |r| {
                let raw_start: i64 = r.get(14)?;
                let raw_end: i64 = r.get(15)?;
                let cs = raw_start.max(start_ts);
                let ce = raw_end.min(end_ts);
                Ok(SessionItem {
                    id: r.get(0)?,
                    app_id: r.get(1)?,
                    app_key: r.get(2)?,
                    display_name: r.get(3)?,
                    exe_name: r.get(4)?,
                    source: r.get(5)?,
                    icon_file: r.get(6)?,
                    cover_file: r.get(7)?,
                    category_id: r.get(8)?,
                    category_name: r.get(9)?,
                    category_color: r.get(10)?,
                    group_type: r.get(11)?,
                    window_title: r.get(12)?,
                    sub_context: r.get(13)?,
                    start_ts: cs,
                    end_ts: ce,
                    duration_sec: (ce - cs).max(1),
                    is_fullscreen: r.get::<_, i64>(16)? != 0,
                    is_background: r.get::<_, i64>(17).unwrap_or(0) != 0,
                })
            })
            .map_err(|e| e.to_string())?;

        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn get_heatmap(
        &self,
        year: Option<i32>,
        category_id: Option<i64>,
        app_id: Option<i64>,
    ) -> Result<Vec<HeatmapDay>, String> {
        let today = Local::now().date_naive();
        let (start_date, end_date) = if let Some(y) = year {
            let s = NaiveDate::from_ymd_opt(y, 1, 1).unwrap_or(today);
            let e = NaiveDate::from_ymd_opt(y, 12, 31).unwrap_or(today);
            (s, e)
        } else {
            (today - Duration::days(364), today)
        };
        let (start_ts, end_ts) = date_range_to_timestamps(start_date, end_date);
        let conn = self.conn.lock();

        let mut stmt = conn
            .prepare(
                "SELECT s.start_ts, s.end_ts, a.category_id, a.id
                 FROM sessions s
                 JOIN apps a ON a.id = s.app_id
                 WHERE s.is_afk = 0 AND a.is_ignored = 0 AND s.end_ts > ?1 AND s.start_ts < ?2",
            )
            .map_err(|e| e.to_string())?;

        let mut day_sec: HashMap<String, i64> = HashMap::new();
        let rows = stmt
            .query_map(params![start_ts, end_ts], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        for row in rows {
            let (s_start, s_end, cid, aid) = row.map_err(|e| e.to_string())?;
            if let Some(fc) = category_id {
                if cid != fc {
                    continue;
                }
            }
            if let Some(fa) = app_id {
                if aid != fa {
                    continue;
                }
            }
            let cs = s_start.max(start_ts);
            let ce = s_end.min(end_ts);
            if ce <= cs {
                continue;
            }
            for (d_str, sec) in split_interval_by_local_day(cs, ce) {
                *day_sec.entry(d_str).or_insert(0) += sec;
            }
        }

        let max_sec = day_sec.values().copied().max().unwrap_or(0).max(1);
        let span = (end_date - start_date).num_days() + 1;
        let mut out = Vec::with_capacity(span as usize);
        for offset in 0..span {
            let d = start_date + Duration::days(offset);
            let ds = d.format("%Y-%m-%d").to_string();
            let sec = *day_sec.get(&ds).unwrap_or(&0);
            let level = if sec == 0 {
                0
            } else {
                let ratio = sec as f64 / max_sec as f64;
                if ratio < 0.25 {
                    1
                } else if ratio < 0.50 {
                    2
                } else if ratio < 0.75 {
                    3
                } else {
                    4
                }
            };
            out.push(HeatmapDay {
                date: ds,
                seconds: sec,
                level,
            });
        }
        Ok(out)
    }

    pub fn get_time_of_day_analytics(
        &self,
        start_date_str: &str,
        end_date_str: &str,
        category_id: Option<i64>,
        app_id: Option<i64>,
    ) -> Result<TimeOfDayAnalytics, String> {
        let (start_date, end_date) = parse_date_bounds(start_date_str, end_date_str)?;
        let (start_ts, end_ts) = date_range_to_timestamps(start_date, end_date);
        let conn = self.conn.lock();

        let mut stmt = conn
            .prepare(
                "SELECT s.start_ts, s.end_ts, a.category_id, a.id
                 FROM sessions s
                 JOIN apps a ON a.id = s.app_id
                 WHERE s.is_afk = 0 AND a.is_ignored = 0 AND s.end_ts > ?1 AND s.start_ts < ?2",
            )
            .map_err(|e| e.to_string())?;

        let mut hour_sec = [0i64; 24];
        let mut hour_sessions = [0i64; 24];
        let mut weekday_sec = [0i64; 7];
        let mut active_dates: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut weekday_dates: [std::collections::HashSet<String>; 7] = Default::default();
        let mut total_seconds: i64 = 0;

        let rows = stmt
            .query_map(params![start_ts, end_ts], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        for row in rows {
            let (s_start, s_end, cid, aid) = row.map_err(|e| e.to_string())?;
            if let Some(fc) = category_id {
                if cid != fc {
                    continue;
                }
            }
            if let Some(fa) = app_id {
                if aid != fa {
                    continue;
                }
            }
            let cs = s_start.max(start_ts);
            let ce = s_end.min(end_ts);
            if ce <= cs {
                continue;
            }
            total_seconds += ce - cs;

            let mut touched_hours = [false; 24];
            for (dt_date, hour, weekday_idx, sec) in split_interval_by_local_hour(cs, ce) {
                hour_sec[hour as usize] += sec;
                touched_hours[hour as usize] = true;
                weekday_sec[weekday_idx] += sec;
                active_dates.insert(dt_date.clone());
                weekday_dates[weekday_idx].insert(dt_date);
            }
            for h in 0..24 {
                if touched_hours[h] {
                    hour_sessions[h] += 1;
                }
            }
        }

        let active_day_count = (active_dates.len() as i64).max(1);
        let hourly: Vec<HourlyBucket> = (0..24)
            .map(|h| HourlyBucket {
                hour: h as u32,
                label: format!("{:02}:00", h),
                total_seconds: hour_sec[h],
                avg_seconds_per_day: hour_sec[h] / active_day_count,
                session_count: hour_sessions[h],
            })
            .collect();

        let night_sec: i64 = hour_sec[0..6].iter().sum();
        let morning_sec: i64 = hour_sec[6..12].iter().sum();
        let afternoon_sec: i64 = hour_sec[12..18].iter().sum();
        let evening_sec: i64 = hour_sec[18..24].iter().sum();

        let pct = |s: i64| -> f64 {
            if total_seconds > 0 {
                (s as f64 / total_seconds as f64) * 100.0
            } else {
                0.0
            }
        };

        let periods = vec![
            DayPeriodBucket {
                key: "morning".into(),
                label: "Poranek".into(),
                range_label: "06:00–12:00".into(),
                seconds: morning_sec,
                percentage: pct(morning_sec),
            },
            DayPeriodBucket {
                key: "afternoon".into(),
                label: "Popołudnie".into(),
                range_label: "12:00–18:00".into(),
                seconds: afternoon_sec,
                percentage: pct(afternoon_sec),
            },
            DayPeriodBucket {
                key: "evening".into(),
                label: "Wieczór".into(),
                range_label: "18:00–00:00".into(),
                seconds: evening_sec,
                percentage: pct(evening_sec),
            },
            DayPeriodBucket {
                key: "night".into(),
                label: "Noc".into(),
                range_label: "00:00–06:00".into(),
                seconds: night_sec,
                percentage: pct(night_sec),
            },
        ];

        let wd_labels = ["Pon", "Wt", "Śr", "Czw", "Pt", "Sob", "Ndz"];
        let weekdays: Vec<WeekdayBucket> = (0..7)
            .map(|i| {
                let dcnt = (weekday_dates[i].len() as i64).max(1);
                WeekdayBucket {
                    weekday: i as u32,
                    label: wd_labels[i].to_string(),
                    total_seconds: weekday_sec[i],
                    avg_seconds: weekday_sec[i] / dcnt,
                }
            })
            .collect();

        let peak_hour = if total_seconds > 0 {
            (0..24).max_by_key(|&h| hour_sec[h]).map(|h| h as u32)
        } else {
            None
        };
        let quietest_hour = if total_seconds > 0 {
            (0..24)
                .filter(|&h| hour_sec[h] > 0)
                .min_by_key(|&h| hour_sec[h])
                .map(|h| h as u32)
        } else {
            None
        };
        let most_active_weekday = if total_seconds > 0 {
            (0..7)
                .max_by_key(|&i| weekday_sec[i])
                .map(|i| wd_labels[i].to_string())
        } else {
            None
        };
        let least_active_weekday = if total_seconds > 0 {
            (0..7)
                .filter(|&i| weekday_sec[i] > 0)
                .min_by_key(|&i| weekday_sec[i])
                .map(|i| wd_labels[i].to_string())
        } else {
            None
        };

        Ok(TimeOfDayAnalytics {
            hourly,
            periods,
            weekdays,
            peak_hour,
            quietest_hour,
            most_active_weekday,
            least_active_weekday,
            total_seconds,
        })
    }

    pub fn get_app_detail(
        &self,
        app_id: i64,
        start_date_str: &str,
        end_date_str: &str,
    ) -> Result<AppDetailResponse, String> {
        let all_apps = self.get_apps_ranking(start_date_str, end_date_str, None, None, None)?;
        let app = all_apps
            .into_iter()
            .find(|a| a.app_id == app_id)
            .ok_or_else(|| format!("Nie znaleziono aplikacji #{app_id}"))?;

        let time_of_day =
            self.get_time_of_day_analytics(start_date_str, end_date_str, None, Some(app_id))?;
        let daily_history = self.get_heatmap(None, None, Some(app_id))?;

        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare(
                "SELECT s.id, a.id, a.app_key, a.display_name, a.exe_name, a.source,
                        a.icon_file, a.cover_file, c.id, c.name, c.color, c.group_type,
                        s.window_title, s.sub_context, s.start_ts, s.end_ts, s.duration_sec, s.is_fullscreen, s.is_background
                 FROM sessions s
                 JOIN apps a ON a.id = s.app_id
                 JOIN categories c ON c.id = a.category_id
                 WHERE s.app_id = ?1 AND s.is_afk = 0
                 ORDER BY s.start_ts DESC
                 LIMIT 60",
            )
            .map_err(|e| e.to_string())?;
        let recent_sessions = stmt
            .query_map(params![app_id], |r| {
                Ok(SessionItem {
                    id: r.get(0)?,
                    app_id: r.get(1)?,
                    app_key: r.get(2)?,
                    display_name: r.get(3)?,
                    exe_name: r.get(4)?,
                    source: r.get(5)?,
                    icon_file: r.get(6)?,
                    cover_file: r.get(7)?,
                    category_id: r.get(8)?,
                    category_name: r.get(9)?,
                    category_color: r.get(10)?,
                    group_type: r.get(11)?,
                    window_title: r.get(12)?,
                    sub_context: r.get(13)?,
                    start_ts: r.get(14)?,
                    end_ts: r.get(15)?,
                    duration_sec: r.get(16)?,
                    is_fullscreen: r.get::<_, i64>(17)? != 0,
                    is_background: r.get::<_, i64>(18).unwrap_or(0) != 0,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        // Top window titles / projects breakdown within the selected date range
        let (start_date, end_date) = parse_date_bounds(start_date_str, end_date_str)?;
        let (start_ts, end_ts) = date_range_to_timestamps(start_date, end_date);
        let mut tstmt = conn
            .prepare(
                "SELECT TRIM(window_title) AS wt,
                        SUM(MIN(end_ts, ?3) - MAX(start_ts, ?2)) AS sec,
                        COUNT(*) AS cnt
                 FROM sessions
                 WHERE app_id = ?1 AND is_afk = 0 AND end_ts > ?2 AND start_ts < ?3
                   AND TRIM(window_title) != ''
                 GROUP BY wt
                 ORDER BY sec DESC
                 LIMIT 10",
            )
            .map_err(|e| e.to_string())?;
        let raw_titles: Vec<(String, i64, i64)> = tstmt
            .query_map(params![app_id, start_ts, end_ts], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?))
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let title_total: i64 = raw_titles.iter().map(|t| t.1).sum::<i64>().max(1);
        let top_titles: Vec<TitleBreakdown> = raw_titles
            .into_iter()
            .filter(|t| t.1 > 0)
            .map(|(title, seconds, session_count)| TitleBreakdown {
                title,
                seconds,
                session_count,
                percentage: (seconds as f64 / title_total as f64) * 100.0,
            })
            .collect();

        Ok(AppDetailResponse {
            app,
            recent_sessions,
            time_of_day,
            daily_history,
            top_titles,
        })
    }

    // ==================== MANUAL SESSIONS & APP MANAGEMENT ====================

    pub fn delete_session(&self, session_id: i64) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM sessions WHERE id = ?1", params![session_id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn update_session_duration(&self, session_id: i64, new_duration_sec: i64) -> Result<(), String> {
        let safe = new_duration_sec.max(1);
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE sessions SET duration_sec = ?1, end_ts = start_ts + ?1 WHERE id = ?2",
            params![safe, session_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn add_manual_session(
        &self,
        app_id: i64,
        window_title: &str,
        start_ts: i64,
        duration_sec: i64,
    ) -> Result<i64, String> {
        let safe_dur = duration_sec.max(60);
        let end_ts = start_ts + safe_dur;
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO sessions (app_id, window_title, sub_context, start_ts, end_ts, duration_sec, is_afk, is_fullscreen, is_background)
             VALUES (?1, ?2, 'manual', ?3, ?4, ?5, 0, 0, 0)",
            params![app_id, window_title.trim(), start_ts, end_ts, safe_dur],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        conn.execute(
            "UPDATE apps SET last_seen_ts = MAX(last_seen_ts, ?1) WHERE id = ?2",
            params![end_ts, app_id],
        )
        .ok();
        Ok(id)
    }

    pub fn merge_apps(&self, source_app_id: i64, target_app_id: i64) -> Result<usize, String> {
        if source_app_id == target_app_id {
            return Err("Nie można scalić aplikacji samej ze sobą.".into());
        }
        let mut conn = self.conn.lock();
        let tx = conn.transaction().map_err(|e| e.to_string())?;

        let moved = tx
            .execute(
                "UPDATE sessions SET app_id = ?1 WHERE app_id = ?2",
                params![target_app_id, source_app_id],
            )
            .map_err(|e| e.to_string())?;

        if let Ok((src_first, src_last)) = tx.query_row(
            "SELECT first_seen_ts, last_seen_ts FROM apps WHERE id = ?1",
            params![source_app_id],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
        ) {
            tx.execute(
                "UPDATE apps SET first_seen_ts = MIN(first_seen_ts, ?1), last_seen_ts = MAX(last_seen_ts, ?2) WHERE id = ?3",
                params![src_first, src_last, target_app_id],
            )
            .map_err(|e| e.to_string())?;
        }

        tx.execute("DELETE FROM apps WHERE id = ?1", params![source_app_id])
            .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(moved)
    }

    pub fn add_custom_app(
        &self,
        display_name: &str,
        exe_name: &str,
        category_id: i64,
        source: &str,
    ) -> Result<i64, String> {
        let name = display_name.trim();
        if name.is_empty() {
            return Err("Nazwa aplikacji nie może być pusta.".into());
        }
        let exe_clean = if exe_name.trim().is_empty() {
            format!(
                "{}.exe",
                name.to_lowercase()
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                    .collect::<String>()
            )
        } else {
            exe_name.trim().to_lowercase()
        };
        let app_key = format!("custom:{}:{}", source, exe_clean);
        let now = chrono::Utc::now().timestamp();
        let (app_id, _, _, _) = self.ensure_app(
            &app_key,
            name,
            &exe_clean,
            None,
            source,
            None,
            None,
            None,
            category_id,
            now,
        )?;
        Ok(app_id)
    }

    // ==================== KANBAN (TRELLO-STYLE) ====================

    pub fn get_kanban_board(&self, include_archived: bool) -> Result<Vec<KanbanColumn>, String> {
        let conn = self.conn.lock();
        let mut col_stmt = conn
            .prepare("SELECT id, title, color, position FROM kanban_columns ORDER BY position ASC, id ASC")
            .map_err(|e| e.to_string())?;
        let mut columns: Vec<KanbanColumn> = col_stmt
            .query_map([], |r| {
                Ok(KanbanColumn {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    color: r.get(2)?,
                    position: r.get(3)?,
                    cards: Vec::new(),
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        // Load all subtasks grouped by card_id
        let mut sub_stmt = conn
            .prepare("SELECT id, card_id, title, done, position FROM kanban_subtasks ORDER BY position ASC, id ASC")
            .map_err(|e| e.to_string())?;
        let mut subtasks_map: HashMap<i64, Vec<KanbanSubtask>> = HashMap::new();
        let sub_rows = sub_stmt
            .query_map([], |r| {
                Ok(KanbanSubtask {
                    id: r.get(0)?,
                    card_id: r.get(1)?,
                    title: r.get(2)?,
                    done: r.get::<_, i64>(3)? != 0,
                    position: r.get(4)?,
                })
            })
            .map_err(|e| e.to_string())?;
        for s in sub_rows {
            let sub = s.map_err(|e| e.to_string())?;
            subtasks_map.entry(sub.card_id).or_default().push(sub);
        }

        let card_sql = if include_archived {
            "SELECT id, column_id, title, description, priority, labels_json, due_date, position, archived, tracked_seconds, created_ts, updated_ts FROM kanban_cards ORDER BY position ASC, id ASC"
        } else {
            "SELECT id, column_id, title, description, priority, labels_json, due_date, position, archived, tracked_seconds, created_ts, updated_ts FROM kanban_cards WHERE archived = 0 ORDER BY position ASC, id ASC"
        };
        let mut card_stmt = conn.prepare(card_sql).map_err(|e| e.to_string())?;
        let card_rows = card_stmt
            .query_map([], |r| {
                let id: i64 = r.get(0)?;
                let labels_raw: String = r.get(5)?;
                let labels: Vec<String> = serde_json::from_str(&labels_raw).unwrap_or_default();
                Ok(KanbanCard {
                    id,
                    column_id: r.get(1)?,
                    title: r.get(2)?,
                    description: r.get(3)?,
                    priority: r.get(4)?,
                    labels,
                    due_date: r.get(6)?,
                    position: r.get(7)?,
                    archived: r.get::<_, i64>(8)? != 0,
                    tracked_seconds: r.get::<_, i64>(9).unwrap_or(0),
                    created_ts: r.get(10)?,
                    updated_ts: r.get(11)?,
                    subtasks: Vec::new(),
                })
            })
            .map_err(|e| e.to_string())?;

        for c in card_rows {
            let mut card = c.map_err(|e| e.to_string())?;
            if let Some(subs) = subtasks_map.remove(&card.id) {
                card.subtasks = subs;
            }
            if let Some(col) = columns.iter_mut().find(|col| col.id == card.column_id) {
                col.cards.push(card);
            }
        }

        Ok(columns)
    }

    pub fn create_kanban_column(&self, title: &str, color: &str) -> Result<KanbanColumn, String> {
        let conn = self.conn.lock();
        let next_pos: i64 = conn
            .query_row("SELECT COALESCE(MAX(position) + 1, 0) FROM kanban_columns", [], |r| r.get(0))
            .unwrap_or(0);
        conn.execute(
            "INSERT INTO kanban_columns (title, color, position) VALUES (?1, ?2, ?3)",
            params![title.trim(), color, next_pos],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        Ok(KanbanColumn {
            id,
            title: title.trim().to_string(),
            color: color.to_string(),
            position: next_pos,
            cards: Vec::new(),
        })
    }

    pub fn update_kanban_column(&self, id: i64, title: &str, color: &str) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE kanban_columns SET title = ?1, color = ?2 WHERE id = ?3",
            params![title.trim(), color, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_kanban_column(&self, id: i64) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM kanban_columns WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn create_kanban_card(
        &self,
        column_id: i64,
        title: &str,
        description: &str,
        priority: &str,
        labels: &[String],
        due_date: Option<String>,
    ) -> Result<KanbanCard, String> {
        let conn = self.conn.lock();
        let now = chrono::Utc::now().timestamp();
        let next_pos: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(position) + 1, 0) FROM kanban_cards WHERE column_id = ?1 AND archived = 0",
                params![column_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let labels_json = serde_json::to_string(labels).unwrap_or_else(|_| "[]".into());
        conn.execute(
            "INSERT INTO kanban_cards (column_id, title, description, priority, labels_json, due_date, position, archived, created_ts, updated_ts)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, ?8, ?8)",
            params![column_id, title.trim(), description, priority, labels_json, due_date, next_pos, now],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        Ok(KanbanCard {
            id,
            column_id,
            title: title.trim().to_string(),
            description: description.to_string(),
            priority: priority.to_string(),
            labels: labels.to_vec(),
            due_date,
            position: next_pos,
            archived: false,
            tracked_seconds: 0,
            created_ts: now,
            updated_ts: now,
            subtasks: Vec::new(),
        })
    }

    pub fn add_kanban_card_time(&self, card_id: i64, seconds: i64) -> Result<i64, String> {
        let add = seconds.max(0);
        let conn = self.conn.lock();
        let now = chrono::Utc::now().timestamp();
        conn.execute(
            "UPDATE kanban_cards SET tracked_seconds = tracked_seconds + ?1, updated_ts = ?2 WHERE id = ?3",
            params![add, now, card_id],
        )
        .map_err(|e| e.to_string())?;
        let total: i64 = conn
            .query_row(
                "SELECT tracked_seconds FROM kanban_cards WHERE id = ?1",
                params![card_id],
                |r| r.get(0),
            )
            .unwrap_or(add);
        Ok(total)
    }

    pub fn archive_kanban_card(&self, card_id: i64, archived: bool) -> Result<(), String> {
        let conn = self.conn.lock();
        let now = chrono::Utc::now().timestamp();
        conn.execute(
            "UPDATE kanban_cards SET archived = ?1, updated_ts = ?2 WHERE id = ?3",
            params![archived as i64, now, card_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_kanban_card(
        &self,
        id: i64,
        title: &str,
        description: &str,
        priority: &str,
        labels: &[String],
        due_date: Option<String>,
        archived: bool,
    ) -> Result<(), String> {
        let conn = self.conn.lock();
        let now = chrono::Utc::now().timestamp();
        let labels_json = serde_json::to_string(labels).unwrap_or_else(|_| "[]".into());
        conn.execute(
            "UPDATE kanban_cards SET title=?1, description=?2, priority=?3, labels_json=?4, due_date=?5, archived=?6, updated_ts=?7 WHERE id=?8",
            params![title.trim(), description, priority, labels_json, due_date, archived as i64, now, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn move_kanban_card(
        &self,
        card_id: i64,
        target_column_id: i64,
        target_index: i64,
    ) -> Result<(), String> {
        let mut conn = self.conn.lock();
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        let now = chrono::Utc::now().timestamp();

        // Fetch existing card ids in target column (excluding moved card)
        let mut ids: Vec<i64> = {
            let mut stmt = tx
                .prepare("SELECT id FROM kanban_cards WHERE column_id = ?1 AND archived = 0 AND id != ?2 ORDER BY position ASC, id ASC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![target_column_id, card_id], |r| r.get(0))
                .map_err(|e| e.to_string())?;
            rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?
        };

        let insert_idx = (target_index.max(0) as usize).min(ids.len());
        ids.insert(insert_idx, card_id);

        for (pos, cid) in ids.iter().enumerate() {
            tx.execute(
                "UPDATE kanban_cards SET column_id = ?1, position = ?2, updated_ts = ?3 WHERE id = ?4",
                params![target_column_id, pos as i64, now, cid],
            )
            .map_err(|e| e.to_string())?;
        }

        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_kanban_card(&self, id: i64) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM kanban_cards WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn add_kanban_subtask(&self, card_id: i64, title: &str) -> Result<KanbanSubtask, String> {
        let conn = self.conn.lock();
        let next_pos: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(position) + 1, 0) FROM kanban_subtasks WHERE card_id = ?1",
                params![card_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        conn.execute(
            "INSERT INTO kanban_subtasks (card_id, title, done, position) VALUES (?1, ?2, 0, ?3)",
            params![card_id, title.trim(), next_pos],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        Ok(KanbanSubtask {
            id,
            card_id,
            title: title.trim().to_string(),
            done: false,
            position: next_pos,
        })
    }

    pub fn toggle_kanban_subtask(&self, id: i64, done: bool) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE kanban_subtasks SET done = ?1 WHERE id = ?2",
            params![done as i64, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_kanban_subtask(&self, id: i64) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM kanban_subtasks WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    // ==================== WELLNESS REMINDERS ====================

    pub fn list_reminders(&self) -> Result<Vec<ReminderRule>, String> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare("SELECT id, key, title, message, icon, interval_min, enabled, last_triggered_ts FROM reminders ORDER BY id ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(ReminderRule {
                    id: r.get(0)?,
                    key: r.get(1)?,
                    title: r.get(2)?,
                    message: r.get(3)?,
                    icon: r.get(4)?,
                    interval_min: r.get(5)?,
                    enabled: r.get::<_, i64>(6)? != 0,
                    last_triggered_ts: r.get(7)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn upsert_reminder(
        &self,
        id: Option<i64>,
        title: &str,
        message: &str,
        icon: &str,
        interval_min: i64,
        enabled: bool,
    ) -> Result<i64, String> {
        let conn = self.conn.lock();
        let safe_interval = interval_min.clamp(1, 480);
        if let Some(rid) = id {
            conn.execute(
                "UPDATE reminders SET title=?1, message=?2, icon=?3, interval_min=?4, enabled=?5 WHERE id=?6",
                params![title.trim(), message.trim(), icon, safe_interval, enabled as i64, rid],
            )
            .map_err(|e| e.to_string())?;
            Ok(rid)
        } else {
            let key = format!("custom-{}", chrono::Utc::now().timestamp_millis());
            conn.execute(
                "INSERT INTO reminders (key, title, message, icon, interval_min, enabled, last_triggered_ts) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)",
                params![key, title.trim(), message.trim(), icon, safe_interval, enabled as i64],
            )
            .map_err(|e| e.to_string())?;
            Ok(conn.last_insert_rowid())
        }
    }

    pub fn delete_reminder(&self, id: i64) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM reminders WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn mark_reminder_triggered(&self, id: i64, ts: i64) {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE reminders SET last_triggered_ts = ?1 WHERE id = ?2",
            params![ts, id],
        )
        .ok();
    }

    // ==================== DAILY GOALS & LIMITS ====================

    pub fn list_goals_with_progress(&self) -> Result<Vec<GoalItem>, String> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare(
                "SELECT id, target_type, target_key, label, goal_kind, minutes_per_day, enabled, notify_on_reach
                 FROM goals
                 ORDER BY id ASC",
            )
            .map_err(|e| e.to_string())?;

        let raw_goals: Vec<(i64, String, String, String, String, i64, bool, bool)> = stmt
            .query_map([], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get::<_, i64>(6)? != 0,
                    r.get::<_, i64>(7)? != 0,
                ))
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        if raw_goals.is_empty() {
            return Ok(Vec::new());
        }

        // Load sessions for the last 60 days once to calculate today's progress + streaks
        let today = Local::now().date_naive();
        let start_date = today - Duration::days(59);
        let (range_start_ts, range_end_ts) = date_range_to_timestamps(start_date, today);
        let today_str = today.format("%Y-%m-%d").to_string();

        let mut sstmt = conn
            .prepare(
                "SELECT s.start_ts, s.end_ts, c.group_type, c.slug, a.app_key
                 FROM sessions s
                 JOIN apps a ON a.id = s.app_id
                 JOIN categories c ON c.id = a.category_id
                 WHERE s.is_afk = 0 AND a.is_ignored = 0 AND s.end_ts > ?1 AND s.start_ts < ?2",
            )
            .map_err(|e| e.to_string())?;

        // Map (target_type, target_key, day_str) -> seconds
        let mut by_group: HashMap<(String, String), i64> = HashMap::new();
        let mut by_cat: HashMap<(String, String), i64> = HashMap::new();
        let mut by_app: HashMap<(String, String), i64> = HashMap::new();

        let srows = sstmt
            .query_map(params![range_start_ts, range_end_ts], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        for row in srows {
            let (st, en, gtype, cslug, akey) = row.map_err(|e| e.to_string())?;
            let cs = st.max(range_start_ts);
            let ce = en.min(range_end_ts);
            if ce <= cs {
                continue;
            }
            for (dstr, dsec) in split_interval_by_local_day(cs, ce) {
                *by_group.entry((gtype.clone(), dstr.clone())).or_insert(0) += dsec;
                *by_cat.entry((cslug.clone(), dstr.clone())).or_insert(0) += dsec;
                *by_app.entry((akey.clone(), dstr)).or_insert(0) += dsec;
            }
        }

        let lookup_day = |ttype: &str, tkey: &str, day: &str| -> i64 {
            match ttype {
                "group" => *by_group.get(&(tkey.to_string(), day.to_string())).unwrap_or(&0),
                "category" => *by_cat.get(&(tkey.to_string(), day.to_string())).unwrap_or(&0),
                "app" => *by_app.get(&(tkey.to_string(), day.to_string())).unwrap_or(&0),
                _ => 0,
            }
        };

        let mut out = Vec::with_capacity(raw_goals.len());
        for (id, target_type, target_key, label, goal_kind, minutes_per_day, enabled, notify_on_reach) in raw_goals {
            let target_sec = (minutes_per_day.max(1)) * 60;
            let today_seconds = lookup_day(&target_type, &target_key, &today_str);
            let progress_percent = ((today_seconds as f64 / target_sec as f64) * 100.0).min(999.0);

            let is_met = |sec: i64| -> bool {
                if goal_kind == "max_daily" {
                    sec <= target_sec
                } else {
                    sec >= target_sec
                }
            };

            let status = if goal_kind == "max_daily" {
                if today_seconds > target_sec {
                    "exceeded".to_string()
                } else if progress_percent >= 80.0 {
                    "warning".to_string()
                } else {
                    "on_track".to_string()
                }
            } else if today_seconds >= target_sec {
                "achieved".to_string()
            } else {
                "on_track".to_string()
            };

            // Compute consecutive streak days (checking today if already met for min_daily, plus yesterday backwards)
            let mut streak_days: i64 = 0;
            let start_offset = if goal_kind == "min_daily" {
                if is_met(today_seconds) {
                    streak_days += 1;
                }
                1
            } else {
                // For max_daily, count today if still within limit and some activity exists today
                if today_seconds <= target_sec {
                    streak_days += 1;
                }
                1
            };

            for back in start_offset..60 {
                let d = today - Duration::days(back);
                let ds = d.format("%Y-%m-%d").to_string();
                let sec = lookup_day(&target_type, &target_key, &ds);
                if goal_kind == "min_daily" {
                    if sec >= target_sec {
                        streak_days += 1;
                    } else {
                        break;
                    }
                } else {
                    // For max_daily, only break streak if exceeded; stop if no data at all? Keep streak for days <= limit up to 30d with activity
                    if sec <= target_sec && sec > 0 {
                        streak_days += 1;
                    } else {
                        break;
                    }
                }
            }

            out.push(GoalItem {
                id,
                target_type,
                target_key,
                label,
                goal_kind,
                minutes_per_day,
                enabled,
                notify_on_reach,
                today_seconds,
                progress_percent,
                streak_days,
                status,
            });
        }

        Ok(out)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn upsert_goal(
        &self,
        id: Option<i64>,
        target_type: &str,
        target_key: &str,
        label: &str,
        goal_kind: &str,
        minutes_per_day: i64,
        enabled: bool,
        notify_on_reach: bool,
    ) -> Result<i64, String> {
        let conn = self.conn.lock();
        let mins = minutes_per_day.clamp(5, 1440);
        let safe_kind = if goal_kind == "max_daily" {
            "max_daily"
        } else {
            "min_daily"
        };
        let safe_type = match target_type {
            "category" | "app" => target_type,
            _ => "group",
        };
        if let Some(gid) = id {
            conn.execute(
                "UPDATE goals SET target_type=?1, target_key=?2, label=?3, goal_kind=?4, minutes_per_day=?5, enabled=?6, notify_on_reach=?7 WHERE id=?8",
                params![safe_type, target_key.trim(), label.trim(), safe_kind, mins, enabled as i64, notify_on_reach as i64, gid],
            )
            .map_err(|e| e.to_string())?;
            Ok(gid)
        } else {
            conn.execute(
                "INSERT INTO goals (target_type, target_key, label, goal_kind, minutes_per_day, enabled, notify_on_reach) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![safe_type, target_key.trim(), label.trim(), safe_kind, mins, enabled as i64, notify_on_reach as i64],
            )
            .map_err(|e| e.to_string())?;
            Ok(conn.last_insert_rowid())
        }
    }

    pub fn delete_goal(&self, id: i64) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM goals WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    // ==================== AUTO-BACKUP & RESTORE ====================

    pub fn resolve_backup_dir(settings: &AppSettings) -> PathBuf {
        let custom = settings.auto_backup_dir.trim();
        if !custom.is_empty() {
            return PathBuf::from(custom);
        }
        dirs::document_dir()
            .unwrap_or_else(|| dirs::data_local_dir().unwrap_or_else(|| PathBuf::from(".")))
            .join("PulseDesk Exports")
            .join("AutoBackups")
    }

    pub fn run_auto_backup_if_due(&self, settings: &AppSettings) -> Option<String> {
        if !settings.auto_backup_enabled {
            return None;
        }
        let dir = Self::resolve_backup_dir(settings);
        if std::fs::create_dir_all(&dir).is_err() {
            return None;
        }
        let today = Local::now().format("%Y-%m-%d").to_string();
        let filename = format!("pulsedesk_auto_{today}.db");
        let dest = dir.join(&filename);
        if dest.exists() {
            return None;
        }

        let dest_str = dest.to_string_lossy().to_string();
        {
            let conn = self.conn.lock();
            if conn.execute("VACUUM INTO ?1", params![&dest_str]).is_err() {
                return None;
            }
        }

        // Rotate old auto backups keeping `auto_backup_keep` newest
        let keep = settings.auto_backup_keep.clamp(1, 90) as usize;
        if let Ok(entries) = std::fs::read_dir(&dir) {
            let mut auto_files: Vec<(i64, PathBuf)> = entries
                .flatten()
                .filter_map(|e| {
                    let p = e.path();
                    let name = p.file_name()?.to_string_lossy().to_string();
                    if name.starts_with("pulsedesk_auto_") && name.ends_with(".db") {
                        let mtime = e
                            .metadata()
                            .ok()
                            .and_then(|m| m.modified().ok())
                            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                            .map(|d| d.as_secs() as i64)
                            .unwrap_or(0);
                        Some((mtime, p))
                    } else {
                        None
                    }
                })
                .collect();
            auto_files.sort_by(|a, b| b.0.cmp(&a.0));
            for (_, old_path) in auto_files.into_iter().skip(keep) {
                let _ = std::fs::remove_file(old_path);
            }
        }

        Some(dest_str)
    }

    pub fn create_manual_backup(&self, settings: &AppSettings) -> Result<String, String> {
        let dir = Self::resolve_backup_dir(settings);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let stamp = Local::now().format("%Y%m%d_%H%M%S");
        let out = dir.join(format!("pulsedesk_backup_{stamp}.db"));
        let out_str = out.to_string_lossy().to_string();
        let conn = self.conn.lock();
        conn.execute("VACUUM INTO ?1", params![&out_str])
            .map_err(|e| format!("Nie udało się utworzyć kopii bazy: {e}"))?;
        Ok(out_str)
    }

    pub fn list_backups(&self, settings: &AppSettings) -> Result<Vec<BackupFileInfo>, String> {
        let dir = Self::resolve_backup_dir(settings);
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut out: Vec<BackupFileInfo> = std::fs::read_dir(&dir)
            .map_err(|e| format!("Nie udało się odczytać katalogu kopii: {e}"))?
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                let name = p.file_name()?.to_string_lossy().to_string();
                if !name.ends_with(".db") {
                    return None;
                }
                let meta = e.metadata().ok()?;
                let mtime = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                Some(BackupFileInfo {
                    filename: name,
                    path: p.to_string_lossy().to_string(),
                    size_bytes: meta.len(),
                    modified_ts: mtime,
                })
            })
            .collect();
        out.sort_by(|a, b| b.modified_ts.cmp(&a.modified_ts));
        Ok(out)
    }

    pub fn restore_backup(&self, backup_path: &str, settings: &AppSettings) -> Result<String, String> {
        let src = PathBuf::from(backup_path);
        if !src.exists() {
            return Err("Wybrany plik kopii zapasowej nie istnieje.".into());
        }
        // Validate SQLite file before replacing active database
        {
            let check = Connection::open_with_flags(&src, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(|e| format!("Plik nie jest poprawną bazą SQLite: {e}"))?;
            let count: i64 = check
                .query_row("SELECT COUNT(*) FROM categories", [], |r| r.get(0))
                .map_err(|e| format!("Kopia nie zawiera struktury PulseDesk: {e}"))?;
            if count == 0 {
                return Err("Kopia zapasowa ma pustą tabelę kategorii.".into());
            }
        }

        // Create pre-restore safety snapshot
        let backup_dir = Self::resolve_backup_dir(settings);
        let _ = std::fs::create_dir_all(&backup_dir);
        let stamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
        let safety_dest = backup_dir.join(format!("pre_restore_{stamp}.db"));

        {
            let mut conn_guard = self.conn.lock();
            let _ = conn_guard.execute(
                "VACUUM INTO ?1",
                params![safety_dest.to_string_lossy().to_string()],
            );
            let _ = conn_guard.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");

            // Temporarily swap to in-memory connection to release all Windows file locks on data.db
            let mem = Connection::open_in_memory()
                .map_err(|e| format!("Błąd tymczasowego połączenia: {e}"))?;
            *conn_guard = mem;

            let wal = PathBuf::from(format!("{}-wal", self.db_path.to_string_lossy()));
            let shm = PathBuf::from(format!("{}-shm", self.db_path.to_string_lossy()));
            let _ = std::fs::remove_file(&wal);
            let _ = std::fs::remove_file(&shm);

            std::fs::copy(&src, &self.db_path)
                .map_err(|e| format!("Nie udało się skopiować kopii zapasowej: {e}"))?;

            let reopened = Connection::open(&self.db_path)
                .map_err(|e| format!("Nie udało się otworzyć przywróconej bazy: {e}"))?;
            reopened
                .execute_batch(
                    "PRAGMA journal_mode = WAL;
                     PRAGMA synchronous = NORMAL;
                     PRAGMA foreign_keys = ON;
                     PRAGMA busy_timeout = 5000;",
                )
                .map_err(|e| format!("Błąd PRAGMA po przywróceniu: {e}"))?;
            *conn_guard = reopened;
        }

        self.migrate()?;
        self.seed_defaults()?;
        Ok(safety_dest.to_string_lossy().to_string())
    }

    // ==================== WRAPPED REPORTS & NOTIFICATIONS (v1.2.0) ====================

    pub fn get_wrapped_report(
        &self,
        period_kind: &str,
        offset: i32,
    ) -> Result<WrappedReport, String> {
        let today = Local::now().date_naive();
        let (kind, start_date, end_date, period_key, period_label) =
            resolve_wrapped_bounds(period_kind, offset, today);

        let start_str = start_date.format("%Y-%m-%d").to_string();
        let end_str = end_date.format("%Y-%m-%d").to_string();
        let total_days_in_period = (end_date - start_date).num_days() + 1;

        let ov = self.get_dashboard_overview(&start_str, &end_str)?;
        let tod = self.get_time_of_day_analytics(&start_str, &end_str, None, None)?;
        let all_apps = self.get_apps_ranking(&start_str, &end_str, None, None, None)?;

        let mut gaming_seconds: i64 = 0;
        let mut apps_seconds: i64 = 0;
        let mut entertainment_seconds: i64 = 0;
        let mut other_seconds: i64 = 0;
        for g in &ov.by_group {
            match g.group_type.as_str() {
                "gaming" => gaming_seconds = g.seconds,
                "apps" => apps_seconds = g.seconds,
                "entertainment" => entertainment_seconds = g.seconds,
                "other" => other_seconds = g.seconds,
                _ => {}
            }
        }

        let app_denom = ov.total_seconds.max(1) as f64;
        let map_highlight = |a: &AppStatsRow| WrappedAppHighlight {
            app_id: a.app_id,
            display_name: a.display_name.clone(),
            exe_name: a.exe_name.clone(),
            source: a.source.clone(),
            icon_file: a.icon_file.clone(),
            cover_file: a.cover_file.clone(),
            category_name: a.category_name.clone(),
            category_color: a.category_color.clone(),
            seconds: a.range_seconds,
            percentage: ((a.range_seconds as f64 / app_denom) * 100.0).min(100.0),
            session_count: a.session_count,
        };

        let top_apps: Vec<WrappedAppHighlight> = all_apps
            .iter()
            .filter(|a| a.range_seconds > 0)
            .take(5)
            .map(map_highlight)
            .collect();

        let top_games: Vec<WrappedAppHighlight> = all_apps
            .iter()
            .filter(|a| a.group_type == "gaming" && a.range_seconds > 0)
            .take(3)
            .map(map_highlight)
            .collect();

        let busiest_day = ov
            .daily_series
            .iter()
            .filter(|d| d.total_seconds > 0)
            .max_by_key(|d| d.total_seconds);
        let busiest_day_date = busiest_day.map(|d| d.date.clone());
        let busiest_day_seconds = busiest_day.map(|d| d.total_seconds).unwrap_or(0);

        let (start_ts, end_ts) = date_range_to_timestamps(start_date, end_date);
        let (longest_session_app, completed_kanban_cards) = {
            let conn = self.conn.lock();
            let longest_app: Option<String> = conn
                .query_row(
                    "SELECT a.display_name
                     FROM sessions s
                     JOIN apps a ON a.id = s.app_id
                     WHERE s.is_afk = 0 AND a.is_ignored = 0 AND s.end_ts > ?1 AND s.start_ts < ?2
                     ORDER BY (MIN(s.end_ts, ?2) - MAX(s.start_ts, ?1)) DESC
                     LIMIT 1",
                    params![start_ts, end_ts],
                    |r| r.get(0),
                )
                .optional()
                .unwrap_or(None);

            // Count Kanban cards residing in the last column (typically "Gotowe") updated in this period
            let done_col_id: Option<i64> = conn
                .query_row(
                    "SELECT id FROM kanban_columns ORDER BY position DESC, id DESC LIMIT 1",
                    [],
                    |r| r.get(0),
                )
                .optional()
                .unwrap_or(None);

            let done_cards: i64 = if let Some(cid) = done_col_id {
                conn.query_row(
                    "SELECT COUNT(*) FROM kanban_cards WHERE column_id = ?1 AND updated_ts >= ?2 AND updated_ts < ?3",
                    params![cid, start_ts, end_ts],
                    |r| r.get(0),
                )
                .unwrap_or(0)
            } else {
                0
            };

            (longest_app, done_cards)
        };

        // Chronotype based on peak hour
        let (chronotype_title, chronotype_desc) = match tod.peak_hour {
            Some(h) if h < 6 => (
                "Nocny Marek".to_string(),
                format!("Twój szczyt aktywności wypadał o {:02}:00 — pracujesz i grasz, gdy świat śpi.", h),
            ),
            Some(h) if h < 12 => (
                "Poranny Skowronek".to_string(),
                format!("Najwięcej energii masz z rana — szczytowa godzina to {:02}:00.", h),
            ),
            Some(h) if h < 18 => (
                "Popołudniowy Sprinter".to_string(),
                format!("Twój rytm dnia osiąga maksimum o {:02}:00 — pełna moc w środku dnia.", h),
            ),
            Some(h) => (
                "Wieczorny Strateg".to_string(),
                format!("Najlepiej skupiasz się wieczorem — szczyt aktywności przypada na {:02}:00.", h),
            ),
            None => (
                "Czysta Karta".to_string(),
                "Zbieramy jeszcze dane o Twoim rytmie dnia.".to_string(),
            ),
        };

        // Earned Persona archetype based on real proportions
        let denom = (ov.productivity_seconds + gaming_seconds + apps_seconds + entertainment_seconds + other_seconds).max(1) as f64;
        let prod_pct = ov.productivity_seconds as f64 / denom;
        let game_pct = gaming_seconds as f64 / denom;
        let ent_pct = entertainment_seconds as f64 / denom;

        let (persona_title, persona_tagline, persona_accent) = if ov.total_seconds == 0 {
            (
                "Nowy Rozdział".to_string(),
                "W tym okresie nie zarejestrowano jeszcze żadnych sesji.".to_string(),
                "#64748b".to_string(),
            )
        } else if prod_pct >= 0.45 && ov.deep_work_blocks >= 2 {
            (
                "Architekt Głębokiej Pracy".to_string(),
                format!(
                    "{:.0}% czasu w produktywności i {} bloków Deep Work (>= 25 min).",
                    prod_pct * 100.0,
                    ov.deep_work_blocks
                ),
                "#10b981".to_string(),
            )
        } else if prod_pct >= 0.40 {
            (
                "Twórca w Rytmie".to_string(),
                format!("Produktywność była Twoim głównym napędem ({:.0}% okresu).", prod_pct * 100.0),
                "#10b981".to_string(),
            )
        } else if game_pct >= 0.35 {
            (
                "Mistrz Kontrolera".to_string(),
                format!(
                    "Gry zajęły {:.0}% Twojego czasu przy komputerze — solidne sesje!",
                    game_pct * 100.0
                ),
                "#3b82f6".to_string(),
            )
        } else if ent_pct >= 0.35 {
            (
                "Koneser Rozrywki".to_string(),
                format!("Wideo, streamy i relaks zdominowały ten okres ({:.0}%).", ent_pct * 100.0),
                "#f59e0b".to_string(),
            )
        } else {
            (
                "Balansujący Strateg".to_string(),
                "Równomierny miks pracy, komunikacji, gier i odpoczynku.".to_string(),
                "#06b6d4".to_string(),
            )
        };

        // Highlights
        let mut highlights = Vec::new();
        if let Some(first) = top_apps.first() {
            highlights.push(format!(
                "Numer 1 okresu: {} ({:.0}% całego czasu).",
                first.display_name, first.percentage
            ));
        }
        if let Some(game) = top_games.first() {
            highlights.push(format!(
                "Najchętniej uruchamiana gra: {} ({} sesji).",
                game.display_name, game.session_count
            ));
        }
        if let Some(ref bday) = busiest_day_date {
            highlights.push(format!(
                "Najintensywniejszy dzień: {} ({}g {}m).",
                bday,
                busiest_day_seconds / 3600,
                (busiest_day_seconds % 3600) / 60
            ));
        }
        if completed_kanban_cards > 0 {
            highlights.push(format!(
                "Ukończone zadania w Kanbanie: {}.",
                completed_kanban_cards
            ));
        }

        Ok(WrappedReport {
            period_kind: kind,
            period_offset: offset,
            period_key,
            period_label,
            start_date: start_str,
            end_date: end_str,
            total_seconds: ov.total_seconds,
            previous_total_seconds: ov.previous_period_seconds,
            delta_percent: ov.delta_percent,
            active_days: ov.active_days,
            total_days_in_period,
            daily_average_seconds: ov.daily_average_seconds,
            focus_score: ov.focus_score,
            productivity_seconds: ov.productivity_seconds,
            gaming_seconds,
            apps_seconds,
            entertainment_seconds,
            other_seconds,
            deep_work_blocks: ov.deep_work_blocks,
            longest_session_seconds: ov.longest_session_seconds,
            longest_session_app,
            top_apps,
            top_games,
            top_category_name: ov.top_category_name,
            top_category_color: ov.top_category_color,
            top_category_seconds: ov.top_category_seconds,
            peak_hour: tod.peak_hour,
            chronotype_title,
            chronotype_desc,
            persona_title,
            persona_tagline,
            persona_accent,
            busiest_day_date,
            busiest_day_seconds,
            completed_kanban_cards,
            highlights,
        })
    }

    fn period_has_activity(&self, start_date: NaiveDate, end_date: NaiveDate) -> bool {
        let (st, en) = date_range_to_timestamps(start_date, end_date);
        let conn = self.conn.lock();
        let sum: i64 = conn
            .query_row(
                "SELECT COALESCE(SUM(MIN(s.end_ts, ?2) - MAX(s.start_ts, ?1)), 0)
                 FROM sessions s
                 JOIN apps a ON a.id = s.app_id
                 WHERE s.is_afk = 0 AND a.is_ignored = 0 AND s.end_ts > ?1 AND s.start_ts < ?2",
                params![st, en],
                |r| r.get(0),
            )
            .unwrap_or(0);
        sum >= 60
    }

    pub fn list_notifications(&self) -> Result<Vec<AppNotification>, String> {
        let today = Local::now().date_naive();
        let now_ts = chrono::Utc::now().timestamp();

        let read_ids: std::collections::HashSet<String> = {
            let conn = self.conn.lock();
            let mut stmt = conn
                .prepare("SELECT id FROM notification_reads")
                .map_err(|e| e.to_string())?;
            let out = stmt
                .query_map([], |r| r.get::<_, String>(0))
                .map_err(|e| e.to_string())?
                .flatten()
                .collect();
            out
        };

        let mut items: Vec<AppNotification> = Vec::new();
        let mut push_wrapped = |kind: &str, offset: i32, title_prefix: &str| {
            let (k, sd, ed, pkey, plabel) = resolve_wrapped_bounds(kind, offset, today);
            if !self.period_has_activity(sd, ed) {
                return;
            }
            let id = format!("wrapped:{k}:{pkey}");
            if items.iter().any(|x| x.id == id) {
                return;
            }
            let read = read_ids.contains(&id);
            items.push(AppNotification {
                id,
                kind: "wrapped".to_string(),
                title: format!("{title_prefix}: {plabel}"),
                message: "Kliknij, aby otworzyć podsumowanie PulseDesk Wrapped ze statystykami, top aplikacjami i Twoim profilem.".to_string(),
                period_kind: Some(k),
                period_offset: Some(offset),
                created_ts: now_ts,
                read,
            });
        };

        // 1. Weekly Wrapped: on Sunday notify about this week (ending today); also include last completed week if active
        if today.weekday() == chrono::Weekday::Sun {
            push_wrapped("weekly", 0, "Raport tygodniowy gotowy");
        }
        push_wrapped("weekly", -1, "Podsumowanie zeszłego tygodnia");

        // 2. Monthly Wrapped: last day of month for current month + last completed month
        let tomorrow = today + Duration::days(1);
        if tomorrow.month() != today.month() {
            push_wrapped("monthly", 0, "Raport miesięczny gotowy");
        }
        push_wrapped("monthly", -1, "Podsumowanie zeszłego miesiąca");

        // 3. Yearly Wrapped: in December notify about current year + previous completed year
        if today.month() == 12 {
            push_wrapped("yearly", 0, "Podsumowanie roku (Wrapped)");
        }
        push_wrapped("yearly", -1, "Raport roczny (Wrapped)");

        Ok(items)
    }

    pub fn mark_notification_read(&self, id: &str) -> Result<(), String> {
        let now_ts = chrono::Utc::now().timestamp();
        let conn = self.conn.lock();
        conn.execute(
            "INSERT OR REPLACE INTO notification_reads (id, read_ts) VALUES (?1, ?2)",
            params![id, now_ts],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn mark_all_notifications_read(&self, ids: &[String]) -> Result<(), String> {
        let now_ts = chrono::Utc::now().timestamp();
        let mut conn = self.conn.lock();
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        for id in ids {
            tx.execute(
                "INSERT OR REPLACE INTO notification_reads (id, read_ts) VALUES (?1, ?2)",
                params![id, now_ts],
            )
            .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    }

    // ==================== EXPORT / BACKUP ====================

    pub fn export_sessions_csv(
        &self,
        start_date_str: &str,
        end_date_str: &str,
    ) -> Result<String, String> {
        let (start_date, end_date) = parse_date_bounds(start_date_str, end_date_str)?;
        let (start_ts, end_ts) = date_range_to_timestamps(start_date, end_date);
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare(
                "SELECT a.display_name, a.exe_name, a.source, c.name, s.window_title, s.start_ts, s.end_ts, s.duration_sec
                 FROM sessions s
                 JOIN apps a ON a.id = s.app_id
                 JOIN categories c ON c.id = a.category_id
                 WHERE s.is_afk = 0 AND s.end_ts > ?1 AND s.start_ts < ?2
                 ORDER BY s.start_ts ASC",
            )
            .map_err(|e| e.to_string())?;

        let mut csv = String::from("app,exe,source,category,window_title,start_local,end_local,duration_sec\n");
        let rows = stmt
            .query_map(params![start_ts, end_ts], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, i64>(5)?,
                    r.get::<_, i64>(6)?,
                    r.get::<_, i64>(7)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        for row in rows {
            let (app, exe, src, cat, title, st, en, dur) = row.map_err(|e| e.to_string())?;
            let st_str = Local
                .timestamp_opt(st, 0)
                .single()
                .map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
                .unwrap_or_default();
            let en_str = Local
                .timestamp_opt(en, 0)
                .single()
                .map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
                .unwrap_or_default();
            csv.push_str(&format!(
                "{},{},{},{},{},{},{},{}\n",
                csv_escape(&app),
                csv_escape(&exe),
                csv_escape(&src),
                csv_escape(&cat),
                csv_escape(&title),
                st_str,
                en_str,
                dur
            ));
        }
        Ok(csv)
    }
}

fn resolve_wrapped_bounds(
    period_kind: &str,
    offset: i32,
    today: NaiveDate,
) -> (String, NaiveDate, NaiveDate, String, String) {
    let months_pl = [
        "Styczeń",
        "Luty",
        "Marzec",
        "Kwiecień",
        "Maj",
        "Czerwiec",
        "Lipiec",
        "Sierpień",
        "Wrzesień",
        "Październik",
        "Listopad",
        "Grudzień",
    ];
    let months_short = [
        "sty", "lut", "mar", "kwi", "maj", "cze", "lip", "sie", "wrz", "paź", "lis", "gru",
    ];

    match period_kind {
        "monthly" => {
            let total_months = today.year() * 12 + (today.month0() as i32) + offset;
            let year = total_months.div_euclid(12);
            let month0 = total_months.rem_euclid(12) as u32;
            let month = month0 + 1;
            let start = NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(today);
            let next_m_total = total_months + 1;
            let next_start = NaiveDate::from_ymd_opt(
                next_m_total.div_euclid(12),
                (next_m_total.rem_euclid(12) as u32) + 1,
                1,
            )
            .unwrap_or(start + Duration::days(30));
            let end = next_start - Duration::days(1);
            let key = format!("{year:04}-{month:02}");
            let label = format!("{} {year}", months_pl[month0 as usize]);
            ("monthly".to_string(), start, end, key, label)
        }
        "yearly" => {
            let year = today.year() + offset;
            let start = NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or(today);
            let end = NaiveDate::from_ymd_opt(year, 12, 31).unwrap_or(today);
            let key = format!("{year:04}");
            let label = format!("Rok {year}");
            ("yearly".to_string(), start, end, key, label)
        }
        _ => {
            let days_from_mon = today.weekday().num_days_from_monday() as i64;
            let cur_mon = today - Duration::days(days_from_mon);
            let start = cur_mon + Duration::days(offset as i64 * 7);
            let end = start + Duration::days(6);
            let iso = start.iso_week();
            let key = format!("{:04}-W{:02}", iso.year(), iso.week());
            let label = format!(
                "Tydzień {} ({} {} – {} {})",
                iso.week(),
                start.day(),
                months_short[start.month0() as usize],
                end.day(),
                months_short[end.month0() as usize]
            );
            ("weekly".to_string(), start, end, key, label)
        }
    }
}

fn merge_intervals_duration(mut intervals: Vec<(i64, i64)>) -> i64 {
    if intervals.is_empty() {
        return 0;
    }
    intervals.sort_unstable_by_key(|&(s, _)| s);
    let mut total = 0i64;
    let mut cur_s = intervals[0].0;
    let mut cur_e = intervals[0].1;
    for (s, e) in intervals.into_iter().skip(1) {
        if s <= cur_e {
            cur_e = cur_e.max(e);
        } else {
            total += (cur_e - cur_s).max(0);
            cur_s = s;
            cur_e = e;
        }
    }
    total += (cur_e - cur_s).max(0);
    total
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub fn parse_date_bounds(start_str: &str, end_str: &str) -> Result<(NaiveDate, NaiveDate), String> {
    let s = NaiveDate::parse_from_str(start_str, "%Y-%m-%d")
        .map_err(|e| format!("Błędna data początkowa '{start_str}': {e}"))?;
    let e = NaiveDate::parse_from_str(end_str, "%Y-%m-%d")
        .map_err(|e| format!("Błędna data końcowa '{end_str}': {e}"))?;
    if s <= e {
        Ok((s, e))
    } else {
        Ok((e, s))
    }
}

pub fn date_range_to_timestamps(start: NaiveDate, end: NaiveDate) -> (i64, i64) {
    let start_naive = start.and_hms_opt(0, 0, 0).unwrap();
    let end_naive = (end + Duration::days(1)).and_hms_opt(0, 0, 0).unwrap();
    let start_ts = Local
        .from_local_datetime(&start_naive)
        .earliest()
        .map(|d| d.timestamp())
        .unwrap_or(0);
    let end_ts = Local
        .from_local_datetime(&end_naive)
        .earliest()
        .map(|d| d.timestamp())
        .unwrap_or(i64::MAX);
    (start_ts, end_ts)
}

fn split_interval_by_local_day(start_ts: i64, end_ts: i64) -> Vec<(String, i64)> {
    let mut out = Vec::new();
    let mut cur = start_ts;
    while cur < end_ts {
        let Some(dt) = Local.timestamp_opt(cur, 0).single() else {
            break;
        };
        let next_day_naive = (dt.date_naive() + Duration::days(1))
            .and_hms_opt(0, 0, 0)
            .unwrap();
        let next_boundary = Local
            .from_local_datetime(&next_day_naive)
            .earliest()
            .map(|d| d.timestamp())
            .unwrap_or(end_ts)
            .max(cur + 1);
        let seg_end = end_ts.min(next_boundary);
        out.push((dt.date_naive().format("%Y-%m-%d").to_string(), seg_end - cur));
        cur = seg_end;
    }
    out
}

fn split_interval_by_local_hour(start_ts: i64, end_ts: i64) -> Vec<(String, u32, usize, i64)> {
    let mut out = Vec::new();
    let mut cur = start_ts;
    while cur < end_ts {
        let Some(dt) = Local.timestamp_opt(cur, 0).single() else {
            break;
        };
        let secs_into_hour = (dt.minute() * 60 + dt.second()) as i64;
        let next_hour = (cur + (3600 - secs_into_hour)).max(cur + 1);
        let seg_end = end_ts.min(next_hour);
        let wd = dt.weekday().num_days_from_monday() as usize;
        out.push((
            dt.date_naive().format("%Y-%m-%d").to_string(),
            dt.hour(),
            wd,
            seg_end - cur,
        ));
        cur = seg_end;
    }
    out
}

#[cfg(test)]
mod tests {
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
}
