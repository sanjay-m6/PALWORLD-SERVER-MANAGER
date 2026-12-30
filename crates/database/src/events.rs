use psm_core::models::ServerEvent;
use rusqlite::params;

use crate::Database;

impl Database {
    pub fn insert_server_event(
        &self,
        server_id: i64,
        event_type: &str,
        message: &str,
        details: &str,
    ) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "INSERT INTO server_events (server_id, event_type, message, details, created_at)
             VALUES (?1, ?2, ?3, ?4, datetime('now'))",
            params![server_id, event_type, message, details],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_recent_server_events(
        &self,
        server_id: i64,
        limit: i64,
    ) -> Result<Vec<ServerEvent>, String> {
        let conn = self.get_connection()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, server_id, event_type, message, details, created_at
                 FROM server_events
                 WHERE server_id = ?1
                 ORDER BY id DESC
                 LIMIT ?2",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map([server_id, limit], |row| {
                Ok(ServerEvent {
                    id: row.get(0)?,
                    server_id: row.get(1)?,
                    event_type: row.get(2)?,
                    message: row.get(3)?,
                    details: row.get(4)?,
                    created_at: row.get(5)?,
                })
            })
            .map_err(|e| e.to_string())?;

        Ok(rows.filter_map(|r| r.ok()).collect())
    }
}
