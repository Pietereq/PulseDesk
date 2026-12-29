//! Rozłączne odcinki czasu: każda sekunda należy do dokładnie jednej sesji.

use std::collections::BinaryHeap;

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Segment {
    pub session_id: i64,
    pub visit_id: i64,
    pub app_id: i64,
    pub start: i64,
    pub end: i64,
}

impl Segment {
    pub fn seconds(&self) -> i64 {
        self.end - self.start
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Row {
    // Kolejność pól = pierwszeństwo: wpis ręczny, potem sesja rozpoczęta później.
    manual: bool,
    start: i64,
    session_id: i64,
    end: i64,
    visit_id: i64,
    app_id: i64,
}

pub(super) struct AppMeta {
    pub app_key: String,
    pub category_id: i64,
    pub slug: String,
    pub category_name: String,
    pub group: String,
    pub color: String,
}

/// Odcinki użytkowania w zakresie, bez AFK, tła i aplikacji wykluczonych.
pub(super) fn load_segments(conn: &Connection, from: i64, to: i64) -> Result<Vec<Segment>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT s.id, COALESCE(s.visit_id, s.id), s.app_id, s.start_ts, s.end_ts,
                    COALESCE(s.sub_context, '') = 'manual'
             FROM sessions s
             JOIN apps a ON a.id = s.app_id
             WHERE s.is_afk = 0 AND s.is_background = 0 AND a.is_ignored = 0
               AND s.end_ts > ?1 AND s.start_ts < ?2 AND s.end_ts > s.start_ts
             ORDER BY s.start_ts, s.id",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![from, to], |r| {
            Ok(Row {
                session_id: r.get(0)?,
                visit_id: r.get(1)?,
                app_id: r.get(2)?,
                start: r.get(3)?,
                end: r.get(4)?,
                manual: r.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(resolve(rows)
        .into_iter()
        .filter_map(|mut s| {
            s.start = s.start.max(from);
            s.end = s.end.min(to);
            (s.end > s.start).then_some(s)
        })
        .collect())
}

fn resolve(rows: Vec<Row>) -> Vec<Segment> {
    let mut out: Vec<Segment> = Vec::with_capacity(rows.len());
    let mut open: BinaryHeap<Row> = BinaryHeap::new();
    let mut cur = i64::MIN;
    for row in rows {
        advance(&mut open, &mut out, &mut cur, row.start);
        open.push(row);
    }
    advance(&mut open, &mut out, &mut cur, i64::MAX);
    out
}

fn advance(open: &mut BinaryHeap<Row>, out: &mut Vec<Segment>, cur: &mut i64, until: i64) {
    while *cur < until {
        while open.peek().is_some_and(|r| r.end <= *cur) {
            open.pop();
        }
        let Some(top) = open.peek() else {
            *cur = until;
            break;
        };
        let start = (*cur).max(top.start);
        let end = top.end.min(until);
        match out.last_mut() {
            Some(l) if l.session_id == top.session_id && l.end == start => l.end = end,
            _ => out.push(Segment {
                session_id: top.session_id,
                visit_id: top.visit_id,
                app_id: top.app_id,
                start,
                end,
            }),
        }
        *cur = end;
    }
}

pub(super) fn load_app_meta(conn: &Connection) -> Result<HashMap<i64, AppMeta>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT a.id, a.app_key, c.id, c.slug, c.name, c.group_type, c.color
             FROM apps a JOIN categories c ON c.id = a.category_id",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                AppMeta {
                    app_key: r.get(1)?,
                    category_id: r.get(2)?,
                    slug: r.get(3)?,
                    category_name: r.get(4)?,
                    group: r.get(5)?,
                    color: r.get(6)?,
                },
            ))
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
}
