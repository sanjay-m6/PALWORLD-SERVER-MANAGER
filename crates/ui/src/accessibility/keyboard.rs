//! Shared keyboard action decoding for consistent component navigation.

use iced::keyboard::{key::Named, Key, Modifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavKeyAction {
    FocusNext,
    FocusPrev,
    Activate,
    Dismiss,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
}

pub fn decode_nav_key(key: &Key, modifiers: Modifiers) -> Option<NavKeyAction> {
    match key {
        Key::Named(Named::Tab) => {
            if modifiers.shift() {
                Some(NavKeyAction::FocusPrev)
            } else {
                Some(NavKeyAction::FocusNext)
            }
        }
        Key::Named(Named::Enter) | Key::Named(Named::Space) => Some(NavKeyAction::Activate),
        Key::Named(Named::Escape) => Some(NavKeyAction::Dismiss),
        Key::Named(Named::ArrowUp) => Some(NavKeyAction::Up),
        Key::Named(Named::ArrowDown) => Some(NavKeyAction::Down),
        Key::Named(Named::ArrowLeft) => Some(NavKeyAction::Left),
        Key::Named(Named::ArrowRight) => Some(NavKeyAction::Right),
        Key::Named(Named::Home) => Some(NavKeyAction::Home),
        Key::Named(Named::End) => Some(NavKeyAction::End),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_tab_shift_tab_and_arrows() {
        assert_eq!(
            decode_nav_key(&Key::Named(Named::Tab), Modifiers::empty()),
            Some(NavKeyAction::FocusNext)
        );
        assert_eq!(
            decode_nav_key(&Key::Named(Named::Tab), Modifiers::SHIFT),
            Some(NavKeyAction::FocusPrev)
        );
        assert_eq!(
            decode_nav_key(&Key::Named(Named::Escape), Modifiers::empty()),
            Some(NavKeyAction::Dismiss)
        );
        assert_eq!(
            decode_nav_key(&Key::Named(Named::Home), Modifiers::empty()),
            Some(NavKeyAction::Home)
        );
    }
}
