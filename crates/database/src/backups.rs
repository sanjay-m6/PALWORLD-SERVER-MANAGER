use std::path::PathBuf;

use psm_core::models::Backup;
use rusqlite::params;

use crate::Database;

impl Database {
    pub fn create_backup(
        &self,
        server_id: i64,
        backup_type: &str,
        file_path: &str,
        size: i64,
        label: Option<&str>,
    ) -> Result<i64, String> {
        let conn = self.get_connection()?;
        conn.execute(
            "INSERT INTO backups (server_id, backup_type, file_path, size, label, status)
             VALUES (?1, ?2, ?3, ?4, ?5, 'completed')",
            params![server_id, backup_type, file_path, size, label],
        )
        .map_err(|e| e.to_string())?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get_backups(&self, server_id: i64) -> Result<Vec<Backup>, String> {
        let conn = self.get_connection()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, server_id, backup_type, file_path, size, includes_configs, includes_saves,
                        verified, created_at, label, notes, is_protected, status, hash
                 FROM backups WHERE server_id = ?1 ORDER BY created_at DESC",
            )
            .map_err(|e| e.to_string())?;

        let backups = stmt
            .query_map([server_id], |row| {
                Ok(Backup {
                    id: row.get(0)?,
                    server_id: row.get(1)?,
                    backup_type: row.get::<_, String>(2).unwrap_or_default(),
                    file_path: PathBuf::from(row.get::<_, String>(3).unwrap_or_default()),
                    size: row.get::<_, i64>(4).unwrap_or(0),
                    includes_configs: row.get::<_, bool>(5).unwrap_or(true),
                    includes_saves: row.get::<_, bool>(6).unwrap_or(true),
                    verified: row.get::<_, bool>(7).unwrap_or(false),
                    created_at: row.get::<_, String>(8).unwrap_or_default(),
                    label: row.get::<_, Option<String>>(9).ok().flatten(),
                    notes: row.get::<_, Option<String>>(10).ok().flatten(),
                    is_protected: row.get::<_, bool>(11).unwrap_or(false),
                    status: row
                        .get::<_, String>(12)
                        .unwrap_or_else(|_| "completed".to_string()),
                    hash: row.get::<_, Option<String>>(13).ok().flatten(),
                })
            })
            .map_err(|e| e.to_string())?;

        Ok(backups.filter_map(|r| r.ok()).collect())
    }

    pub fn delete_backup(&self, backup_id: i64) -> Result<String, String> {
        let conn = self.get_connection()?;
        let (file_path, is_protected): (String, bool) = conn
            .query_row(
                "SELECT file_path, is_protected FROM backups WHERE id = ?1",
                [backup_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(|e| format!("Backup not found: {}", e))?;

        if is_protected {
            return Err(
                "This backup is protected and cannot be deleted. Remove protection first if you're sure you want to delete it."
                    .to_string(),
            );
        }

        conn.execute("DELETE FROM backups WHERE id = ?1", params![backup_id])
            .map_err(|e| e.to_string())?;

        Ok(file_path)
    }

    pub fn set_backup_protected(&self, backup_id: i64, protected: bool) -> Result<(), String> {
        let conn = self.get_connection()?;
        let updated = conn
            .execute(
                "UPDATE backups SET is_protected = ?1 WHERE id = ?2",
                params![protected, backup_id],
            )
            .map_err(|e| e.to_string())?;
        if updated == 0 {
            return Err("Backup not found".to_string());
        }
        Ok(())
    }
}
