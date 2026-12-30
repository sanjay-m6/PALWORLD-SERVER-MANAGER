//! Accessible label metadata and modal focus-trap / restoration state.
//!
//! Note: Iced 0.14.0 does not ship AccessKit screen-reader tree exposure;
//! these types support consistent keyboard focus management and future AccessKit binding.

/// Accessible label descriptor attached conceptually to icon-only and custom controls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessibleLabel {
    pub label: String,
    pub hint: Option<String>,
}

impl AccessibleLabel {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            hint: None,
        }
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

/// Tracks modal focus stack so closing a dialog restores focus to its opener.
#[derive(Debug, Default)]
pub struct FocusTrapState {
    stack: Vec<String>,
    active_focus: Option<String>,
}

impl FocusTrapState {
    pub fn set_focus(&mut self, id: impl Into<String>) {
        self.active_focus = Some(id.into());
    }

    pub fn current_focus(&self) -> Option<&str> {
        self.active_focus.as_deref()
    }

    pub fn open_modal(&mut self, default_focus_id: impl Into<String>) {
        if let Some(prev) = self.active_focus.take() {
            self.stack.push(prev);
        }
        self.active_focus = Some(default_focus_id.into());
    }

    pub fn close_modal(&mut self) -> Option<String> {
        self.active_focus = self.stack.pop();
        self.active_focus.clone()
    }

    pub fn is_trapped(&self) -> bool {
        !self.stack.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_focus_when_modal_closes() {
        let mut focus = FocusTrapState::default();
        focus.set_focus("delete-btn");
        focus.open_modal("modal-cancel");
        assert_eq!(focus.current_focus(), Some("modal-cancel"));
        assert!(focus.is_trapped());
        assert_eq!(focus.close_modal().as_deref(), Some("delete-btn"));
        assert!(!focus.is_trapped());
    }
}
