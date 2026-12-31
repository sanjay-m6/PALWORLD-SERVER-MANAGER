//! Validated Dashboard presentation preferences stored inside `palworld_manager.db`.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use psm_core::settings;
use psm_database::Database;
use psm_theme::Density;

use crate::dashboard::filters::{DashboardLayout, ServerSort};
use crate::dashboard::metrics::ChartTimeRange;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DashboardPreferences {
    pub layout: DashboardLayout,
    pub density: Density,
    pub default_sort: ServerSort,
    pub chart_range: ChartTimeRange,
    pub show_charts: bool,
    pub show_activity: bool,
    pub show_operations: bool,
    pub favorites: BTreeSet<i64>,
}

impl Default for DashboardPreferences {
    fn default() -> Self {
        Self {
            layout: DashboardLayout::Grid,
            density: Density::Comfortable,
            default_sort: ServerSort::Name,
            chart_range: ChartTimeRange::OneMin,
            show_charts: true,
            show_activity: true,
            show_operations: true,
            favorites: BTreeSet::new(),
        }
    }
}

impl DashboardPreferences {
    /// Removes favorite references for servers that no longer exist in inventory.
    pub fn prune_removed_servers(&mut self, valid_ids: &[i64]) {
        self.favorites.retain(|id| valid_ids.contains(id));
    }

    pub fn load(db: &Database) -> Self {
        let get = |k: &str| db.get_setting(k).ok().flatten();
        let layout = get(settings::DASHBOARD_LAYOUT)
            .as_deref()
            .map(DashboardLayout::from_storage_key)
            .unwrap_or(DashboardLayout::Grid);
        let density = match get(settings::DASHBOARD_DENSITY).as_deref() {
            Some("compact") => Density::Compact,
            _ => Density::Comfortable,
        };
        let default_sort = get(settings::DASHBOARD_SORT)
            .as_deref()
            .map(ServerSort::from_storage_key)
            .unwrap_or(ServerSort::Name);
        let chart_range = get(settings::DASHBOARD_CHART_RANGE)
            .as_deref()
            .map(ChartTimeRange::from_storage_key)
            .unwrap_or(ChartTimeRange::OneMin);
        let show_charts = parse_bool_default(get(settings::DASHBOARD_SHOW_CHARTS).as_deref(), true);
        let show_activity =
            parse_bool_default(get(settings::DASHBOARD_SHOW_ACTIVITY).as_deref(), true);
        let show_operations =
            parse_bool_default(get(settings::DASHBOARD_SHOW_OPERATIONS).as_deref(), true);
        let favorites = get(settings::DASHBOARD_FAVORITES)
            .map(|raw| {
                raw.split(',')
                    .filter_map(|p| p.trim().parse::<i64>().ok())
                    .collect::<BTreeSet<i64>>()
            })
            .unwrap_or_default();

        Self {
            layout,
            density,
            default_sort,
            chart_range,
            show_charts,
            show_activity,
            show_operations,
            favorites,
        }
    }

    pub fn save(&self, db: &Database) -> Result<(), String> {
        db.set_setting(settings::DASHBOARD_LAYOUT, self.layout.storage_key())?;
        db.set_setting(
            settings::DASHBOARD_DENSITY,
            match self.density {
                Density::Compact => "compact",
                Density::Comfortable => "comfortable",
            },
        )?;
        db.set_setting(settings::DASHBOARD_SORT, self.default_sort.storage_key())?;
        db.set_setting(
            settings::DASHBOARD_CHART_RANGE,
            self.chart_range.storage_key(),
        )?;
        db.set_setting(
            settings::DASHBOARD_SHOW_CHARTS,
            if self.show_charts { "true" } else { "false" },
        )?;
        db.set_setting(
            settings::DASHBOARD_SHOW_ACTIVITY,
            if self.show_activity { "true" } else { "false" },
        )?;
        db.set_setting(
            settings::DASHBOARD_SHOW_OPERATIONS,
            if self.show_operations {
                "true"
            } else {
                "false"
            },
        )?;
        let fav_csv = self
            .favorites
            .iter()
            .map(i64::to_string)
            .collect::<Vec<_>>()
            .join(",");
        db.set_setting(settings::DASHBOARD_FAVORITES, &fav_csv)?;
        Ok(())
    }
}

pub fn spawn_save_preferences(db: Arc<Mutex<Database>>, prefs: DashboardPreferences) {
    tokio::task::spawn_blocking(move || {
        if let Ok(guard) = db.lock() {
            if let Err(err) = prefs.save(&guard) {
                tracing::warn!(error = %err, "Failed persisting dashboard preferences");
            }
        }
    });
}

fn parse_bool_default(raw: Option<&str>, default: bool) -> bool {
    match raw.map(|v| v.trim().to_ascii_lowercase()) {
        Some(v) if v == "true" || v == "1" => true,
        Some(v) if v == "false" || v == "0" => false,
        _ => default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_valid_and_recovers_invalid_preferences() {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = Database::new(dir.path().join("palworld_manager.db")).expect("db");
        let mut prefs = DashboardPreferences {
            layout: DashboardLayout::List,
            density: Density::Compact,
            default_sort: ServerSort::Cpu,
            chart_range: ChartTimeRange::FifteenMin,
            show_charts: false,
            show_activity: true,
            show_operations: false,
            favorites: [1, 7, 42].into_iter().collect(),
        };
        prefs.save(&db).expect("save");
        assert_eq!(DashboardPreferences::load(&db), prefs);

        prefs.prune_removed_servers(&[1, 42]);
        assert!(!prefs.favorites.contains(&7));

        db.set_setting(settings::DASHBOARD_LAYOUT, "bogus").unwrap();
        db.set_setting(settings::DASHBOARD_CHART_RANGE, "99h")
            .unwrap();
        let fallback = DashboardPreferences::load(&db);
        assert_eq!(fallback.layout, DashboardLayout::Grid);
        assert_eq!(fallback.chart_range, ChartTimeRange::OneMin);
    }
}
