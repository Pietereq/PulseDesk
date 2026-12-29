//! Eksport do CSV.

use super::*;

impl Database {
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
                 WHERE s.is_afk = 0 AND s.is_background = 0 AND a.is_ignored = 0 AND s.end_ts > ?1 AND s.start_ts < ?2
                 ORDER BY s.start_ts ASC",
            )
            .map_err(|e| e.to_string())?;

        let mut csv = String::from("\u{feff}app,exe,source,category,window_title,start_local,end_local,duration_sec\n");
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

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains(['\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}
