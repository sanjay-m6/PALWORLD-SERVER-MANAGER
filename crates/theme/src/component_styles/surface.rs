use iced::widget::container;
use iced::Background;

use crate::appearance::ThemeConfig;
use crate::glass::{resolve_glass, MaterialVariant};

pub fn material_style(cfg: &ThemeConfig, variant: MaterialVariant) -> container::Style {
    let spec = resolve_glass(variant, cfg);
    let c = cfg.colors();
    container::Style {
        background: Some(Background::Color(spec.fill)),
        border: spec.border,
        text_color: Some(c.text_primary),
        shadow: spec.shadow,
        snap: true,
    }
}
