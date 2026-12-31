# Keyboard Shortcuts (Phase 4)

Centralized in `apps/desktop/src/shell/shortcuts.rs` (`SHORTCUT_REFERENCE` & `decode_shortcut`). The live Help view renders directly from the same constant table so docs and UI stay synchronized.

| Shortcut | Action | Scope |
| --- | --- | --- |
| `Ctrl+K` (`Cmd+K` macOS) | Open / toggle command palette | Global |
| `Ctrl+B` | Toggle navigation sidebar | Global |
| `Alt+Left` | Navigate backward | Global |
| `Alt+Right` | Navigate forward | Global |
| `Ctrl+1` | Open Dashboard | Global |
| `Ctrl+2` | Open Servers | Global |
| `Ctrl+,` | Open Settings | Global |
| `Ctrl+Shift+N` | Toggle notification center | Global |
| `F1` | Open Help & shortcuts | Global |
| `Alt+Space` | Open native window system menu (supported hosts) | Window |
| `Esc` | Dismiss highest-priority overlay | Overlay |
| `Up / Down / Home / End` | Move command palette selection | Palette |
| `Enter` | Activate selected command palette entry | Palette |
| `Alt+F4` | Native OS close behavior (respects close policy) | Window |

## Input Safety Rules
- Ordinary text-editing shortcuts (`Ctrl+C`, `Ctrl+V`, `Ctrl+X`, `Ctrl+A`, `Ctrl+Z`, `Ctrl+Y`) pass through untouched when a text input owns focus.
- Key-repeat events are ignored for toggle and navigation shortcuts.
- On startup/recovery screens, `Escape` preserves Phase 3 safe cancellation; inside the main shell, `Escape` only dismisses active overlays.
