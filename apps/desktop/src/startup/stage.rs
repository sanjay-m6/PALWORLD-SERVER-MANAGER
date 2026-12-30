//! Typed startup stages, lifecycle classification (A/B/C), and stage ordering.

/// Typed stages executed during application startup.
///
/// Matches the real initialization sequence owned by `startup::coordinator`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StartupStage {
    Preparing,
    InitializingRenderer,
    LoadingResources,
    ResolvingPaths,
    OpeningDatabase,
    ApplyingMigrations,
    LoadingPreferences,
    InitializingServices,
    LoadingServerInventory,
    PreparingMainWindow,
    Ready,
}

impl StartupStage {
    /// Ordered pipeline stages from process entry through main-window readiness.
    pub const PIPELINE: &'static [StartupStage] = &[
        StartupStage::Preparing,
        StartupStage::InitializingRenderer,
        StartupStage::LoadingResources,
        StartupStage::ResolvingPaths,
        StartupStage::OpeningDatabase,
        StartupStage::ApplyingMigrations,
        StartupStage::LoadingPreferences,
        StartupStage::InitializingServices,
        StartupStage::LoadingServerInventory,
        StartupStage::PreparingMainWindow,
        StartupStage::Ready,
    ];

    /// Total number of tracked pipeline stages preceding `Ready`.
    pub const TOTAL_WORK_STAGES: u32 = (Self::PIPELINE.len() - 1) as u32;

    /// Zero-based sequential index in the startup pipeline.
    pub const fn index(self) -> u32 {
        match self {
            StartupStage::Preparing => 0,
            StartupStage::InitializingRenderer => 1,
            StartupStage::LoadingResources => 2,
            StartupStage::ResolvingPaths => 3,
            StartupStage::OpeningDatabase => 4,
            StartupStage::ApplyingMigrations => 5,
            StartupStage::LoadingPreferences => 6,
            StartupStage::InitializingServices => 7,
            StartupStage::LoadingServerInventory => 8,
            StartupStage::PreparingMainWindow => 9,
            StartupStage::Ready => 10,
        }
    }

    /// Stable machine identifier for diagnostics and tracing.
    pub const fn as_str(self) -> &'static str {
        match self {
            StartupStage::Preparing => "preparing",
            StartupStage::InitializingRenderer => "initializing_renderer",
            StartupStage::LoadingResources => "loading_resources",
            StartupStage::ResolvingPaths => "resolving_paths",
            StartupStage::OpeningDatabase => "opening_database",
            StartupStage::ApplyingMigrations => "applying_migrations",
            StartupStage::LoadingPreferences => "loading_preferences",
            StartupStage::InitializingServices => "initializing_services",
            StartupStage::LoadingServerInventory => "loading_server_inventory",
            StartupStage::PreparingMainWindow => "preparing_main_window",
            StartupStage::Ready => "ready",
        }
    }

    /// Whether advancing from `self` to `next` preserves monotonic startup order.
    pub const fn can_advance_to(self, next: StartupStage) -> bool {
        next.index() >= self.index()
    }
}

/// Classification of startup work relative to main-window readiness and safe mode.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupWorkClass {
    /// Class A: Required before the main window becomes ready.
    RequiredBeforeReady,
    /// Class B: Deferred off the critical path until after main-window handoff.
    DeferredAfterReady,
    /// Class C: Optional integrations disabled when `--safe-mode` is active.
    OptionalDisabledInSafeMode,
}

/// Documented classification entry for every startup task and backend service.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceStartupEntry {
    pub name: &'static str,
    pub class: StartupWorkClass,
    pub reason: &'static str,
}

/// Authoritative startup classification table for existing services and resources.
#[cfg_attr(not(test), allow(dead_code))]
pub const SERVICE_STARTUP_CLASSIFICATION: &[ServiceStartupEntry] = &[
    ServiceStartupEntry {
        name: "Argument parsing, logging, panic hook, InstanceGuard",
        class: StartupWorkClass::RequiredBeforeReady,
        reason: "Must guard single-instance safety and capture fatal renderer panics before window creation.",
    },
    ServiceStartupEntry {
        name: "Bundled fonts (Inter, JetBrains Mono) and app icon",
        class: StartupWorkClass::RequiredBeforeReady,
        reason: "Required before the first splash frame renders crisp text and branding.",
    },
    ServiceStartupEntry {
        name: "AppPaths, SQLite open, WAL config, schema migrations",
        class: StartupWorkClass::RequiredBeforeReady,
        reason: "Database readiness and safe recovery must finish before exposing server state.",
    },
    ServiceStartupEntry {
        name: "Application preferences & first-launch classification",
        class: StartupWorkClass::RequiredBeforeReady,
        reason: "Resolves theme, language, reduced-motion, and launch context before handoff.",
    },
    ServiceStartupEntry {
        name: "ServiceHub construction & read-only server inventory",
        class: StartupWorkClass::RequiredBeforeReady,
        reason: "Main foundation screen needs typed ServiceHub handle and existing server rows.",
    },
    ServiceStartupEntry {
        name: "Splash artwork (pal2.jpeg) off-thread crop/scrim",
        class: StartupWorkClass::OptionalDisabledInSafeMode,
        reason: "Never blocks frame 1; degrades to solid dark surface if missing or in safe mode.",
    },
    ServiceStartupEntry {
        name: "Main backdrop blur (pal1.jpeg) off-thread generation",
        class: StartupWorkClass::OptionalDisabledInSafeMode,
        reason: "Deferred until handoff so splash does not decode two background JPEGs.",
    },
    ServiceStartupEntry {
        name: "Orphan PalServer process scan & log watcher restore",
        class: StartupWorkClass::DeferredAfterReady,
        reason: "Full process enumeration is moved off the critical splash path.",
    },
    ServiceStartupEntry {
        name: "SchedulerService (cron loop)",
        class: StartupWorkClass::OptionalDisabledInSafeMode,
        reason: "Started once after main-window handoff; disabled in safe mode.",
    },
    ServiceStartupEntry {
        name: "Server auto-start pass",
        class: StartupWorkClass::OptionalDisabledInSafeMode,
        reason: "Spawns external game processes only after manager UI is ready; disabled in safe mode.",
    },
    ServiceStartupEntry {
        name: "DiscordBotService connection",
        class: StartupWorkClass::OptionalDisabledInSafeMode,
        reason: "Network integration never delays startup; disabled in safe mode.",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipeline_stages_are_strictly_ordered() {
        for pair in StartupStage::PIPELINE.windows(2) {
            assert!(pair[0].index() < pair[1].index());
            assert!(pair[0].can_advance_to(pair[1]));
            assert!(!pair[1].can_advance_to(pair[0]));
        }
        assert_eq!(StartupStage::Ready.index(), StartupStage::TOTAL_WORK_STAGES);
    }

    #[test]
    fn classification_covers_required_deferred_and_optional_work() {
        assert!(SERVICE_STARTUP_CLASSIFICATION
            .iter()
            .any(|e| e.class == StartupWorkClass::RequiredBeforeReady));
        assert!(SERVICE_STARTUP_CLASSIFICATION
            .iter()
            .any(|e| e.class == StartupWorkClass::DeferredAfterReady));
        assert!(SERVICE_STARTUP_CLASSIFICATION
            .iter()
            .any(|e| e.class == StartupWorkClass::OptionalDisabledInSafeMode));
    }
}
