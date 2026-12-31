//! Bounded per-task installation console buffer capped by BOTH line count and total bytes.
//! Coalesces repetitive progress updates and redacts secrets before storage.

use std::collections::VecDeque;

use crate::steamcmd_engine::parser::redact_steam_line;

pub const MAX_CONSOLE_LINES: usize = 3_000;
pub const MAX_CONSOLE_BYTES: usize = 1_572_864; // 1.5 MiB per active task
pub const MAX_LINE_BYTES: usize = 4_096;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogSeverity {
    #[default]
    Info,
    Warning,
    Error,
    Stderr,
}

impl LogSeverity {
    pub const fn label(self) -> &'static str {
        match self {
            LogSeverity::Info => "INFO",
            LogSeverity::Warning => "WARN",
            LogSeverity::Error => "ERR",
            LogSeverity::Stderr => "STDERR",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ConsoleLine {
    pub seq: u64,
    pub timestamp: String,
    pub severity: LogSeverity,
    pub stage: &'static str,
    pub text: String,
    pub is_progress: bool,
}

#[derive(Debug, Clone)]
pub struct BoundedConsoleBuffer {
    lines: VecDeque<ConsoleLine>,
    total_bytes: usize,
    max_lines: usize,
    max_bytes: usize,
    next_seq: u64,
    dropped_count: u64,
}

impl Default for BoundedConsoleBuffer {
    fn default() -> Self {
        Self::new(MAX_CONSOLE_LINES, MAX_CONSOLE_BYTES)
    }
}

impl BoundedConsoleBuffer {
    pub fn new(max_lines: usize, max_bytes: usize) -> Self {
        Self {
            lines: VecDeque::with_capacity(max_lines.min(256)),
            total_bytes: 0,
            max_lines: max_lines.max(16),
            max_bytes: max_bytes.max(1024),
            next_seq: 1,
            dropped_count: 0,
        }
    }

    pub fn push(
        &mut self,
        timestamp: impl Into<String>,
        severity: LogSeverity,
        stage: &'static str,
        raw_text: &str,
        is_progress: bool,
    ) {
        let mut safe = redact_steam_line(raw_text);
        if safe.len() > MAX_LINE_BYTES {
            let mut end = MAX_LINE_BYTES;
            while !safe.is_char_boundary(end) {
                end -= 1;
            }
            safe.truncate(end);
            safe.push_str("… [truncated]");
        }

        // Coalesce consecutive carriage-return progress lines to keep the buffer crisp.
        if is_progress {
            if let Some(last) = self.lines.back_mut() {
                if last.is_progress && last.stage == stage && last.severity == severity {
                    self.total_bytes = self.total_bytes.saturating_sub(last.text.len());
                    last.timestamp = timestamp.into();
                    last.text = safe;
                    self.total_bytes = self.total_bytes.saturating_add(last.text.len());
                    self.evict_excess();
                    return;
                }
            }
        }

        let entry_bytes = safe.len();
        let line = ConsoleLine {
            seq: self.next_seq,
            timestamp: timestamp.into(),
            severity,
            stage,
            text: safe,
            is_progress,
        };
        self.next_seq += 1;
        self.total_bytes = self.total_bytes.saturating_add(entry_bytes);
        self.lines.push_back(line);
        self.evict_excess();
    }

    fn evict_excess(&mut self) {
        while self.lines.len() > self.max_lines
            || (self.total_bytes > self.max_bytes && self.lines.len() > 1)
        {
            if let Some(old) = self.lines.pop_front() {
                self.total_bytes = self.total_bytes.saturating_sub(old.text.len());
                self.dropped_count += 1;
            } else {
                break;
            }
        }
    }

    pub fn lines(&self) -> impl Iterator<Item = &ConsoleLine> {
        self.lines.iter()
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn total_bytes(&self) -> usize {
        self.total_bytes
    }

    pub fn dropped_count(&self) -> u64 {
        self.dropped_count
    }

    pub fn clear_visible(&mut self) {
        self.lines.clear();
        self.total_bytes = 0;
    }

    /// Exports sanitized diagnostics text respecting an optional search query and severity filter.
    pub fn export_filtered(&self, query: &str, severity_filter: Option<LogSeverity>) -> String {
        let q = query.trim().to_ascii_lowercase();
        let mut out = String::new();
        for l in &self.lines {
            if let Some(req) = severity_filter {
                if l.severity != req {
                    continue;
                }
            }
            if !q.is_empty() && !l.text.to_ascii_lowercase().contains(&q) {
                continue;
            }
            out.push('[');
            out.push_str(&l.timestamp);
            out.push_str("] [");
            out.push_str(l.severity.label());
            out.push_str("] [");
            out.push_str(l.stage);
            out.push_str("] ");
            out.push_str(&l.text);
            out.push('\n');
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_enforces_line_and_byte_caps_coalesces_progress_and_redacts() {
        let mut buf = BoundedConsoleBuffer::new(30, 1200);
        // Very long line gets capped cleanly.
        let huge = "A".repeat(12_000);
        buf.push("00:00:01", LogSeverity::Info, "Download", &huge, false);
        assert!(buf.total_bytes() <= MAX_LINE_BYTES + 32);

        // Coalesces repetitive progress updates.
        for i in 0..10 {
            buf.push(
                "00:00:02",
                LogSeverity::Info,
                "Download",
                &format!("progress {i}%"),
                true,
            );
        }
        assert_eq!(buf.lines().filter(|l| l.is_progress).count(), 1);

        // Redacts secret text.
        buf.push(
            "00:00:03",
            LogSeverity::Info,
            "Auth",
            "password=UltraSecretValue",
            false,
        );
        assert!(!buf.export_filtered("", None).contains("UltraSecretValue"));

        // Stress test line & byte limits with 1000 lines.
        for i in 0..1000 {
            buf.push(
                "00:00:04",
                LogSeverity::Info,
                "Download",
                &format!("entry #{i} payload"),
                false,
            );
        }
        assert!(buf.len() <= 30);
        assert!(buf.total_bytes() <= 1200);
        assert!(buf.dropped_count() > 900);
    }
}
