//! Raporty Wrapped i powiadomienia.

use super::*;

impl Database {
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
        let longest_session_app = all_apps
            .iter()
            .filter(|a| a.longest_session_seconds > 0)
            .max_by_key(|a| a.longest_session_seconds)
            .map(|a| a.display_name.clone());
        let completed_kanban_cards = {
            let conn = self.conn.lock();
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

            done_cards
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

    pub(super) fn period_has_activity(&self, start_date: NaiveDate, end_date: NaiveDate) -> bool {
        let (st, en) = date_range_to_timestamps(start_date, end_date);
        let sum: i64 = load_segments(&self.conn.lock(), st, en)
            .map(|v| v.iter().map(|s| s.seconds()).sum())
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
