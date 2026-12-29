//! Aplikacje oraz zapis sesji przez tracker.

use super::*;

impl Database {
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

    /// Zwraca `false`, gdy nie ma już tej sesji. Warunek na aplikację i początek chroni
    /// przed nadpisaniem cudzego wiersza o tym samym id po przywróceniu kopii.
    pub fn update_tracked_session(
        &self,
        session_id: i64,
        app_id: i64,
        start_ts: i64,
        end_ts: i64,
        window_title: &str,
        is_fullscreen: bool,
    ) -> Result<bool, String> {
        let conn = self.conn.lock();
        let n = conn
            .execute(
                "UPDATE sessions SET end_ts = ?1, duration_sec = MAX(1, ?1 - start_ts), window_title = ?2, is_fullscreen = ?3
                 WHERE id = ?4 AND app_id = ?5 AND start_ts = ?6",
                params![end_ts, window_title, is_fullscreen as i64, session_id, app_id, start_ts],
            )
            .map_err(|e| e.to_string())?;
        if n > 0 {
            conn.execute(
                "UPDATE apps SET last_seen_ts = MAX(last_seen_ts, ?1) WHERE id = ?2",
                params![end_ts, app_id],
            )
            .ok();
        }
        Ok(n > 0)
    }

    pub fn trim_tracked_session(&self, id: i64, app_id: i64, start_ts: i64, end_ts: i64) -> Result<(), String> {
        self.conn
            .lock()
            .execute(
                "UPDATE sessions SET end_ts = ?1, duration_sec = MAX(1, ?1 - start_ts)
                 WHERE id = ?2 AND app_id = ?3 AND start_ts = ?4 AND end_ts > ?1",
                params![end_ts, id, app_id, start_ts],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    pub fn delete_tracked_session(&self, id: i64, app_id: i64, start_ts: i64) -> Result<(), String> {
        self.conn
            .lock()
            .execute(
                "DELETE FROM sessions WHERE id = ?1 AND app_id = ?2 AND start_ts = ?3",
                params![id, app_id, start_ts],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    pub fn set_session_visit(&self, session_id: i64, visit_id: i64) -> Result<(), String> {
        self.conn
            .lock()
            .execute("UPDATE sessions SET visit_id = ?1 WHERE id = ?2", params![visit_id, session_id])
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    pub fn save_title_usage(&self, session_id: i64, titles: &[(String, i64)]) -> Result<(), String> {
        let mut conn = self.conn.lock();
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        for (title, sec) in titles {
            tx.execute(
                "INSERT INTO title_usage (session_id, title, seconds) VALUES (?1, ?2, ?3)
                 ON CONFLICT(session_id, title) DO UPDATE SET seconds = excluded.seconds",
                params![session_id, title, sec],
            )
            .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())
    }

    /// Czy dla tej aplikacji nie wolno zapisywać tytułów okien.
    pub fn titles_hidden(&self, app_id: i64) -> bool {
        self.conn
            .lock()
            .query_row("SELECT hide_titles FROM apps WHERE id = ?1", params![app_id], |r| r.get(0))
            .unwrap_or(false)
    }

    pub fn set_app_category(&self, app_id: i64, category_id: i64) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE apps SET category_confirmed = 1, category_id = ?1 WHERE id = ?2",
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
            "SELECT id, LOWER(exe_name), LOWER(COALESCE(exe_path, '')), LOWER(display_name), LOWER(source), app_key FROM apps",
        ) {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                ))
            }) {
                for (id, exe, path, name, src, key) in rows.flatten() {
                    let hit = match match_type {
                        "exe" => exe == pat_lo,
                        "path" => path.contains(&pat_lo),
                        "title_contains" => name.contains(&pat_lo) || exe.contains(&pat_lo),
                        "title_regex" => regex::Regex::new(pattern)
                            .map(|re| re.is_match(&name))
                            .unwrap_or(false),
                        "source" => src == pat_lo,
                        "domain" => crate::browser::match_host(&pat_lo, "")
                            .map_or(key == format!("web:{pat_lo}"), |s| s.app_key == key),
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
        load_segments(&self.conn.lock(), start_ts, end_ts)
            .map(|v| v.iter().map(|s| s.seconds()).sum())
            .unwrap_or(0)
    }
}
