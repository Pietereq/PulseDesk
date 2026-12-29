//! Tablica zadań.

use super::*;

impl Database {
    // ==================== KANBAN (TRELLO-STYLE) ====================

    pub fn get_kanban_board(&self, include_archived: bool) -> Result<Vec<KanbanColumn>, String> {
        let conn = self.conn.lock();
        let mut col_stmt = conn
            .prepare("SELECT id, title, color, position FROM kanban_columns ORDER BY position ASC, id ASC")
            .map_err(|e| e.to_string())?;
        let mut columns: Vec<KanbanColumn> = col_stmt
            .query_map([], |r| {
                Ok(KanbanColumn {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    color: r.get(2)?,
                    position: r.get(3)?,
                    cards: Vec::new(),
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        // Load all subtasks grouped by card_id
        let mut sub_stmt = conn
            .prepare("SELECT id, card_id, title, done, position FROM kanban_subtasks ORDER BY position ASC, id ASC")
            .map_err(|e| e.to_string())?;
        let mut subtasks_map: HashMap<i64, Vec<KanbanSubtask>> = HashMap::new();
        let sub_rows = sub_stmt
            .query_map([], |r| {
                Ok(KanbanSubtask {
                    id: r.get(0)?,
                    card_id: r.get(1)?,
                    title: r.get(2)?,
                    done: r.get::<_, i64>(3)? != 0,
                    position: r.get(4)?,
                })
            })
            .map_err(|e| e.to_string())?;
        for s in sub_rows {
            let sub = s.map_err(|e| e.to_string())?;
            subtasks_map.entry(sub.card_id).or_default().push(sub);
        }

        let card_sql = if include_archived {
            "SELECT id, column_id, title, description, priority, labels_json, due_date, position, archived, tracked_seconds, created_ts, updated_ts FROM kanban_cards ORDER BY position ASC, id ASC"
        } else {
            "SELECT id, column_id, title, description, priority, labels_json, due_date, position, archived, tracked_seconds, created_ts, updated_ts FROM kanban_cards WHERE archived = 0 ORDER BY position ASC, id ASC"
        };
        let mut card_stmt = conn.prepare(card_sql).map_err(|e| e.to_string())?;
        let card_rows = card_stmt
            .query_map([], |r| {
                let id: i64 = r.get(0)?;
                let labels_raw: String = r.get(5)?;
                let labels: Vec<String> = serde_json::from_str(&labels_raw).unwrap_or_default();
                Ok(KanbanCard {
                    id,
                    column_id: r.get(1)?,
                    title: r.get(2)?,
                    description: r.get(3)?,
                    priority: r.get(4)?,
                    labels,
                    due_date: r.get(6)?,
                    position: r.get(7)?,
                    archived: r.get::<_, i64>(8)? != 0,
                    tracked_seconds: r.get::<_, i64>(9).unwrap_or(0),
                    created_ts: r.get(10)?,
                    updated_ts: r.get(11)?,
                    subtasks: Vec::new(),
                })
            })
            .map_err(|e| e.to_string())?;

        for c in card_rows {
            let mut card = c.map_err(|e| e.to_string())?;
            if let Some(subs) = subtasks_map.remove(&card.id) {
                card.subtasks = subs;
            }
            if let Some(col) = columns.iter_mut().find(|col| col.id == card.column_id) {
                col.cards.push(card);
            }
        }

        Ok(columns)
    }

    pub fn create_kanban_column(&self, title: &str, color: &str) -> Result<KanbanColumn, String> {
        let conn = self.conn.lock();
        let next_pos: i64 = conn
            .query_row("SELECT COALESCE(MAX(position) + 1, 0) FROM kanban_columns", [], |r| r.get(0))
            .unwrap_or(0);
        conn.execute(
            "INSERT INTO kanban_columns (title, color, position) VALUES (?1, ?2, ?3)",
            params![title.trim(), color, next_pos],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        Ok(KanbanColumn {
            id,
            title: title.trim().to_string(),
            color: color.to_string(),
            position: next_pos,
            cards: Vec::new(),
        })
    }

    pub fn update_kanban_column(&self, id: i64, title: &str, color: &str) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE kanban_columns SET title = ?1, color = ?2 WHERE id = ?3",
            params![title.trim(), color, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_kanban_column(&self, id: i64) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM kanban_columns WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn create_kanban_card(
        &self,
        column_id: i64,
        title: &str,
        description: &str,
        priority: &str,
        labels: &[String],
        due_date: Option<String>,
    ) -> Result<KanbanCard, String> {
        let conn = self.conn.lock();
        let now = chrono::Utc::now().timestamp();
        let next_pos: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(position) + 1, 0) FROM kanban_cards WHERE column_id = ?1 AND archived = 0",
                params![column_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let labels_json = serde_json::to_string(labels).unwrap_or_else(|_| "[]".into());
        conn.execute(
            "INSERT INTO kanban_cards (column_id, title, description, priority, labels_json, due_date, position, archived, created_ts, updated_ts)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, ?8, ?8)",
            params![column_id, title.trim(), description, priority, labels_json, due_date, next_pos, now],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        Ok(KanbanCard {
            id,
            column_id,
            title: title.trim().to_string(),
            description: description.to_string(),
            priority: priority.to_string(),
            labels: labels.to_vec(),
            due_date,
            position: next_pos,
            archived: false,
            tracked_seconds: 0,
            created_ts: now,
            updated_ts: now,
            subtasks: Vec::new(),
        })
    }

    pub fn add_kanban_card_time(&self, card_id: i64, seconds: i64) -> Result<i64, String> {
        let add = seconds.max(0);
        let conn = self.conn.lock();
        let now = chrono::Utc::now().timestamp();
        conn.execute(
            "UPDATE kanban_cards SET tracked_seconds = tracked_seconds + ?1, updated_ts = ?2 WHERE id = ?3",
            params![add, now, card_id],
        )
        .map_err(|e| e.to_string())?;
        let total: i64 = conn
            .query_row(
                "SELECT tracked_seconds FROM kanban_cards WHERE id = ?1",
                params![card_id],
                |r| r.get(0),
            )
            .unwrap_or(add);
        Ok(total)
    }

    pub fn archive_kanban_card(&self, card_id: i64, archived: bool) -> Result<(), String> {
        let conn = self.conn.lock();
        let now = chrono::Utc::now().timestamp();
        conn.execute(
            "UPDATE kanban_cards SET archived = ?1, updated_ts = ?2 WHERE id = ?3",
            params![archived as i64, now, card_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_kanban_card(
        &self,
        id: i64,
        title: &str,
        description: &str,
        priority: &str,
        labels: &[String],
        due_date: Option<String>,
        archived: bool,
    ) -> Result<(), String> {
        let conn = self.conn.lock();
        let now = chrono::Utc::now().timestamp();
        let labels_json = serde_json::to_string(labels).unwrap_or_else(|_| "[]".into());
        conn.execute(
            "UPDATE kanban_cards SET title=?1, description=?2, priority=?3, labels_json=?4, due_date=?5, archived=?6, updated_ts=?7 WHERE id=?8",
            params![title.trim(), description, priority, labels_json, due_date, archived as i64, now, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn move_kanban_card(
        &self,
        card_id: i64,
        target_column_id: i64,
        target_index: i64,
    ) -> Result<(), String> {
        let mut conn = self.conn.lock();
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        let now = chrono::Utc::now().timestamp();

        // Fetch existing card ids in target column (excluding moved card)
        let mut ids: Vec<i64> = {
            let mut stmt = tx
                .prepare("SELECT id FROM kanban_cards WHERE column_id = ?1 AND archived = 0 AND id != ?2 ORDER BY position ASC, id ASC")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map(params![target_column_id, card_id], |r| r.get(0))
                .map_err(|e| e.to_string())?;
            rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?
        };

        let insert_idx = (target_index.max(0) as usize).min(ids.len());
        ids.insert(insert_idx, card_id);

        for (pos, cid) in ids.iter().enumerate() {
            tx.execute(
                "UPDATE kanban_cards SET column_id = ?1, position = ?2, updated_ts = ?3 WHERE id = ?4",
                params![target_column_id, pos as i64, now, cid],
            )
            .map_err(|e| e.to_string())?;
        }

        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_kanban_card(&self, id: i64) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM kanban_cards WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn add_kanban_subtask(&self, card_id: i64, title: &str) -> Result<KanbanSubtask, String> {
        let conn = self.conn.lock();
        let next_pos: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(position) + 1, 0) FROM kanban_subtasks WHERE card_id = ?1",
                params![card_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        conn.execute(
            "INSERT INTO kanban_subtasks (card_id, title, done, position) VALUES (?1, ?2, 0, ?3)",
            params![card_id, title.trim(), next_pos],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        Ok(KanbanSubtask {
            id,
            card_id,
            title: title.trim().to_string(),
            done: false,
            position: next_pos,
        })
    }

    pub fn toggle_kanban_subtask(&self, id: i64, done: bool) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE kanban_subtasks SET done = ?1 WHERE id = ?2",
            params![done as i64, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_kanban_subtask(&self, id: i64) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM kanban_subtasks WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}
