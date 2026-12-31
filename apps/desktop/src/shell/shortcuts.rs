//! Centralized keyboard shortcut table and event decoder.
//!
//! Preserves ordinary text-editing shortcuts whenever a text input owns focus,
//! ignores key-repeat for toggles/navigation, and provides the Help reference list.

use iced::keyboard::{key::Named, Key, Modifiers};

use crate::navigation::Route;
use crate::shell::message::ShellMessage;

/// Discoverable shortcut documentation row displayed inside the Help view.
#[derive(Debug, Clone, Copy)]
pub struct ShortcutSpec {
    pub keys: &'static str,
    pub action: &'static str,
    pub scope: &'static str,
}

pub const SHORTCUT_REFERENCE: &[ShortcutSpec] = &[
    ShortcutSpec {
        keys: "Ctrl+K",
        action: "Open command palette",
        scope: "Global",
    },
    ShortcutSpec {
        keys: "Ctrl+B",
        action: "Toggle navigation sidebar",
        scope: "Global",
    },
    ShortcutSpec {
        keys: "Alt+Left",
        action: "Navigate backward",
        scope: "Global",
    },
    ShortcutSpec {
        keys: "Alt+Right",
        action: "Navigate forward",
        scope: "Global",
    },
    ShortcutSpec {
        keys: "Ctrl+1",
        action: "Open Dashboard",
        scope: "Global",
    },
    ShortcutSpec {
        keys: "Ctrl+2",
        action: "Open Servers",
        scope: "Global",
    },
    ShortcutSpec {
        keys: "Ctrl+,",
        action: "Open Settings",
        scope: "Global",
    },
    ShortcutSpec {
        keys: "Ctrl+Shift+N",
        action: "Toggle notification center",
        scope: "Global",
    },
    ShortcutSpec {
        keys: "F1",
        action: "Open Help & shortcuts",
        scope: "Global",
    },
    ShortcutSpec {
        keys: "Alt+Space",
        action: "Open window system menu",
        scope: "Window",
    },
    ShortcutSpec {
        keys: "Esc",
        action: "Dismiss active overlay",
        scope: "Overlay",
    },
    ShortcutSpec {
        keys: "Up / Down / Home / End",
        action: "Move selection in command palette",
        scope: "Palette",
    },
    ShortcutSpec {
        keys: "Enter",
        action: "Activate selected command",
        scope: "Palette",
    },
    ShortcutSpec {
        keys: "Alt+F4",
        action: "Close window (native OS policy)",
        scope: "Window",
    },
];

/// Context needed to decide whether a shortcut should be intercepted or passed through.
#[derive(Debug, Clone, Copy, Default)]
pub struct ShortcutContext {
    pub palette_open: bool,
    pub any_overlay_open: bool,
    pub text_input_focused: bool,
}

