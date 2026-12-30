//! Isolated demonstration fixtures used exclusively by the `ui-gallery` feature.
//!
//! Never imported by normal production screens.

use psm_theme::ThemeConfig;
use psm_ui::components::data::{LineChartSeries, TableRowData};

pub const MULTILINGUAL_SAMPLES: &[(&str, &str, &str)] = &[
    (
        "English (en)",
        "Inter bundled",
        "Manage dedicated Palworld servers, backups, schedules, and live console.",
    ),
    (
        "Spanish (es)",
        "Inter bundled",
        "Administra servidores dedicados de Palworld, copias de seguridad y consola.",
    ),
    (
        "German (de)",
        "Inter bundled",
        "Dedizierte Palworld-Server, Sicherungen und Einstellungen verwalten.",
    ),
    (
        "Italian (it)",
        "Inter bundled",
        "Gestisci server dedicati Palworld, backup automatici e console dal vivo.",
    ),
    (
        "Russian (ru)",
        "Inter bundled",
        "Управление выделенными серверами Palworld, резервными копиями и консолью.",
    ),
    (
        "Chinese (zh)",
        "OS fallback (Microsoft YaHei / Noto)",
        "管理专用 Palworld 服务器、自动备份、计划任务与实时控制台。",
    ),
    (
        "Tamil (ta)",
        "OS fallback (Nirmala UI / Noto)",
        "பால்வேர்ல்ட் சேவையகங்கள், காப்புப்பிரதிகள் மற்றும் பணியகத்தை நிர்வகிக்கவும்.",
    ),
];

pub const DROPDOWN_REGIONS: &[&str] = &[
    "EU-Central (Frankfurt)",
    "EU-West (Dublin)",
    "US-East (Virginia)",
    "US-West (Oregon)",
    "AP-Southeast (Singapore)",
    "AP-Northeast (Tokyo)",
    "SA-East (São Paulo)",
    "OC-East (Sydney)",
];

pub const MULTI_SELECT_FLAGS: &[&str] = &[
    "Enable RCON",
    "Enable REST API",
    "Auto-Backup before update",
    "Crash Auto-Restart",
    "Discord Alerts",
];

pub const SAMPLE_CODE_INI: &str = "[/Script/Pal.PalGameWorldSettings]\n\
OptionSettings=(Difficulty=None,ServerPlayerMaxNum=32,PublicPort=8211,\n\
RCONEnabled=True,RCONPort=25575,RESTAPIEnabled=True,RESTAPIPort=8212)";

pub fn sample_table_rows() -> Vec<TableRowData> {
    vec![
        TableRowData {
            id: 1,
            cells: vec![
                "Pal-Alpha (Demo)".into(),
                "Online".into(),
                "8211".into(),
                "14 / 32".into(),
                "38%".into(),
            ],
        },
        TableRowData {
            id: 2,
            cells: vec![
                "Pal-Builder (Demo)".into(),
                "Backing Up".into(),
                "8212".into(),
                "4 / 16".into(),
                "19%".into(),
            ],
        },
        TableRowData {
            id: 3,
            cells: vec![
                "Pal-Staging (Demo)".into(),
                "Offline".into(),
                "8213".into(),
                "0 / 8".into(),
                "0%".into(),
            ],
        },
        TableRowData {
            id: 4,
            cells: vec![
                "Pal-Hardcore (Demo)".into(),
                "Restarting".into(),
                "8214".into(),
                "9 / 24".into(),
                "52%".into(),
            ],
        },
        TableRowData {
            id: 5,
            cells: vec![
                "Pal-Community (Demo)".into(),
                "Crashed".into(),
                "8215".into(),
                "0 / 32".into(),
                "—".into(),
            ],
        },
    ]
}

pub fn sample_cpu_sparkline() -> Vec<f32> {
    vec![
        18.0, 22.0, 29.0, 26.0, 34.0, 41.0, 37.0, 46.0, 42.0, 39.0, 44.0, 38.0,
    ]
}

pub fn sample_ram_sparkline() -> Vec<f32> {
    vec![
        48.0, 49.0, 51.0, 53.0, 54.0, 56.0, 58.0, 57.0, 59.0, 61.0, 60.0, 62.0,
    ]
}

pub fn sample_chart_series(cfg: &ThemeConfig) -> Vec<LineChartSeries> {
    let c = cfg.colors();
    vec![
        LineChartSeries {
            label: "CPU % (Demo)".into(),
            samples: vec![
                Some(22.0),
                Some(28.0),
                Some(35.0),
                None,
                Some(42.0),
                Some(39.0),
                Some(51.0),
                Some(48.0),
                Some(44.0),
                Some(38.0),
            ],
            color: c.accent,
        },
        LineChartSeries {
            label: "Memory % (Demo)".into(),
            samples: vec![
                Some(46.0),
                Some(48.0),
                Some(50.0),
                Some(53.0),
                Some(54.0),
                Some(58.0),
                Some(61.0),
                Some(60.0),
                Some(63.0),
                Some(62.0),
            ],
            color: c.accent_secondary,
        },
    ]
}

pub fn constant_chart_series(cfg: &ThemeConfig) -> Vec<LineChartSeries> {
    let c = cfg.colors();
    vec![LineChartSeries {
        label: "Constant 50%".into(),
        samples: vec![Some(50.0), Some(50.0), Some(50.0), Some(50.0), Some(50.0)],
        color: c.success,
    }]
}
