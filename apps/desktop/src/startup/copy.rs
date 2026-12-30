//! Centralized startup copy ready for localization across all 7 supported languages.
//!
//! Full Phase 17 Fluent migration is out of scope for Phase 3; this module keeps all
//! startup strings centralized with clean English fallback when a translation is absent.

use crate::startup::stage::StartupStage;

/// Supported application languages matching `locales/legacy/*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StartupLocale {
    #[default]
    En,
    Es,
    De,
    It,
    Ru,
    Zh,
    Ta,
}

impl StartupLocale {
    pub fn from_code(code: &str) -> Self {
        let lower = code.trim().to_ascii_lowercase();
        let prefix = lower.split(['-', '_']).next().unwrap_or("en");
        match prefix {
            "es" => StartupLocale::Es,
            "de" => StartupLocale::De,
            "it" => StartupLocale::It,
            "ru" => StartupLocale::Ru,
            "zh" => StartupLocale::Zh,
            "ta" => StartupLocale::Ta,
            _ => StartupLocale::En,
        }
    }

    #[allow(dead_code)]
    pub const fn code(self) -> &'static str {
        match self {
            StartupLocale::En => "en",
            StartupLocale::Es => "es",
            StartupLocale::De => "de",
            StartupLocale::It => "it",
            StartupLocale::Ru => "ru",
            StartupLocale::Zh => "zh",
            StartupLocale::Ta => "ta",
        }
    }
}

/// Complete set of user-facing strings rendered during startup and recovery.
#[derive(Debug, Clone, Copy)]
pub struct StartupStrings {
    pub app_title: &'static str,
    pub subtitle: &'static str,
    pub safe_mode_badge: &'static str,
    pub preview_badge: &'static str,
    pub close_tooltip: &'static str,
    pub slow_hint: &'static str,
    pub cancelling: &'static str,
    pub stage_preparing: &'static str,
    pub stage_renderer: &'static str,
    pub stage_resources: &'static str,
    pub stage_paths: &'static str,
    pub stage_open_db: &'static str,
    pub stage_migrations: &'static str,
    pub stage_preferences: &'static str,
    pub stage_services: &'static str,
    pub stage_inventory: &'static str,
    pub stage_prepare_main: &'static str,
    pub stage_ready: &'static str,
    pub action_retry: &'static str,
    pub action_copy_diagnostics: &'static str,
    pub action_copied: &'static str,
    pub action_open_folder: &'static str,
    pub action_continue_safe_mode: &'static str,
    pub action_exit: &'static str,
    pub details_toggle: &'static str,
    pub err_db_locked_title: &'static str,
    pub err_db_locked_desc: &'static str,
    pub err_db_corrupt_title: &'static str,
    pub err_db_corrupt_desc: &'static str,
    pub err_db_schema_title: &'static str,
    pub err_db_schema_desc: &'static str,
    pub err_db_migration_title: &'static str,
    pub err_db_migration_desc: &'static str,
    pub err_permission_title: &'static str,
    pub err_permission_desc: &'static str,
    pub err_filesystem_title: &'static str,
    pub err_filesystem_desc: &'static str,
    pub err_disk_full_title: &'static str,
    pub err_disk_full_desc: &'static str,
    pub err_resource_title: &'static str,
    pub err_resource_desc: &'static str,
    pub err_service_title: &'static str,
    pub err_service_desc: &'static str,
    pub err_renderer_title: &'static str,
    pub err_renderer_desc: &'static str,
    pub err_generic_title: &'static str,
    pub err_generic_desc: &'static str,
}

const EN: StartupStrings = StartupStrings {
    app_title: "Palworld Server Manager",
    subtitle: "Dedicated Server Management",
    safe_mode_badge: "Safe Mode",
    preview_badge: "Preview",
    close_tooltip: "Cancel startup and exit",
    slow_hint: "This is taking longer than usual.",
    cancelling: "Cancelling startup safely...",
    stage_preparing: "Starting Palworld Server Manager...",
    stage_renderer: "Initializing display...",
    stage_resources: "Loading resources...",
    stage_paths: "Checking application storage...",
    stage_open_db: "Opening local database...",
    stage_migrations: "Verifying local database...",
    stage_preferences: "Preparing your settings...",
    stage_services: "Initializing server services...",
    stage_inventory: "Loading servers...",
    stage_prepare_main: "Preparing workspace...",
    stage_ready: "Ready",
    action_retry: "Retry",
    action_copy_diagnostics: "Copy diagnostics",
    action_copied: "Copied",
    action_open_folder: "Open data folder",
    action_continue_safe_mode: "Continue in Safe Mode",
    action_exit: "Exit",
    details_toggle: "Technical details",
    err_db_locked_title: "Unable to open your local database",
    err_db_locked_desc: "Your server information has been preserved. Close any application using the database and try again.",
    err_db_corrupt_title: "Your local database could not be read",
    err_db_corrupt_desc: "Your existing file has not been deleted or replaced. Back it up before repairing or restoring from a snapshot.",
    err_db_schema_title: "Unsupported database schema",
    err_db_schema_desc: "This database appears to belong to a newer or incompatible version. Your data has been preserved unchanged.",
    err_db_migration_title: "Database update did not complete",
    err_db_migration_desc: "Your existing data was kept intact. Close conflicting apps and retry, or copy diagnostics for review.",
    err_permission_title: "Storage access denied",
    err_permission_desc: "Palworld Server Manager does not have permission to access its data folder. Check folder permissions and retry.",
    err_filesystem_title: "Invalid application storage path",
    err_filesystem_desc: "The configured data folder could not be created or accessed. Check the path and available permissions.",
    err_disk_full_title: "Not enough disk space",
    err_disk_full_desc: "Free some disk space on your application drive and try again. Your existing data has been preserved.",
    err_resource_title: "Required startup resource missing",
    err_resource_desc: "A required application resource could not be loaded. Reinstall the application or copy diagnostics.",
    err_service_title: "Unable to initialize server services",
    err_service_desc: "A background service failed to initialize. You can retry or continue in Safe Mode with optional integrations disabled.",
    err_renderer_title: "Unable to initialize graphics renderer",
    err_renderer_desc: "A compatible graphics device could not be started. Update your display driver or retry with Safe Mode.",
    err_generic_title: "Startup could not be completed",
    err_generic_desc: "Your server data has been preserved. Retry startup or copy diagnostics for troubleshooting.",
};

