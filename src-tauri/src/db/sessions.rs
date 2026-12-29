//! Ręczna edycja sesji i zarządzanie aplikacjami.

use super::*;

impl Database {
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
}
