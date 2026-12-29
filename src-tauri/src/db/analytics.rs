//! Zapytania analityczne.

use super::*;

impl Database {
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

        let meta = load_app_meta(&conn)?;
        let sum_productivity = |segs: &[segments::Segment]| -> i64 {
            segs.iter()
                .filter(|s| meta.get(&s.app_id).is_some_and(|m| m.group == "productivity"))
                .map(|s| s.seconds())
                .sum()
        };

        let prev = load_segments(&conn, prev_start_ts, prev_end_ts)?;
        let previous_period_seconds: i64 = prev.iter().map(|s| s.seconds()).sum();
        let previous_productivity_seconds = sum_productivity(&prev);

        let segs = load_segments(&conn, start_ts, end_ts)?;
        let total_seconds: i64 = segs.iter().map(|s| s.seconds()).sum();
        let productivity_seconds = sum_productivity(&segs);

        // Wizyta = ciągła praca w jednej aplikacji, także gdy przerwał ją szybki Alt+Tab
        let mut visits: HashMap<i64, (i64, bool)> = HashMap::new();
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

        for seg in &segs {
            let Some(m) = meta.get(&seg.app_id) else { continue };
            let (gtype, dur) = (&m.group, seg.seconds());
            let visit = visits.entry(seg.visit_id).or_insert((0, gtype == "productivity"));
            visit.0 += dur;

            cat_totals
                .entry(m.category_id)
                .and_modify(|e| e.4 += dur)
                .or_insert_with(|| {
                    (m.slug.clone(), m.category_name.clone(), gtype.clone(), m.color.clone(), dur)
                });
            *group_totals.entry(gtype.clone()).or_insert(0) += dur;

            // Split across local days
            for (day_str, day_sec) in split_interval_by_local_day(seg.start, seg.end) {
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

        let longest_session_seconds = visits.values().map(|v| v.0).max().unwrap_or(0);
        let deep_work_blocks = visits.values().filter(|v| v.1 && v.0 >= 1500).count() as i64;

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
            let apps_ratio = (apps_sec as f64 / total_seconds.max(1) as f64).min(1.0);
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
                percentage: if total_seconds > 0 {
                    (seconds as f64 / total_seconds as f64) * 100.0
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
                        percentage: if total_seconds > 0 {
                            (sec as f64 / total_seconds as f64) * 100.0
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

        #[derive(Default, Clone)]
        struct Usage {
            range: i64,
            all_time: i64,
            visits: HashMap<i64, i64>,
        }
        let mut usage: HashMap<i64, Usage> = HashMap::new();
        for seg in load_segments(&conn, 0, i64::MAX)? {
            let u = usage.entry(seg.app_id).or_default();
            u.all_time += seg.seconds();
            let in_range = seg.end.min(end_ts) - seg.start.max(start_ts);
            if in_range > 0 {
                u.range += in_range;
                *u.visits.entry(seg.visit_id).or_insert(0) += in_range;
            }
        }

        let mut stmt = conn
            .prepare(
                "SELECT
                    a.id, a.app_key, a.display_name, a.exe_name, a.exe_path, a.source,
                    a.external_id, a.icon_file, a.cover_file,
                    c.id, c.name, c.color, c.group_type,
                    a.last_seen_ts, a.category_confirmed, a.hide_titles
                 FROM apps a
                 JOIN categories c ON c.id = a.category_id
                 WHERE a.is_ignored = 0",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map([], |r| {
                let app_id: i64 = r.get(0)?;
                let u = usage.get(&app_id).cloned().unwrap_or_default();
                let sessions = u.visits.len() as i64;
                Ok(AppStatsRow {
                    app_id,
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
                    range_seconds: u.range,
                    all_time_seconds: u.all_time,
                    session_count: sessions,
                    avg_session_seconds: if sessions > 0 { u.range / sessions } else { 0 },
                    longest_session_seconds: u.visits.values().copied().max().unwrap_or(0),
                    last_seen_ts: r.get(13)?,
                    category_confirmed: r.get(14)?,
                    hide_titles: r.get(15)?,
                })
            })
            .map_err(|e| e.to_string())?;

        let mut list = Vec::new();
        for r in rows {
            let item = r.map_err(|e| e.to_string())?;
            if item.all_time_seconds == 0 && !matches!(item.source.as_str(), "steam" | "epic" | "riot") {
                continue;
            }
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

        list.sort_by(|a, b| {
            b.range_seconds
                .cmp(&a.range_seconds)
                .then(b.all_time_seconds.cmp(&a.all_time_seconds))
                .then_with(|| a.display_name.cmp(&b.display_name))
        });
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

        let meta = load_app_meta(&conn)?;
        let mut day_sec: HashMap<String, i64> = HashMap::new();
        for seg in load_segments(&conn, start_ts, end_ts)? {
            if category_id.is_some_and(|c| meta.get(&seg.app_id).map(|m| m.category_id) != Some(c))
                || app_id.is_some_and(|a| a != seg.app_id)
            {
                continue;
            }
            for (day, sec) in split_interval_by_local_day(seg.start, seg.end) {
                *day_sec.entry(day).or_insert(0) += sec;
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

        let mut hour_sec = [0i64; 24];
        let mut hour_sessions = [0i64; 24];
        let mut weekday_sec = [0i64; 7];
        let mut active_dates: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut weekday_dates: [std::collections::HashSet<String>; 7] = Default::default();
        let mut total_seconds: i64 = 0;

        let meta = load_app_meta(&conn)?;
        let mut hour_visits: std::collections::HashSet<(u32, i64)> = std::collections::HashSet::new();
        for seg in load_segments(&conn, start_ts, end_ts)? {
            if category_id.is_some_and(|c| meta.get(&seg.app_id).map(|m| m.category_id) != Some(c))
                || app_id.is_some_and(|a| a != seg.app_id)
            {
                continue;
            }
            total_seconds += seg.seconds();
            for (day, hour, weekday, sec) in split_interval_by_local_hour(seg.start, seg.end) {
                hour_sec[hour as usize] += sec;
                weekday_sec[weekday] += sec;
                active_dates.insert(day.clone());
                weekday_dates[weekday].insert(day);
                if hour_visits.insert((hour, seg.visit_id)) {
                    hour_sessions[hour as usize] += 1;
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
                "WITH part AS (
                     SELECT id, window_title, MIN(end_ts, ?3) - MAX(start_ts, ?2) AS sec,
                            (SELECT SUM(seconds) FROM title_usage t WHERE t.session_id = s.id) AS known
                     FROM sessions s
                     WHERE app_id = ?1 AND is_afk = 0 AND is_background = 0
                       AND end_ts > ?2 AND start_ts < ?3
                 ), split AS (
                     SELECT p.id, t.title AS wt, p.sec * 1.0 * t.seconds / p.known AS sec
                     FROM part p JOIN title_usage t ON t.session_id = p.id
                     UNION ALL
                     -- starsze sesje mają tylko jeden tytuł
                     SELECT id, TRIM(window_title), sec FROM part WHERE known IS NULL
                 )
                 SELECT wt, CAST(ROUND(SUM(sec)) AS INTEGER) AS total, COUNT(DISTINCT id)
                 FROM split
                 WHERE wt != ''
                 GROUP BY wt
                 ORDER BY total DESC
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
}
