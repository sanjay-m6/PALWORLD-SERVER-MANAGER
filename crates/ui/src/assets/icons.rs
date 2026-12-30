//! Strongly typed local Lucide v1.96.0 SVG icon registry with OnceLock handle caching.
//!
//! No SVG data is reparsed on redraw.

use std::collections::HashMap;
use std::sync::OnceLock;

use iced::widget::svg;
use iced::{Color, Element, Length};

/// Standard optical icon sizes (logical pixels).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconSize {
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
    Xxl,
    EmptyState,
    Hero,
}

impl IconSize {
    pub const fn px(self) -> f32 {
        match self {
            IconSize::Xs => 12.0,
            IconSize::Sm => 14.0,
            IconSize::Md => 16.0,
            IconSize::Lg => 18.0,
            IconSize::Xl => 20.0,
            IconSize::Xxl => 24.0,
            IconSize::EmptyState => 40.0,
            IconSize::Hero => 48.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    Activity,
    Archive,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    ArrowUpDown,
    ArrowUp,
    Bell,
    Bot,
    CalendarClock,
    ChartLine,
    Check,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    ChevronUp,
    CircleCheck,
    CircleExclamationPoint,
    CircleQuestionMark,
    CircleX,
    Clock,
    Contrast,
    Copy,
    Cpu,
    Database,
    Download,
    Ellipsis,
    ExternalLink,
    EyeOff,
    Eye,
    FileCog,
    FileText,
    FolderOpen,
    Folder,
    Funnel,
    Gauge,
    Globe,
    HardDrive,
    Info,
    KeyRound,
    Layers,
    LayoutDashboard,
    LoaderCircle,
    LockOpen,
    Lock,
    Maximize,
    MemoryStick,
    Menu,
    MessageSquare,
    Minimize,
    Minus,
    Moon,
    Network,
    Package,
    Palette,
    PanelLeft,
    Pencil,
    Play,
    Plus,
    Power,
    Puzzle,
    RefreshCw,
    RotateCw,
    Save,
    Search,
    ServerCog,
    Server,
    Settings,
    ShieldCheck,
    ShieldExclamationPoint,
    ShieldX,
    Shield,
    SlidersHorizontal,
    Sparkles,
    Square,
    Sun,
    Terminal,
    Trash,
    TriangleExclamationPoint,
    Upload,
    Users,
    Wifi,
    X,
}

// Ergonomic aliases mapping older Lucide names referenced in design specs.
#[allow(non_upper_case_globals)]
impl Icon {
    pub const Dashboard: Icon = Icon::LayoutDashboard;
    pub const AlertTriangle: Icon = Icon::TriangleExclamationPoint;
    pub const HelpCircle: Icon = Icon::CircleQuestionMark;
    pub const Trash2: Icon = Icon::Trash;
    pub const Unlock: Icon = Icon::LockOpen;
    pub const Filter: Icon = Icon::Funnel;
    pub const CircleWarning: Icon = Icon::CircleExclamationPoint;

    pub const ALL: &'static [Icon] = &[
        Icon::Activity,
        Icon::Archive,
        Icon::ArrowDown,
        Icon::ArrowLeft,
        Icon::ArrowRight,
        Icon::ArrowUpDown,
        Icon::ArrowUp,
        Icon::Bell,
        Icon::Bot,
        Icon::CalendarClock,
        Icon::ChartLine,
        Icon::Check,
        Icon::ChevronDown,
        Icon::ChevronLeft,
        Icon::ChevronRight,
        Icon::ChevronUp,
        Icon::CircleCheck,
        Icon::CircleExclamationPoint,
        Icon::CircleQuestionMark,
        Icon::CircleX,
        Icon::Clock,
        Icon::Contrast,
        Icon::Copy,
        Icon::Cpu,
        Icon::Database,
        Icon::Download,
        Icon::Ellipsis,
        Icon::ExternalLink,
        Icon::EyeOff,
        Icon::Eye,
        Icon::FileCog,
        Icon::FileText,
        Icon::FolderOpen,
        Icon::Folder,
        Icon::Funnel,
        Icon::Gauge,
        Icon::Globe,
        Icon::HardDrive,
        Icon::Info,
        Icon::KeyRound,
        Icon::Layers,
        Icon::LayoutDashboard,
        Icon::LoaderCircle,
        Icon::LockOpen,
        Icon::Lock,
        Icon::Maximize,
        Icon::MemoryStick,
        Icon::Menu,
        Icon::MessageSquare,
        Icon::Minimize,
        Icon::Minus,
        Icon::Moon,
        Icon::Network,
        Icon::Package,
        Icon::Palette,
        Icon::PanelLeft,
        Icon::Pencil,
        Icon::Play,
        Icon::Plus,
        Icon::Power,
        Icon::Puzzle,
        Icon::RefreshCw,
        Icon::RotateCw,
        Icon::Save,
        Icon::Search,
        Icon::ServerCog,
        Icon::Server,
        Icon::Settings,
        Icon::ShieldCheck,
        Icon::ShieldExclamationPoint,
        Icon::ShieldX,
        Icon::Shield,
        Icon::SlidersHorizontal,
        Icon::Sparkles,
        Icon::Square,
        Icon::Sun,
        Icon::Terminal,
        Icon::Trash,
        Icon::TriangleExclamationPoint,
        Icon::Upload,
        Icon::Users,
        Icon::Wifi,
        Icon::X,
    ];

    pub fn svg_bytes(self) -> &'static [u8] {
        match self {
            Icon::Activity => include_bytes!("../../../../assets/icons/lucide/activity.svg"),
            Icon::Archive => include_bytes!("../../../../assets/icons/lucide/archive.svg"),
            Icon::ArrowDown => include_bytes!("../../../../assets/icons/lucide/arrow-down.svg"),
            Icon::ArrowLeft => include_bytes!("../../../../assets/icons/lucide/arrow-left.svg"),
            Icon::ArrowRight => include_bytes!("../../../../assets/icons/lucide/arrow-right.svg"),
            Icon::ArrowUpDown => {
                include_bytes!("../../../../assets/icons/lucide/arrow-up-down.svg")
            }
            Icon::ArrowUp => include_bytes!("../../../../assets/icons/lucide/arrow-up.svg"),
            Icon::Bell => include_bytes!("../../../../assets/icons/lucide/bell.svg"),
            Icon::Bot => include_bytes!("../../../../assets/icons/lucide/bot.svg"),
            Icon::CalendarClock => {
                include_bytes!("../../../../assets/icons/lucide/calendar-clock.svg")
            }
            Icon::ChartLine => include_bytes!("../../../../assets/icons/lucide/chart-line.svg"),
            Icon::Check => include_bytes!("../../../../assets/icons/lucide/check.svg"),
            Icon::ChevronDown => include_bytes!("../../../../assets/icons/lucide/chevron-down.svg"),
            Icon::ChevronLeft => include_bytes!("../../../../assets/icons/lucide/chevron-left.svg"),
            Icon::ChevronRight => {
                include_bytes!("../../../../assets/icons/lucide/chevron-right.svg")
            }
            Icon::ChevronUp => include_bytes!("../../../../assets/icons/lucide/chevron-up.svg"),
            Icon::CircleCheck => include_bytes!("../../../../assets/icons/lucide/circle-check.svg"),
            Icon::CircleExclamationPoint => {
                include_bytes!("../../../../assets/icons/lucide/circle-exclamation-point.svg")
            }
            Icon::CircleQuestionMark => {
                include_bytes!("../../../../assets/icons/lucide/circle-question-mark.svg")
            }
            Icon::CircleX => include_bytes!("../../../../assets/icons/lucide/circle-x.svg"),
            Icon::Clock => include_bytes!("../../../../assets/icons/lucide/clock.svg"),
            Icon::Contrast => include_bytes!("../../../../assets/icons/lucide/contrast.svg"),
            Icon::Copy => include_bytes!("../../../../assets/icons/lucide/copy.svg"),
            Icon::Cpu => include_bytes!("../../../../assets/icons/lucide/cpu.svg"),
            Icon::Database => include_bytes!("../../../../assets/icons/lucide/database.svg"),
            Icon::Download => include_bytes!("../../../../assets/icons/lucide/download.svg"),
            Icon::Ellipsis => include_bytes!("../../../../assets/icons/lucide/ellipsis.svg"),
            Icon::ExternalLink => {
                include_bytes!("../../../../assets/icons/lucide/external-link.svg")
            }
            Icon::EyeOff => include_bytes!("../../../../assets/icons/lucide/eye-off.svg"),
            Icon::Eye => include_bytes!("../../../../assets/icons/lucide/eye.svg"),
            Icon::FileCog => include_bytes!("../../../../assets/icons/lucide/file-cog.svg"),
            Icon::FileText => include_bytes!("../../../../assets/icons/lucide/file-text.svg"),
            Icon::FolderOpen => include_bytes!("../../../../assets/icons/lucide/folder-open.svg"),
            Icon::Folder => include_bytes!("../../../../assets/icons/lucide/folder.svg"),
            Icon::Funnel => include_bytes!("../../../../assets/icons/lucide/funnel.svg"),
            Icon::Gauge => include_bytes!("../../../../assets/icons/lucide/gauge.svg"),
            Icon::Globe => include_bytes!("../../../../assets/icons/lucide/globe.svg"),
            Icon::HardDrive => include_bytes!("../../../../assets/icons/lucide/hard-drive.svg"),
            Icon::Info => include_bytes!("../../../../assets/icons/lucide/info.svg"),
            Icon::KeyRound => include_bytes!("../../../../assets/icons/lucide/key-round.svg"),
            Icon::Layers => include_bytes!("../../../../assets/icons/lucide/layers.svg"),
            Icon::LayoutDashboard => {
                include_bytes!("../../../../assets/icons/lucide/layout-dashboard.svg")
            }
            Icon::LoaderCircle => {
                include_bytes!("../../../../assets/icons/lucide/loader-circle.svg")
            }
            Icon::LockOpen => include_bytes!("../../../../assets/icons/lucide/lock-open.svg"),
            Icon::Lock => include_bytes!("../../../../assets/icons/lucide/lock.svg"),
            Icon::Maximize => include_bytes!("../../../../assets/icons/lucide/maximize.svg"),
            Icon::MemoryStick => include_bytes!("../../../../assets/icons/lucide/memory-stick.svg"),
            Icon::Menu => include_bytes!("../../../../assets/icons/lucide/menu.svg"),
            Icon::MessageSquare => {
                include_bytes!("../../../../assets/icons/lucide/message-square.svg")
            }
            Icon::Minimize => include_bytes!("../../../../assets/icons/lucide/minimize.svg"),
            Icon::Minus => include_bytes!("../../../../assets/icons/lucide/minus.svg"),
            Icon::Moon => include_bytes!("../../../../assets/icons/lucide/moon.svg"),
            Icon::Network => include_bytes!("../../../../assets/icons/lucide/network.svg"),
            Icon::Package => include_bytes!("../../../../assets/icons/lucide/package.svg"),
            Icon::Palette => include_bytes!("../../../../assets/icons/lucide/palette.svg"),
            Icon::PanelLeft => include_bytes!("../../../../assets/icons/lucide/panel-left.svg"),
            Icon::Pencil => include_bytes!("../../../../assets/icons/lucide/pencil.svg"),
            Icon::Play => include_bytes!("../../../../assets/icons/lucide/play.svg"),
            Icon::Plus => include_bytes!("../../../../assets/icons/lucide/plus.svg"),
            Icon::Power => include_bytes!("../../../../assets/icons/lucide/power.svg"),
            Icon::Puzzle => include_bytes!("../../../../assets/icons/lucide/puzzle.svg"),
            Icon::RefreshCw => include_bytes!("../../../../assets/icons/lucide/refresh-cw.svg"),
            Icon::RotateCw => include_bytes!("../../../../assets/icons/lucide/rotate-cw.svg"),
            Icon::Save => include_bytes!("../../../../assets/icons/lucide/save.svg"),
            Icon::Search => include_bytes!("../../../../assets/icons/lucide/search.svg"),
            Icon::ServerCog => include_bytes!("../../../../assets/icons/lucide/server-cog.svg"),
            Icon::Server => include_bytes!("../../../../assets/icons/lucide/server.svg"),
            Icon::Settings => include_bytes!("../../../../assets/icons/lucide/settings.svg"),
            Icon::ShieldCheck => include_bytes!("../../../../assets/icons/lucide/shield-check.svg"),
            Icon::ShieldExclamationPoint => {
                include_bytes!("../../../../assets/icons/lucide/shield-exclamation-point.svg")
            }
            Icon::ShieldX => include_bytes!("../../../../assets/icons/lucide/shield-x.svg"),
            Icon::Shield => include_bytes!("../../../../assets/icons/lucide/shield.svg"),
            Icon::SlidersHorizontal => {
                include_bytes!("../../../../assets/icons/lucide/sliders-horizontal.svg")
            }
            Icon::Sparkles => include_bytes!("../../../../assets/icons/lucide/sparkles.svg"),
            Icon::Square => include_bytes!("../../../../assets/icons/lucide/square.svg"),
            Icon::Sun => include_bytes!("../../../../assets/icons/lucide/sun.svg"),
            Icon::Terminal => include_bytes!("../../../../assets/icons/lucide/terminal.svg"),
            Icon::Trash => include_bytes!("../../../../assets/icons/lucide/trash.svg"),
            Icon::TriangleExclamationPoint => {
                include_bytes!("../../../../assets/icons/lucide/triangle-exclamation-point.svg")
            }
            Icon::Upload => include_bytes!("../../../../assets/icons/lucide/upload.svg"),
            Icon::Users => include_bytes!("../../../../assets/icons/lucide/users.svg"),
            Icon::Wifi => include_bytes!("../../../../assets/icons/lucide/wifi.svg"),
            Icon::X => include_bytes!("../../../../assets/icons/lucide/x.svg"),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Icon::Activity => "activity",
            Icon::Archive => "archive",
            Icon::ArrowDown => "arrow-down",
            Icon::ArrowLeft => "arrow-left",
            Icon::ArrowRight => "arrow-right",
            Icon::ArrowUpDown => "arrow-up-down",
            Icon::ArrowUp => "arrow-up",
            Icon::Bell => "bell",
            Icon::Bot => "bot",
            Icon::CalendarClock => "calendar-clock",
            Icon::ChartLine => "chart-line",
            Icon::Check => "check",
            Icon::ChevronDown => "chevron-down",
            Icon::ChevronLeft => "chevron-left",
            Icon::ChevronRight => "chevron-right",
            Icon::ChevronUp => "chevron-up",
            Icon::CircleCheck => "circle-check",
            Icon::CircleExclamationPoint => "circle-exclamation-point",
            Icon::CircleQuestionMark => "circle-question-mark",
            Icon::CircleX => "circle-x",
            Icon::Clock => "clock",
            Icon::Contrast => "contrast",
            Icon::Copy => "copy",
            Icon::Cpu => "cpu",
            Icon::Database => "database",
            Icon::Download => "download",
            Icon::Ellipsis => "ellipsis",
            Icon::ExternalLink => "external-link",
            Icon::EyeOff => "eye-off",
            Icon::Eye => "eye",
            Icon::FileCog => "file-cog",
            Icon::FileText => "file-text",
            Icon::FolderOpen => "folder-open",
            Icon::Folder => "folder",
            Icon::Funnel => "funnel",
            Icon::Gauge => "gauge",
            Icon::Globe => "globe",
            Icon::HardDrive => "hard-drive",
            Icon::Info => "info",
            Icon::KeyRound => "key-round",
            Icon::Layers => "layers",
            Icon::LayoutDashboard => "layout-dashboard",
            Icon::LoaderCircle => "loader-circle",
            Icon::LockOpen => "lock-open",
            Icon::Lock => "lock",
            Icon::Maximize => "maximize",
            Icon::MemoryStick => "memory-stick",
            Icon::Menu => "menu",
            Icon::MessageSquare => "message-square",
            Icon::Minimize => "minimize",
            Icon::Minus => "minus",
            Icon::Moon => "moon",
            Icon::Network => "network",
            Icon::Package => "package",
            Icon::Palette => "palette",
            Icon::PanelLeft => "panel-left",
            Icon::Pencil => "pencil",
            Icon::Play => "play",
            Icon::Plus => "plus",
            Icon::Power => "power",
            Icon::Puzzle => "puzzle",
            Icon::RefreshCw => "refresh-cw",
            Icon::RotateCw => "rotate-cw",
            Icon::Save => "save",
            Icon::Search => "search",
            Icon::ServerCog => "server-cog",
            Icon::Server => "server",
            Icon::Settings => "settings",
            Icon::ShieldCheck => "shield-check",
            Icon::ShieldExclamationPoint => "shield-exclamation-point",
            Icon::ShieldX => "shield-x",
            Icon::Shield => "shield",
            Icon::SlidersHorizontal => "sliders-horizontal",
            Icon::Sparkles => "sparkles",
            Icon::Square => "square",
            Icon::Sun => "sun",
            Icon::Terminal => "terminal",
            Icon::Trash => "trash",
            Icon::TriangleExclamationPoint => "triangle-exclamation-point",
            Icon::Upload => "upload",
            Icon::Users => "users",
            Icon::Wifi => "wifi",
            Icon::X => "x",
        }
    }

