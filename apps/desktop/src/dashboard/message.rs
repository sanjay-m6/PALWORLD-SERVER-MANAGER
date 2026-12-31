//! Typed messages for the Phase 5 production Dashboard.

use std::collections::HashMap;
use std::time::Instant;

use psm_core::models::{ProcessStats, Server};
use psm_services::hub::{DiskVolumeSnapshot, HostSnapshot};
use psm_theme::Density;

use crate::dashboard::filters::{DashboardLayout, ServerFilter, ServerSort};
use crate::dashboard::metrics::ChartTimeRange;

#[derive(Debug, Clone)]
pub enum DashboardMessage {
    // Monitoring ticks & async results (coalesced, stale-guarded)
    HostPollTick,
    ReconcileTick,
    DiskPollTick,
    #[allow(dead_code)]
    ManualRefresh,
    HostMetricsLoaded {
        request_id: u64,
        result: Result<(HostSnapshot, HashMap<i64, ProcessStats>), String>,
    },
    ServersReconciled {
        request_id: u64,
        result: Result<Vec<Server>, String>,
    },
    DiskSpaceLoaded {
        request_id: u64,
        result: Result<Vec<DiskVolumeSnapshot>, String>,
    },
    CardArtworkReady,

    // Search, filters, sorting, layout & pagination
    SearchChanged(String),
    ClearSearch,
    SetFilter(ServerFilter),
    ResetFilters,
    SetSort(ServerSort),
    SetLayout(DashboardLayout),
    SetChartRange(ChartTimeRange),
    ToggleFavorite(i64),
    ListPageChanged(usize),

    // Dashboard presentation preferences popover
    #[allow(dead_code)]
    TogglePreferences,
    SetDensity(Density),
    ToggleShowCharts,
    ToggleShowActivity,
    ToggleShowOperations,
    ResetPreferences,
    PersistPrefsTick,

    // Quick actions & confirmations
    RequestStart(i64),
    RequestStopConfirm(i64),
    RequestRestartConfirm(i64),
    ConfirmDialogProceed,
    CancelConfirmDialog,
    RefreshSingleServer(i64),
    SingleServerRefreshed {
        server_id: i64,
        result: Result<Vec<Server>, String>,
    },
    LifecycleFinished {
        server_id: i64,
        action_label: &'static str,
        result: Result<(), String>,
    },
    CopyConnectionAddress(String),
    AddressCopied,
    OpenServerFolder(i64),
    ToggleContextMenu(Option<i64>),
    ClosePopovers,
    DismissBanner,

    // Navigation helpers
    OpenServer(i64),
    OpenNoticeRoute(crate::navigation::Route),
    #[allow(dead_code)]
    ClockSync(Instant),
}