// Minimal startup-stage overlays so localization plumbing is verified before Phase 17.
const DE: StartupStrings = StartupStrings {
    subtitle: "Dedizierte Serververwaltung",
    stage_preparing: "Palworld Server Manager wird gestartet...",
    stage_resources: "Ressourcen werden geladen...",
    stage_open_db: "Lokale Datenbank wird geöffnet...",
    stage_preferences: "Einstellungen werden vorbereitet...",
    stage_services: "Serverdienste werden initialisiert...",
    stage_inventory: "Serverliste wird geladen...",
    stage_prepare_main: "Arbeitsbereich wird vorbereitet...",
    stage_ready: "Bereit",
    slow_hint: "Dies dauert länger als gewöhnlich.",
    action_retry: "Erneut versuchen",
    action_exit: "Beenden",
    ..EN
};

const ES: StartupStrings = StartupStrings {
    subtitle: "Gestión de servidores dedicados",
    stage_preparing: "Iniciando Palworld Server Manager...",
    stage_open_db: "Abriendo base de datos local...",
    stage_services: "Inicializando servicios...",
    stage_inventory: "Cargando servidores...",
    stage_ready: "Listo",
    ..EN
};

const IT: StartupStrings = StartupStrings {
    subtitle: "Gestione server dedicati",
    stage_preparing: "Avvio di Palworld Server Manager...",
    stage_open_db: "Apertura del database locale...",
    stage_services: "Inizializzazione servizi...",
    stage_inventory: "Caricamento server...",
    stage_ready: "Pronto",
    ..EN
};

const RU: StartupStrings = StartupStrings {
    subtitle: "Управление выделенными серверами",
    stage_preparing: "Запуск Palworld Server Manager...",
    stage_open_db: "Открытие локальной базы данных...",
    stage_services: "Инициализация служб сервера...",
    stage_inventory: "Загрузка серверов...",
    stage_ready: "Готово",
    ..EN
};

const ZH: StartupStrings = StartupStrings {
    subtitle: "专用服务器管理",
    stage_preparing: "正在启动 Palworld Server Manager...",
    stage_open_db: "正在打开本地数据库...",
    stage_services: "正在初始化服务器服务...",
    stage_inventory: "正在加载服务器列表...",
    stage_ready: "已就绪",
    ..EN
};

const TA: StartupStrings = StartupStrings {
    subtitle: "தனிப்பட்ட சேவையக மேலாண்மை",
    stage_preparing: "Palworld Server Manager தொடங்கப்படுகிறது...",
    stage_open_db: "உள்ளூர் தரவுத்தளம் திறக்கப்படுகிறது...",
    stage_services: "சேவையக சேவைகள் தொடங்கப்படுகின்றன...",
    stage_inventory: "சேவையகங்கள் ஏற்றப்படுகின்றன...",
    stage_ready: "தயார்",
    ..EN
};

/// Returns centralized startup strings for the active locale with English fallback.
pub const fn strings(locale: StartupLocale) -> &'static StartupStrings {
    match locale {
        StartupLocale::En => &EN,
        StartupLocale::Es => &ES,
        StartupLocale::De => &DE,
        StartupLocale::It => &IT,
        StartupLocale::Ru => &RU,
        StartupLocale::Zh => &ZH,
        StartupLocale::Ta => &TA,
    }
}

/// Returns the user-facing status string corresponding to a real `StartupStage`.
pub const fn stage_message(locale: StartupLocale, stage: StartupStage) -> &'static str {
    let s = strings(locale);
    match stage {
        StartupStage::Preparing => s.stage_preparing,
        StartupStage::InitializingRenderer => s.stage_renderer,
        StartupStage::LoadingResources => s.stage_resources,
        StartupStage::ResolvingPaths => s.stage_paths,
        StartupStage::OpeningDatabase => s.stage_open_db,
        StartupStage::ApplyingMigrations => s.stage_migrations,
        StartupStage::LoadingPreferences => s.stage_preferences,
        StartupStage::InitializingServices => s.stage_services,
        StartupStage::LoadingServerInventory => s.stage_inventory,
        StartupStage::PreparingMainWindow => s.stage_prepare_main,
        StartupStage::Ready => s.stage_ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_supported_locale_codes_with_english_fallback() {
        assert_eq!(StartupLocale::from_code("en-US"), StartupLocale::En);
        assert_eq!(StartupLocale::from_code("de"), StartupLocale::De);
        assert_eq!(StartupLocale::from_code("es_ES"), StartupLocale::Es);
        assert_eq!(StartupLocale::from_code("it"), StartupLocale::It);
        assert_eq!(StartupLocale::from_code("ru"), StartupLocale::Ru);
        assert_eq!(StartupLocale::from_code("zh-CN"), StartupLocale::Zh);
        assert_eq!(StartupLocale::from_code("ta-IN"), StartupLocale::Ta);
        assert_eq!(StartupLocale::from_code("ta-IN").code(), "ta");
        assert_eq!(StartupLocale::from_code("unknown"), StartupLocale::En);
        assert_eq!(StartupLocale::from_code("unknown").code(), "en");
    }
}
