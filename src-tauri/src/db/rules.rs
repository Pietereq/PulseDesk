//! Ustawienia, kategorie i reguły.

use super::*;

impl Database {
    // ==================== SETTINGS ====================

    pub fn get_settings(&self) -> AppSettings {
        let conn = self.conn.lock();
        let raw: Option<String> = conn
            .query_row(
                "SELECT value_json FROM settings WHERE key = 'app_settings'",
                [],
                |r| r.get(0),
            )
            .optional()
            .unwrap_or(None);
        raw.and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), String> {
        let conn = self.conn.lock();
        let json = serde_json::to_string(settings).map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO settings (key, value_json) VALUES ('app_settings', ?1)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
            params![json],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    // ==================== CATEGORIES & RULES ====================

    pub fn list_categories(&self) -> Result<Vec<Category>, String> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare("SELECT id, slug, name, group_type, color, icon, sort_order FROM categories ORDER BY sort_order ASC, id ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(Category {
                    id: r.get(0)?,
                    slug: r.get(1)?,
                    name: r.get(2)?,
                    group_type: r.get(3)?,
                    color: r.get(4)?,
                    icon: r.get(5)?,
                    sort_order: r.get(6)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn get_category_id_by_slug(&self, slug: &str) -> i64 {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT id FROM categories WHERE slug = ?1",
            params![slug],
            |r| r.get(0),
        )
        .unwrap_or_else(|_| {
            conn.query_row("SELECT id FROM categories ORDER BY id ASC LIMIT 1", [], |r| r.get(0))
                .unwrap_or(1)
        })
    }

    pub fn create_category(
        &self,
        name: &str,
        group_type: &str,
        color: &str,
        icon: &str,
    ) -> Result<Category, String> {
        let conn = self.conn.lock();
        let slug_base: String = name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let slug = format!("custom-{}-{}", slug_base.trim_matches('-'), chrono::Utc::now().timestamp());
        let max_order: i64 = conn
            .query_row("SELECT COALESCE(MAX(sort_order), 50) FROM categories", [], |r| r.get(0))
            .unwrap_or(50);
        conn.execute(
            "INSERT INTO categories (slug, name, group_type, color, icon, sort_order) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![slug, name, group_type, color, icon, max_order + 1],
        )
        .map_err(|e| e.to_string())?;
        let id = conn.last_insert_rowid();
        Ok(Category {
            id,
            slug,
            name: name.to_string(),
            group_type: group_type.to_string(),
            color: color.to_string(),
            icon: icon.to_string(),
            sort_order: max_order + 1,
        })
    }

    pub fn list_rules(&self) -> Result<Vec<CategoryRule>, String> {
        let conn = self.conn.lock();
        let mut stmt = conn
            .prepare("SELECT id, match_type, pattern, category_id, override_display_name, priority, enabled FROM category_rules ORDER BY priority DESC, id ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                Ok(CategoryRule {
                    id: r.get(0)?,
                    match_type: r.get(1)?,
                    pattern: r.get(2)?,
                    category_id: r.get(3)?,
                    override_display_name: r.get(4)?,
                    priority: r.get(5)?,
                    enabled: r.get::<_, i64>(6)? != 0,
                    present_on_pc: false,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn upsert_rule(
        &self,
        id: Option<i64>,
        match_type: &str,
        pattern: &str,
        category_id: i64,
        override_display_name: Option<String>,
        priority: i64,
        enabled: bool,
    ) -> Result<i64, String> {
        let conn = self.conn.lock();
        if let Some(rule_id) = id {
            conn.execute(
                "UPDATE category_rules SET match_type=?1, pattern=?2, category_id=?3, override_display_name=?4, priority=?5, enabled=?6 WHERE id=?7",
                params![match_type, pattern, category_id, override_display_name, priority, enabled as i64, rule_id],
            )
            .map_err(|e| e.to_string())?;
            Ok(rule_id)
        } else {
            conn.execute(
                "INSERT INTO category_rules (match_type, pattern, category_id, override_display_name, priority, enabled) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![match_type, pattern, category_id, override_display_name, priority, enabled as i64],
            )
            .map_err(|e| e.to_string())?;
            Ok(conn.last_insert_rowid())
        }
    }

    pub fn delete_rule(&self, id: i64) -> Result<(), String> {
        let conn = self.conn.lock();
        conn.execute("DELETE FROM category_rules WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_value(&self, key: &str) -> Option<String> {
        self.conn
            .lock()
            .query_row("SELECT value_json FROM settings WHERE key = ?1", params![key], |r| r.get(0))
            .optional()
            .unwrap_or(None)
    }

    pub fn set_value(&self, key: &str, value: Option<&str>) -> Result<(), String> {
        let conn = self.conn.lock();
        match value {
            Some(v) => conn.execute(
                "INSERT INTO settings (key, value_json) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
                params![key, v],
            ),
            None => conn.execute("DELETE FROM settings WHERE key = ?1", params![key]),
        }
        .map(|_| ())
        .map_err(|e| e.to_string())
    }
}
