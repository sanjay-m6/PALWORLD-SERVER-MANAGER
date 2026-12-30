//! Native multi-window registry replacing Tauri's `WebviewWindowBuilder` pop-outs.
//!
//! Full native pop-out console/log windows will be rendered in Phase 10.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct PopoutDescriptor {
    pub server_id: i64,
    pub title: String,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Default)]
pub struct WindowRegistry {
    popouts: BTreeMap<i64, PopoutDescriptor>,
}

impl WindowRegistry {
    /// Registers or updates a pop-out window request for a server (wired in Phase 10).
    #[allow(dead_code)]
    pub fn request_popout(&mut self, server_id: i64, server_name: &str) -> &PopoutDescriptor {
        self.popouts
            .entry(server_id)
            .or_insert_with(|| PopoutDescriptor {
                server_id,
                title: format!("Server Control Panel: {server_name}"),
                width: 800.0,
                height: 600.0,
            })
    }

    #[allow(dead_code)]
    pub fn close_popout(&mut self, server_id: i64) -> Option<PopoutDescriptor> {
        self.popouts.remove(&server_id)
    }

    pub fn active_popouts(&self) -> usize {
        self.popouts.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_and_removes_popout_descriptors() {
        let mut reg = WindowRegistry::default();
        let desc = reg.request_popout(42, "Alpha");
        assert_eq!(desc.title, "Server Control Panel: Alpha");
        assert_eq!(reg.active_popouts(), 1);
        reg.close_popout(42);
        assert_eq!(reg.active_popouts(), 0);
    }
}
