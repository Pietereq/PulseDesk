//! Pomocnicze funkcje dat i przedziałów czasu.

use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone, Timelike};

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

pub fn split_interval_by_local_day(start_ts: i64, end_ts: i64) -> Vec<(String, i64)> {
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

pub fn split_interval_by_local_hour(start_ts: i64, end_ts: i64) -> Vec<(String, u32, usize, i64)> {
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
