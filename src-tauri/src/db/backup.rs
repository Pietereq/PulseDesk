//! Kopie zapasowe i przywracanie.

use super::*;

impl Database {
    // ==================== AUTO-BACKUP & RESTORE ====================

    pub fn resolve_backup_dir(settings: &AppSettings) -> PathBuf {
        let custom = settings.auto_backup_dir.trim();
        if !custom.is_empty() {
            return PathBuf::from(custom);
        }
        dirs::document_dir()
            .unwrap_or_else(|| dirs::data_local_dir().unwrap_or_else(|| PathBuf::from(".")))
            .join("PulseDesk Exports")
            .join("AutoBackups")
    }

    pub fn run_auto_backup_if_due(&self, settings: &AppSettings) -> Option<String> {
        if !settings.auto_backup_enabled {
            return None;
        }
        let dir = Self::resolve_backup_dir(settings);
        if std::fs::create_dir_all(&dir).is_err() {
            return None;
        }
        let today = Local::now().format("%Y-%m-%d").to_string();
        let filename = format!("pulsedesk_auto_{today}.db");
        let dest = dir.join(&filename);
        if dest.exists() {
            return None;
        }

        let dest_str = dest.to_string_lossy().to_string();
        {
            let conn = self.conn.lock();
            if conn.execute("VACUUM INTO ?1", params![&dest_str]).is_err() {
                return None;
            }
        }

        // Rotate old auto backups keeping `auto_backup_keep` newest
        let keep = settings.auto_backup_keep.clamp(1, 90) as usize;
        if let Ok(entries) = std::fs::read_dir(&dir) {
            let mut auto_files: Vec<(i64, PathBuf)> = entries
                .flatten()
                .filter_map(|e| {
                    let p = e.path();
                    let name = p.file_name()?.to_string_lossy().to_string();
                    if name.starts_with("pulsedesk_auto_") && name.ends_with(".db") {
                        let mtime = e
                            .metadata()
                            .ok()
                            .and_then(|m| m.modified().ok())
                            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                            .map(|d| d.as_secs() as i64)
                            .unwrap_or(0);
                        Some((mtime, p))
                    } else {
                        None
                    }
                })
                .collect();
            auto_files.sort_by(|a, b| b.0.cmp(&a.0));
            for (_, old_path) in auto_files.into_iter().skip(keep) {
                let _ = std::fs::remove_file(old_path);
            }
        }

        Some(dest_str)
    }

    pub fn create_manual_backup(&self, settings: &AppSettings) -> Result<String, String> {
        let dir = Self::resolve_backup_dir(settings);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let stamp = Local::now().format("%Y%m%d_%H%M%S");
        let out = dir.join(format!("pulsedesk_backup_{stamp}.db"));
        let out_str = out.to_string_lossy().to_string();
        let conn = self.conn.lock();
        conn.execute("VACUUM INTO ?1", params![&out_str])
            .map_err(|e| format!("Nie udało się utworzyć kopii bazy: {e}"))?;
        Ok(out_str)
    }

    pub fn list_backups(&self, settings: &AppSettings) -> Result<Vec<BackupFileInfo>, String> {
        let dir = Self::resolve_backup_dir(settings);
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut out: Vec<BackupFileInfo> = std::fs::read_dir(&dir)
            .map_err(|e| format!("Nie udało się odczytać katalogu kopii: {e}"))?
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                let name = p.file_name()?.to_string_lossy().to_string();
                if !name.ends_with(".db") {
                    return None;
                }
                let meta = e.metadata().ok()?;
                let mtime = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                Some(BackupFileInfo {
                    filename: name,
                    path: p.to_string_lossy().to_string(),
                    size_bytes: meta.len(),
                    modified_ts: mtime,
                })
            })
            .collect();
        out.sort_by(|a, b| b.modified_ts.cmp(&a.modified_ts));
        Ok(out)
    }

    pub fn restore_backup(&self, backup_path: &str, settings: &AppSettings) -> Result<String, String> {
        let src = PathBuf::from(backup_path);
        if !src.exists() {
            return Err("Wybrany plik kopii zapasowej nie istnieje.".into());
        }
        // Kopię sprawdzamy i migrujemy na boku, więc uszkodzony plik nie dotknie bazy.
        let sibling = |ext: &str| PathBuf::from(format!("{}.{ext}", self.db_path.to_string_lossy()));
        let (staged, previous) = (sibling("restore"), sibling("previous"));
        remove_db(&staged);
        let prepared = prepare_restore(&src, &staged);
        if let Err(e) = prepared {
            remove_db(&staged);
            return Err(e);
        }

        let backup_dir = Self::resolve_backup_dir(settings);
        let stamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
        let safety = backup_dir.join(format!("pre_restore_{stamp}.db")).to_string_lossy().to_string();

        let mut conn = self.conn.lock();
        let snapshot = std::fs::create_dir_all(&backup_dir)
            .map_err(|e| e.to_string())
            .and_then(|_| conn.execute("VACUUM INTO ?1", params![&safety]).map_err(|e| e.to_string()))
            .and_then(|_| {
                conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);").map_err(|e| e.to_string())
            });
        if let Err(e) = snapshot {
            remove_db(&staged);
            return Err(format!("Nie udało się zabezpieczyć obecnych danych, więc nic nie zmieniono: {e}"));
        }

        // Połączenie w pamięci zwalnia blokadę pliku na czas podmiany.
        *conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
        remove_db(&previous);
        let swapped = std::fs::rename(&self.db_path, &previous)
            .and_then(|_| {
                remove_sidecars(&self.db_path);
                std::fs::rename(&staged, &self.db_path)
            })
            .map_err(|e| e.to_string())
            .and_then(|_| open_connection(&self.db_path));
        match swapped {
            Ok(c) => {
                *conn = c;
                remove_db(&previous);
                Ok(safety)
            }
            Err(e) => {
                if previous.exists() {
                    remove_db(&self.db_path);
                    let _ = std::fs::rename(&previous, &self.db_path);
                }
                *conn = open_connection(&self.db_path)?;
                remove_db(&staged);
                Err(format!("Nie udało się przywrócić kopii, zostają dotychczasowe dane: {e}"))
            }
        }
    }
}

fn prepare_restore(src: &Path, staged: &Path) -> Result<(), String> {
    std::fs::copy(src, staged).map_err(|e| format!("Nie udało się skopiować kopii zapasowej: {e}"))?;
    {
        let check = Connection::open(staged).map_err(|e| e.to_string())?;
        let ok: String = check
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .map_err(|e| format!("Plik nie jest poprawną bazą SQLite: {e}"))?;
        let categories: i64 = check
            .query_row("SELECT COUNT(*) FROM categories", [], |r| r.get(0))
            .map_err(|e| format!("Kopia nie zawiera danych PulseDesk: {e}"))?;
        if ok != "ok" || categories == 0 {
            return Err("Kopia zapasowa jest uszkodzona lub pusta.".into());
        }
    }
    let db = Database::open(staged.to_path_buf())?;
    let conn = db.conn.lock();
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode = DELETE;")
        .map_err(|e| e.to_string())
}

fn remove_sidecars(db: &Path) {
    for ext in ["-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", db.to_string_lossy()));
    }
}

fn remove_db(db: &Path) {
    let _ = std::fs::remove_file(db);
    remove_sidecars(db);
}
