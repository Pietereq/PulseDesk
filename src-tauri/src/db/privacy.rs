//! Ukrywanie tytułów, usuwanie starej historii i nieobecności.

use super::*;

const DAY_SEC: i64 = 86_400;
const AWAY_KEEP_SEC: i64 = 2 * DAY_SEC;

impl Database {
    /// Włączenie ukrywania kasuje też tytuły zapisane wcześniej.
    pub fn set_titles_hidden(&self, app_id: i64, hidden: bool) -> Result<(), String> {
        let mut conn = self.conn.lock();
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        tx.execute("UPDATE apps SET hide_titles = ?1 WHERE id = ?2", params![hidden, app_id])
            .map_err(|e| e.to_string())?;
        if hidden {
            tx.execute(
                "DELETE FROM title_usage WHERE session_id IN (SELECT id FROM sessions WHERE app_id = ?1)",
                params![app_id],
            )
            .map_err(|e| e.to_string())?;
            tx.execute("UPDATE sessions SET window_title = '' WHERE app_id = ?1", params![app_id])
                .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())
    }

    pub fn count_older_than(&self, days: u32, now: i64) -> Result<i64, String> {
        if days == 0 {
            return Ok(0);
        }
        self.conn
            .lock()
            .query_row(
                "SELECT COUNT(*) FROM sessions WHERE end_ts < ?1",
                params![now - days as i64 * DAY_SEC],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())
    }

    pub fn delete_older_than(&self, days: u32, now: i64) -> Result<usize, String> {
        if days == 0 {
            return Ok(0);
        }
        self.conn
            .lock()
            .execute("DELETE FROM sessions WHERE end_ts < ?1", params![now - days as i64 * DAY_SEC])
            .map_err(|e| e.to_string())
    }

    pub fn add_away_period(&self, start_ts: i64, end_ts: i64) -> Result<i64, String> {
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO away_periods (start_ts, end_ts) VALUES (?1, ?2)",
            params![start_ts, end_ts],
        )
        .map_err(|e| e.to_string())?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_pending_away(&self, now: i64) -> Result<Vec<AwayPeriod>, String> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare(
                "SELECT id, start_ts, end_ts FROM away_periods
                 WHERE status = 'pending' AND end_ts >= ?1 ORDER BY end_ts DESC LIMIT 10",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![now - AWAY_KEEP_SEC], |r| {
                Ok(AwayPeriod { id: r.get(0)?, start_ts: r.get(1)?, end_ts: r.get(2)? })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
    }

    /// `None` odrzuca nieobecność, `Some((nazwa, kategoria))` dopisuje ją do historii.
    pub fn resolve_away(&self, id: i64, activity: Option<(&str, i64)>) -> Result<(), String> {
        let period: Option<(i64, i64)> = self
            .conn
            .lock()
            .query_row(
                "SELECT start_ts, end_ts FROM away_periods WHERE id = ?1 AND status = 'pending'",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let (start, end) = period.ok_or("Na tę nieobecność już odpowiedziano.")?;
        if let Some((name, category_id)) = activity {
            let name = name.trim();
            if name.is_empty() {
                return Err("Wpisz, co robiłeś.".into());
            }
            let key = format!("away:{}", name.to_lowercase());
            let (app_id, ..) =
                self.ensure_app(&key, name, "poza komputerem", None, "manual", None, None, None, category_id, end)?;
            self.add_manual_session(app_id, "", start, end - start)?;
        }
        self.conn
            .lock()
            .execute(
                "UPDATE away_periods SET status = ?1 WHERE id = ?2",
                params![if activity.is_some() { "saved" } else { "discarded" }, id],
            )
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}