    /// Returns a cached SVG handle (allocated once per icon variant).
    pub fn handle(self) -> svg::Handle {
        static CACHE: OnceLock<HashMap<Icon, svg::Handle>> = OnceLock::new();
        let map = CACHE.get_or_init(|| {
            let mut m = HashMap::with_capacity(Icon::ALL.len());
            for &ic in Icon::ALL {
                m.insert(ic, svg::Handle::from_memory(ic.svg_bytes()));
            }
            m
        });
        map.get(&self)
            .cloned()
            .unwrap_or_else(|| svg::Handle::from_memory(self.svg_bytes()))
    }
}

/// Renders a cached Lucide icon tinted with `color`.
pub fn icon<'a, M: 'a>(ic: Icon, size: IconSize, color: Color) -> Element<'a, M> {
    icon_sized(ic, size.px(), color)
}

/// Renders a cached Lucide icon at an explicit logical pixel size.
pub fn icon_sized<'a, M: 'a>(ic: Icon, px: f32, color: Color) -> Element<'a, M> {
    svg(ic.handle())
        .width(Length::Fixed(px))
        .height(Length::Fixed(px))
        .style(move |_, _| svg::Style { color: Some(color) })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_registered_icon_contains_valid_svg_markup() {
        assert!(Icon::ALL.len() >= 80);
        for &ic in Icon::ALL {
            let text = std::str::from_utf8(ic.svg_bytes()).expect("svg utf-8");
            assert!(text.contains("<svg"), "icon {} missing <svg", ic.name());
            assert!(
                text.contains("</svg>"),
                "icon {} missing closing tag",
                ic.name()
            );
            let _ = ic.handle();
        }
    }
}
