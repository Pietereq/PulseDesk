//! Przypomnienia, cele i limity.

use super::*;

impl Database {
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

        // Map (target_type, target_key, day_str) -> seconds
        let mut by_group: HashMap<(String, String), i64> = HashMap::new();
        let mut by_cat: HashMap<(String, String), i64> = HashMap::new();
        let mut by_app: HashMap<(String, String), i64> = HashMap::new();

        let meta = load_app_meta(&conn)?;
        for seg in load_segments(&conn, range_start_ts, range_end_ts)? {
            let Some(m) = meta.get(&seg.app_id) else { continue };
            for (day, sec) in split_interval_by_local_day(seg.start, seg.end) {
                *by_group.entry((m.group.clone(), day.clone())).or_insert(0) += sec;
                *by_cat.entry((m.slug.clone(), day.clone())).or_insert(0) += sec;
                *by_app.entry((m.app_key.clone(), day)).or_insert(0) += sec;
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
}
