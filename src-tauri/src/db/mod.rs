use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone};
use parking_lot::Mutex;
use rusqlite::{params, Connection, OptionalExtension};

use crate::models::*;

mod analytics;
mod apps;
mod backup;
mod export;
mod goals;
mod kanban;
mod privacy;
mod rules;
mod schema;
mod segments;
mod sessions;
mod time;
mod wrapped;

use segments::{load_app_meta, load_segments};
pub use time::*;

fn open_connection(path: &Path) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| format!("Nie udało się otworzyć SQLite: {e}"))?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;",
    )
    .map_err(|e| format!("Błąd PRAGMA SQLite: {e}"))?;
    Ok(conn)
}

pub struct Database {
    conn: Mutex<Connection>,
    db_path: PathBuf,
}

impl Database {
    pub fn open(db_path: PathBuf) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Nie udało się utworzyć katalogu bazy: {e}"))?;
        }
        let conn = open_connection(&db_path)?;

        let db = Self {
            conn: Mutex::new(conn),
            db_path,
        };
        db.migrate()?;
        db.seed_defaults()?;
        Ok(db)
    }

    pub fn db_path(&self) -> &Path {
        &self.db_path
    }
}

#[cfg(test)]
pub(crate) mod tests;
