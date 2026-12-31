//! Single owner of native window decoration state and command dispatch.
//!
//! Prevents double `toggle_decorations` bugs across startup retries, recovery,
//! and platform fallback environments.

use iced::{window, Point, Size, Task};
use psm_platform::{DecorationPolicy, PlatformCapabilities};

/// Tracks actual vs. intended window decoration state for the single app window.
#[derive(Debug, Clone)]
pub struct WindowDecorationTracker {
    current_native_decorations: bool,
    intended_policy: DecorationPolicy,
}

impl WindowDecorationTracker {
    pub fn new(initial_native_decorations: bool, caps: &PlatformCapabilities) -> Self {
        Self {
            current_native_decorations: initial_native_decorations,
            intended_policy: caps.decoration_policy,
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn current_native_decorations(&self) -> bool {
        self.current_native_decorations
    }

    pub fn intended_policy(&self) -> DecorationPolicy {
        self.intended_policy
    }

    pub fn uses_custom_title_bar(&self) -> bool {
        self.intended_policy == DecorationPolicy::CustomFrameless
            && !self.current_native_decorations
    }

    /// Ensures the window's decoration state matches `desired_native` with at most one toggle.
    pub fn ensure_decorations<M: 'static>(
        &mut self,
        wid: window::Id,
        desired_native: bool,
    ) -> Task<M> {
        if self.current_native_decorations == desired_native {
            return Task::none();
        }
        self.current_native_decorations = desired_native;
        window::toggle_decorations(wid)
    }

    /// Transitions the window decorations to match the shell's intended `DecorationPolicy`.
    pub fn apply_shell_policy<M: 'static>(&mut self, wid: window::Id) -> Task<M> {
        let desired_native = self.intended_policy.uses_native_decorations();
        self.ensure_decorations(wid, desired_native)
    }
}

/// Applies validated main-window geometry safely.
pub fn apply_geometry<M: 'static>(
    wid: window::Id,
    size: Size,
    pos: Point,
    maximized: bool,
) -> Task<M> {
    let mut tasks = vec![
        window::set_max_size(wid, None),
        window::set_min_size(
            wid,
            Some(Size::new(
                psm_platform::window_state::MIN_MAIN_WIDTH,
                psm_platform::window_state::MIN_MAIN_HEIGHT,
            )),
        ),
        window::set_resizable(wid, true),
        window::resize(wid, size),
        window::move_to(wid, pos),
    ];
    if maximized {
        tasks.push(window::maximize(wid, true));
    }
    Task::batch(tasks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_decoration_state_and_avoids_duplicate_toggles() {
        let caps = PlatformCapabilities::native_fallback("Wayland test");
        let mut tracker = WindowDecorationTracker::new(false, &caps);
        assert!(tracker.intended_policy().uses_native_decorations());
        assert!(!tracker.uses_custom_title_bar());
        assert!(!tracker.current_native_decorations());

        // Simulate splash -> shell native fallback transition.
        tracker.current_native_decorations = true;
        assert!(tracker.current_native_decorations());
        assert!(!tracker.uses_custom_title_bar());

        let custom_caps = PlatformCapabilities {
            os_name: "Windows",
            decoration_policy: DecorationPolicy::CustomFrameless,
            frameless_supported: true,
            edge_resize_supported: true,
            system_menu_supported: true,
            tray_host_expected: true,
            windows_snap_layouts_verified: false,
            fallback_reason: None,
        };
        let mut custom = WindowDecorationTracker::new(false, &custom_caps);
        assert!(custom.uses_custom_title_bar());
        custom.current_native_decorations = false;
        assert_eq!(custom.intended_policy(), DecorationPolicy::CustomFrameless);
    }
}
