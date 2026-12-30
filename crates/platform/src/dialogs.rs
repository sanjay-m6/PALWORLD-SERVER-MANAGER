//! Native file and folder picker dialogs backed by `rfd`.

use std::path::PathBuf;

/// Mockable abstraction over native OS file/folder dialogs.
pub trait FileDialogs: Send + Sync {
    fn pick_folder(&self, title: &str) -> Option<PathBuf>;
    fn pick_file(&self, title: &str, filter_name: &str, extensions: &[&str]) -> Option<PathBuf>;
    fn save_file(
        &self,
        title: &str,
        default_name: &str,
        filter_name: &str,
        extensions: &[&str],
    ) -> Option<PathBuf>;
}

/// Production implementation using native OS dialogs via `rfd`.
#[derive(Debug, Default, Clone, Copy)]
pub struct NativeFileDialogs;

impl FileDialogs for NativeFileDialogs {
    fn pick_folder(&self, title: &str) -> Option<PathBuf> {
        rfd::FileDialog::new().set_title(title).pick_folder()
    }

    fn pick_file(&self, title: &str, filter_name: &str, extensions: &[&str]) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_title(title)
            .add_filter(filter_name, extensions)
            .pick_file()
    }

    fn save_file(
        &self,
        title: &str,
        default_name: &str,
        filter_name: &str,
        extensions: &[&str],
    ) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_title(title)
            .set_file_name(default_name)
            .add_filter(filter_name, extensions)
            .save_file()
    }
}
