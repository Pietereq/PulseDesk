//! Schemat bazy, migracje i dane domyślne.

use super::*;

impl Database {
    pub(super) fn migrate(&self) -> Result<(), String> {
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
        for sql in [
            // Odcinki jednej wizyty przerwanej szybkim Alt+Tab mają wspólne visit_id
            "ALTER TABLE sessions ADD COLUMN visit_id INTEGER",
            "ALTER TABLE apps ADD COLUMN category_confirmed INTEGER NOT NULL DEFAULT 0",
            "ALTER TABLE apps ADD COLUMN hide_titles INTEGER NOT NULL DEFAULT 0",
        ] {
            let _ = conn.execute(sql, []);
        }
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS title_usage (
                session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
                title TEXT NOT NULL,
                seconds INTEGER NOT NULL,
                PRIMARY KEY (session_id, title)
            ) WITHOUT ROWID;

            CREATE TABLE IF NOT EXISTS away_periods (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                start_ts INTEGER NOT NULL,
                end_ts INTEGER NOT NULL,
                status TEXT NOT NULL DEFAULT 'pending'
            );",
        )
        .map_err(|e| format!("Błąd migracji SQLite: {e}"))?;

        Ok(())
    }

    pub(super) fn seed_defaults(&self) -> Result<(), String> {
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
}
