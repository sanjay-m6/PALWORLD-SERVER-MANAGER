//! Debounced, non-blocking persistence of desktop shell preferences in `palworld_manager.db`.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use psm_core::settings;
use psm_database::Database;
use psm_platform::{ClosePolicy, SavedWindowGeometry};

use crate::navigation::Route;
use crate::shell::state::BackgroundPolicy;

/// Minimum wait after the last geometry/preference mutation before flushing to SQLite.
pub const PERSIST_DEBOUNCE: Duration = Duration::from_millis(600);

/// Typed shell preferences loaded from / saved into the existing `settings` table.
#[derive(Debug, Clone, PartialEq)]
pub struct ShellPreferences {
    pub geometry: SavedWindowGeometry,
    pub sidebar_collapsed: bool,
    pub last_route: Option<Route>,
    pub close_policy: ClosePolicy,
    pub background_policy: BackgroundPolicy,
}

impl Default for ShellPreferences {
    fn default() -> Self {
        Self {
            geometry: SavedWindowGeometry::default(),
            sidebar_collapsed: false,
            last_route: Some(Route::Dashboard),
            close_policy: ClosePolicy::ExitManager,
            background_policy: BackgroundPolicy::SubtleArtwork,
        }
    }
}

/// Loads validated shell preferences from an already-opened database.
/// Never fails startup on corrupted individual preference values.
pub fn load_shell_preferences(db: &Database) -> ShellPreferences {
    let get = |key: &str| db.get_setting(key).ok().flatten();
    let w = get(settings::WINDOW_WIDTH);
    let h = get(settings::WINDOW_HEIGHT);
    let x = get(settings::WINDOW_X);
    let y = get(settings::WINDOW_Y);
    let max = get(settings::WINDOW_MAXIMIZED);
    let sidebar_raw = get(settings::SIDEBAR_COLLAPSED);
    let route_raw = get(settings::LAST_ROUTE);
    let close_raw = get(settings::CLOSE_TO_TRAY);
    let bg_raw = get(settings::SHELL_BACKGROUND_POLICY);

    ShellPreferences {
        geometry: SavedWindowGeometry::parse(
            w.as_deref(),
            h.as_deref(),
            x.as_deref(),
            y.as_deref(),
            max.as_deref(),
        ),
        sidebar_collapsed: parse_bool(sidebar_raw.as_deref()),
        last_route: route_raw.as_deref().and_then(Route::from_storage_key),
        close_policy: ClosePolicy::from_bool(parse_bool(close_raw.as_deref())),
        background_policy: bg_raw
            .as_deref()
            .map(BackgroundPolicy::from_storage_key)
            .unwrap_or(BackgroundPolicy::SubtleArtwork),
    }
}

/// Persists shell preferences synchronously (call from `spawn_blocking` or shutdown).
pub fn save_shell_preferences(db: &Database, prefs: &ShellPreferences) -> Result<(), String> {
    db.set_setting(
        settings::WINDOW_WIDTH,
        &format!("{}", prefs.geometry.width.round() as i64),
    )?;
    db.set_setting(
        settings::WINDOW_HEIGHT,
        &format!("{}", prefs.geometry.height.round() as i64),
    )?;
    if let (Some(x), Some(y)) = (prefs.geometry.x, prefs.geometry.y) {
        db.set_setting(settings::WINDOW_X, &format!("{}", x.round() as i64))?;
        db.set_setting(settings::WINDOW_Y, &format!("{}", y.round() as i64))?;
    }
    db.set_setting(
        settings::WINDOW_MAXIMIZED,
        if prefs.geometry.maximized {
            "true"
        } else {
            "false"
        },
    )?;
    db.set_setting(
        settings::SIDEBAR_COLLAPSED,
        if prefs.sidebar_collapsed {
            "true"
        } else {
            "false"
        },
    )?;
    if let Some(key) = prefs.last_route.and_then(Route::storage_key) {
        db.set_setting(settings::LAST_ROUTE, key)?;
    }
    db.set_setting(
        settings::CLOSE_TO_TRAY,
        if prefs.close_policy.as_bool() {
            "true"
        } else {
            "false"
        },
    )?;
    db.set_setting(
        settings::SHELL_BACKGROUND_POLICY,
        prefs.background_policy.storage_key(),
    )?;
    Ok(())
}

/// Schedules a non-blocking write on Tokio's blocking pool.
pub fn spawn_save(db: Arc<Mutex<Database>>, prefs: ShellPreferences) {
    tokio::task::spawn_blocking(move || {
        if let Ok(guard) = db.lock() {
            if let Err(err) = save_shell_preferences(&guard, &prefs) {
                tracing::warn!(error = %err, "Failed persisting shell preferences");
            }
        }
    });
}

/// Debounce coordinator preventing SQLite writes on every resize/move frame.
#[derive(Debug, Default)]
pub struct PersistenceDebouncer {
    dirty_since: Option<Instant>,
}

impl PersistenceDebouncer {
    pub fn mark_dirty(&mut self, now: Instant) {
        self.dirty_since = Some(now);
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty_since.is_some()
    }

    pub fn should_flush(&self, now: Instant) -> bool {
        self.dirty_since
            .is_some_and(|t| now.saturating_duration_since(t) >= PERSIST_DEBOUNCE)
    }

    pub fn clear(&mut self) {
        self.dirty_since = None;
    }
}

fn parse_bool(raw: Option<&str>) -> bool {
    raw.map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "true" | "1"))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_shell_preferences_in_temp_sqlite() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = Database::new(dir.path().join("palworld_manager.db")).expect("db");
        let prefs = ShellPreferences {
            geometry: SavedWindowGeometry {
                width: 1520.0,
                height: 880.0,
                x: Some(100.0),
                y: Some(60.0),
                maximized: true,
            },
            sidebar_collapsed: true,
            last_route: Some(Route::Servers),
            close_policy: ClosePolicy::HideToTray,
            background_policy: BackgroundPolicy::Solid,
        };
        save_shell_preferences(&db, &prefs).expect("save");
        let loaded = load_shell_preferences(&db);
        assert_eq!(loaded, prefs);
    }

    #[test]
    fn debouncer_waits_for_interval_before_flushing() {
        let t0 = Instant::now();
        let mut d = PersistenceDebouncer::default();
        assert!(!d.is_dirty());
        d.mark_dirty(t0);
        assert!(!d.should_flush(t0 + Duration::from_millis(200)));
        assert!(d.should_flush(t0 + PERSIST_DEBOUNCE));
        d.clear();
        assert!(!d.is_dirty());
    }
}
