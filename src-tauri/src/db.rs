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
            ",
        )
        .map_err(|e| format!("Błąd migracji SQLite: {e}"))?;

        // Idempotent schema upgrade for existing databases: add is_background column
        let _ = conn.execute(
            "ALTER TABLE sessions ADD COLUMN is_background INTEGER NOT NULL DEFAULT 0",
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

        // Previous period total (overlap-safe wall-clock union)
        let previous_period_seconds: i64 = {
            let mut pstmt = conn
                .prepare(
                    "SELECT s.start_ts, s.end_ts
                     FROM sessions s
                     JOIN apps a ON a.id = s.app_id
                     WHERE s.is_afk = 0 AND a.is_ignored = 0 AND s.end_ts > ?1 AND s.start_ts < ?2",
                )
                .map_err(|e| e.to_string())?;
            let ivs: Vec<(i64, i64)> = pstmt
                .query_map(params![prev_start_ts, prev_end_ts], |r| {
                    Ok((r.get::<_, i64>(0)?.max(prev_start_ts), r.get::<_, i64>(1)?.min(prev_end_ts)))
                })
                .map_err(|e| e.to_string())?
                .flatten()
                .filter(|(s, e)| e > s)
                .collect();
            merge_intervals_duration(ivs)
        };

        // Fetch all overlapping sessions for exact day splitting + category breakdown
        let mut stmt = conn
            .prepare(
                "SELECT s.start_ts, s.end_ts, c.id, c.slug, c.name, c.group_type, c.color
                 FROM sessions s
                 JOIN apps a ON a.id = s.app_id
                 JOIN categories c ON c.id = a.category_id
                 WHERE s.is_afk = 0 AND a.is_ignored = 0 AND s.end_ts > ?1 AND s.start_ts < ?2",
            )
            .map_err(|e| e.to_string())?;

        let mut raw_intervals: Vec<(i64, i64)> = Vec::new();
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
                ))
            })
            .map_err(|e| e.to_string())?;

        for row in rows {
            let (s_start, s_end, cid, slug, cname, gtype, ccolor) = row.map_err(|e| e.to_string())?;
            let clamped_start = s_start.max(start_ts);
            let clamped_end = s_end.min(end_ts);
            if clamped_end <= clamped_start {
                continue;
            }
            let dur = clamped_end - clamped_start;
            raw_intervals.push((clamped_start, clamped_end));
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

        Ok(AppDetailResponse {
            app,
            recent_sessions,
            time_of_day,
            daily_history,
        })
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
            "SELECT id, column_id, title, description, priority, labels_json, due_date, position, archived, created_ts, updated_ts FROM kanban_cards ORDER BY position ASC, id ASC"
        } else {
            "SELECT id, column_id, title, description, priority, labels_json, due_date, position, archived, created_ts, updated_ts FROM kanban_cards WHERE archived = 0 ORDER BY position ASC, id ASC"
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
                    created_ts: r.get(9)?,
                    updated_ts: r.get(10)?,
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
            created_ts: now,
            updated_ts: now,
            subtasks: Vec::new(),
        })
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

        let _ = std::fs::remove_file(&tmp);
    }
}