/// Decodes a keyboard press into a `ShellMessage`, preserving native text-editing keys.
pub fn decode_shortcut(
    key: &Key,
    modifiers: Modifiers,
    repeat: bool,
    ctx: ShortcutContext,
) -> Option<ShellMessage> {
    let primary = if cfg!(target_os = "macos") {
        modifiers.logo()
    } else {
        modifiers.control()
    };

    // Always allow Escape to dismiss the highest-priority overlay.
    if matches!(key, Key::Named(Named::Escape)) {
        if !repeat && ctx.any_overlay_open {
            return Some(ShellMessage::CloseOverlays);
        }
        return None;
    }

    // Command palette navigation takes precedence while the palette is open.
    if ctx.palette_open {
        match key {
            Key::Named(Named::ArrowUp) => return Some(ShellMessage::PaletteMoveUp),
            Key::Named(Named::ArrowDown) => return Some(ShellMessage::PaletteMoveDown),
            Key::Named(Named::Home) => return Some(ShellMessage::PaletteHome),
            Key::Named(Named::End) => return Some(ShellMessage::PaletteEnd),
            Key::Named(Named::Enter) if !repeat => {
                return Some(ShellMessage::PaletteActivateSelected)
            }
            _ => {}
        }
    }

    // Ignore key-repeat for toggles and navigation shortcuts.
    if repeat {
        return None;
    }

    // Allow F1 help anywhere except when repeating.
    if matches!(key, Key::Named(Named::F1)) && !primary && !modifiers.alt() {
        return Some(ShellMessage::Navigate(Route::Help));
    }

    // Alt + Space opens native system menu on supported hosts.
    if modifiers.alt() && !primary && matches!(key, Key::Named(Named::Space)) {
        return Some(ShellMessage::ShowSystemMenu);
    }

    // Preserve text-editing shortcuts (Ctrl+C/V/X/A/Z, etc.) whenever an input owns focus.
    if primary && ctx.text_input_focused {
        if let Key::Character(ch) = key {
            let lower = ch.to_ascii_lowercase();
            if matches!(lower.as_str(), "c" | "v" | "x" | "a" | "z" | "y") {
                return None;
            }
            // Allow Ctrl+K to toggle palette even from text input.
            if lower == "k" && !modifiers.shift() && !modifiers.alt() {
                return Some(ShellMessage::OpenCommandPalette);
            }
        }
        return None;
    }

    // Alt + Left / Right for navigation history (skip when text input focused).
    if modifiers.alt() && !primary && !ctx.text_input_focused {
        match key {
            Key::Named(Named::ArrowLeft) => return Some(ShellMessage::NavigateBack),
            Key::Named(Named::ArrowRight) => return Some(ShellMessage::NavigateForward),
            _ => {}
        }
    }

    if primary && !modifiers.alt() {
        if let Key::Character(ch) = key {
            let lower = ch.to_ascii_lowercase();
            if modifiers.shift() {
                if lower == "n" {
                    return Some(ShellMessage::ToggleNotificationCenter);
                }
            } else {
                match lower.as_str() {
                    "k" => return Some(ShellMessage::OpenCommandPalette),
                    "b" => return Some(ShellMessage::ToggleSidebar),
                    "1" => return Some(ShellMessage::Navigate(Route::Dashboard)),
                    "2" => return Some(ShellMessage::Navigate(Route::Servers)),
                    "," => return Some(ShellMessage::Navigate(Route::Settings)),
                    _ => {}
                }
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_primary_shortcuts_and_ignores_repeat() {
        let ctx = ShortcutContext::default();
        assert!(matches!(
            decode_shortcut(&Key::Character("k".into()), Modifiers::CTRL, false, ctx),
            Some(ShellMessage::OpenCommandPalette)
        ));
        assert!(decode_shortcut(&Key::Character("k".into()), Modifiers::CTRL, true, ctx).is_none());
        assert!(matches!(
            decode_shortcut(&Key::Character("b".into()), Modifiers::CTRL, false, ctx),
            Some(ShellMessage::ToggleSidebar)
        ));
        assert!(matches!(
            decode_shortcut(
                &Key::Character("n".into()),
                Modifiers::CTRL | Modifiers::SHIFT,
                false,
                ctx
            ),
            Some(ShellMessage::ToggleNotificationCenter)
        ));
        assert!(matches!(
            decode_shortcut(&Key::Named(Named::ArrowLeft), Modifiers::ALT, false, ctx),
            Some(ShellMessage::NavigateBack)
        ));
        assert!(matches!(
            decode_shortcut(&Key::Named(Named::F1), Modifiers::empty(), false, ctx),
            Some(ShellMessage::Navigate(Route::Help))
        ));
    }

    #[test]
    fn preserves_text_editing_shortcuts_when_input_focused() {
        let ctx = ShortcutContext {
            palette_open: true,
            any_overlay_open: true,
            text_input_focused: true,
        };
        for key in ["c", "v", "x", "a", "z"] {
            assert!(
                decode_shortcut(&Key::Character(key.into()), Modifiers::CTRL, false, ctx).is_none(),
                "Ctrl+{key} must pass through to text input"
            );
        }
        assert!(matches!(
            decode_shortcut(
                &Key::Named(Named::ArrowDown),
                Modifiers::empty(),
                false,
                ctx
            ),
            Some(ShellMessage::PaletteMoveDown)
        ));
        assert!(matches!(
            decode_shortcut(&Key::Named(Named::Escape), Modifiers::empty(), false, ctx),
            Some(ShellMessage::CloseOverlays)
        ));
    }
}
