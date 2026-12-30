use psm_core::models::SchedulerTask;
use rusqlite::params;

use crate::Database;

impl Database {
    pub fn get_tasks(&self, server_id: i64) -> Result<Vec<SchedulerTask>, String> {
        let conn = self.get_connection()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, server_id, task_name, task_type, cron_expression, enabled, last_run, next_run, created_at
                 FROM scheduler_tasks WHERE server_id = ?1 ORDER BY id",
            )
            .map_err(|e| e.to_string())?;

        let tasks = stmt
            .query_map([server_id], map_task)
            .map_err(|e| e.to_string())?;

        Ok(tasks.filter_map(|r| r.ok()).collect())
    }

    pub fn get_all_enabled_tasks(&self) -> Result<Vec<SchedulerTask>, String> {
        let conn = self.get_connection()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, server_id, task_name, task_type, cron_expression, enabled, last_run, next_run, created_at
                 FROM scheduler_tasks WHERE enabled = 1",
            )
            .map_err(|e| e.to_string())?;

        let tasks = stmt.query_map([], map_task).map_err(|e| e.to_string())?;
        Ok(tasks.filter_map(|r| r.ok()).collect())
    }

    pub fn create_task(
        &self,
        server_id: i64,
        task_name: &str,
        task_type: &str,
        cron_expression: &str,
    ) -> Result<i64, String> {
        let conn = self.get_connection()?;
        conn.execute(
            "INSERT INTO scheduler_tasks (server_id, task_name, task_type, cron_expression)
             VALUES (?1, ?2, ?3, ?4)",
            params![server_id, task_name, task_type, cron_expression],
        )
        .map_err(|e| e.to_string())?;
        Ok(conn.last_insert_rowid())
    }

    pub fn update_task(
        &self,
        task_id: i64,
        task_name: &str,
        task_type: &str,
        cron_expression: &str,
    ) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "UPDATE scheduler_tasks SET task_name = ?1, task_type = ?2, cron_expression = ?3, next_run = NULL WHERE id = ?4",
            params![task_name, task_type, cron_expression, task_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_task(&self, task_id: i64) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "DELETE FROM scheduler_tasks WHERE id = ?1",
            params![task_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn toggle_task(&self, task_id: i64, enabled: bool) -> Result<(), String> {
        let conn = self.get_connection()?;
        conn.execute(
            "UPDATE scheduler_tasks SET enabled = ?1 WHERE id = ?2",
            params![enabled, task_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }
}

fn map_task(row: &rusqlite::Row<'_>) -> rusqlite::Result<SchedulerTask> {
    Ok(SchedulerTask {
        id: row.get(0)?,
        server_id: row.get(1)?,
        task_name: row.get::<_, String>(2).unwrap_or_default(),
        task_type: row.get::<_, String>(3).unwrap_or_default(),
        cron_expression: row.get::<_, String>(4).unwrap_or_default(),
        enabled: row.get::<_, bool>(5).unwrap_or(true),
        last_run: row.get::<_, Option<String>>(6).ok().flatten(),
        next_run: row.get::<_, Option<String>>(7).ok().flatten(),
        created_at: row.get::<_, String>(8).unwrap_or_default(),
    })
}
