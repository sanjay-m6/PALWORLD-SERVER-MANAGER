//! Monotonic, honest transfer rate, rolling average, peak, and ETA calculator.
//! Never fabricates bytes, speeds, or ETA during indeterminate or non-download stages.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub const MAX_TRANSFER_POINTS: usize = 180;
const SLEEP_GAP_THRESHOLD: Duration = Duration::from_secs(30);
const STALE_SPEED_TIMEOUT: Duration = Duration::from_secs(5);
const MIN_ETA_SPEED_BPS: f64 = 1024.0; // 1 KiB/s minimum stable rate for ETA

#[derive(Debug, Clone, Copy)]
pub struct TransferPoint {
    pub elapsed_secs: f32,
    pub speed_bps: f64,
    pub bytes_downloaded: u64,
}

#[derive(Debug)]
pub struct TransferTracker {
    started_at: Instant,
    last_sample_at: Option<Instant>,
    last_bytes: Option<u64>,
    rolling_window: VecDeque<f64>,
    history: VecDeque<TransferPoint>,
    bytes_downloaded: Option<u64>,
    bytes_total: Option<u64>,
    speed_bps: Option<f64>,
    avg_speed_bps: Option<f64>,
    peak_speed_bps: Option<f64>,
}

impl TransferTracker {
    pub fn new(now: Instant) -> Self {
        Self {
            started_at: now,
            last_sample_at: None,
            last_bytes: None,
            rolling_window: VecDeque::with_capacity(8),
            history: VecDeque::with_capacity(MAX_TRANSFER_POINTS),
            bytes_downloaded: None,
            bytes_total: None,
            speed_bps: None,
            avg_speed_bps: None,
            peak_speed_bps: None,
        }
    }

    pub fn reset_for_retry(&mut self, now: Instant) {
        *self = Self::new(now);
    }

    pub fn record_download_sample(
        &mut self,
        bytes_dl: u64,
        bytes_total: Option<u64>,
        now: Instant,
    ) {
        if let Some(t) = bytes_total {
            if t > 0 {
                self.bytes_total = Some(t);
            }
        }

        // Detect counter reset or sleep/resume discontinuity.
        if let Some(prev_at) = self.last_sample_at {
            let dt = now.saturating_duration_since(prev_at);
            if dt >= SLEEP_GAP_THRESHOLD {
                self.rolling_window.clear();
                self.last_bytes = Some(bytes_dl);
                self.last_sample_at = Some(now);
                self.bytes_downloaded = Some(bytes_dl);
                self.speed_bps = None;
                return;
            }
            if let Some(prev_b) = self.last_bytes {
                if bytes_dl < prev_b {
                    // Counter reset (e.g. new depot or retry) — do NOT emit negative speed.
                    self.rolling_window.clear();
                    self.last_bytes = Some(bytes_dl);
                    self.last_sample_at = Some(now);
                    self.bytes_downloaded = Some(bytes_dl);
                    self.speed_bps = None;
                    return;
                }
                let secs = dt.as_secs_f64();
                if secs >= 0.2 {
                    let delta = bytes_dl - prev_b;
                    let rate = delta as f64 / secs;
                    if rate.is_finite() && rate >= 0.0 {
                        if self.rolling_window.len() >= 6 {
                            self.rolling_window.pop_front();
                        }
                        self.rolling_window.push_back(rate);
                        let smooth = self.rolling_window.iter().sum::<f64>()
                            / self.rolling_window.len() as f64;
                        self.speed_bps = Some(smooth);
                        self.peak_speed_bps =
                            Some(self.peak_speed_bps.map_or(smooth, |p| p.max(smooth)));

                        let elapsed_all =
                            now.saturating_duration_since(self.started_at).as_secs_f64();
                        if elapsed_all >= 0.5 && bytes_dl > 0 {
                            let avg = bytes_dl as f64 / elapsed_all;
                            if avg.is_finite() && avg >= 0.0 {
                                self.avg_speed_bps = Some(avg);
                            }
                        }

                        if self.history.len() >= MAX_TRANSFER_POINTS {
                            self.history.pop_front();
                        }
                        self.history.push_back(TransferPoint {
                            elapsed_secs: elapsed_all as f32,
                            speed_bps: smooth,
                            bytes_downloaded: bytes_dl,
                        });
                    }
                    self.last_bytes = Some(bytes_dl);
                    self.last_sample_at = Some(now);
                }
            }
        } else {
            self.last_sample_at = Some(now);
            self.last_bytes = Some(bytes_dl);
        }
        self.bytes_downloaded = Some(bytes_dl);
    }

    /// Decays active download speed when no fresh download delta arrived recently.
    pub fn tick_decay(&mut self, now: Instant) {
        if let Some(last) = self.last_sample_at {
            if now.saturating_duration_since(last) > STALE_SPEED_TIMEOUT {
                self.speed_bps = Some(0.0);
                self.rolling_window.clear();
            }
        }
    }

    /// Computes ETA ONLY while actively downloading with known total and stable positive rate.
    pub fn eta_seconds(&self, is_downloading: bool) -> Option<u64> {
        if !is_downloading {
            return None;
        }
        let dl = self.bytes_downloaded?;
        let total = self.bytes_total?;
        if total == 0 || dl >= total {
            return None;
        }
        if self.rolling_window.len() < 2 {
            return None;
        }
        let rate = self
            .speed_bps
            .filter(|r| r.is_finite() && *r >= MIN_ETA_SPEED_BPS)?;
        let rem = total.saturating_sub(dl) as f64;
        let secs = rem / rate;
        if secs.is_finite() && (0.0..86_400.0 * 30.0).contains(&secs) {
            Some(secs.ceil() as u64)
        } else {
            None
        }
    }

    pub fn elapsed_seconds(&self, now: Instant) -> u64 {
        now.saturating_duration_since(self.started_at).as_secs()
    }

    pub fn bytes_downloaded(&self) -> Option<u64> {
        self.bytes_downloaded
    }

    pub fn bytes_total(&self) -> Option<u64> {
        self.bytes_total
    }

    pub fn speed_bps(&self) -> Option<f64> {
        self.speed_bps
    }

    pub fn avg_speed_bps(&self) -> Option<f64> {
        self.avg_speed_bps
    }

    pub fn peak_speed_bps(&self) -> Option<f64> {
        self.peak_speed_bps
    }

    pub fn history(&self) -> Vec<TransferPoint> {
        self.history.iter().copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_valid_rates_handles_resets_sleep_and_unknown_totals() {
        let t0 = Instant::now();
        let mut tr = TransferTracker::new(t0);
        // No samples -> everything None, no fake zero ETA.
        assert_eq!(tr.speed_bps(), None);
        assert_eq!(tr.eta_seconds(true), None);

        // First sample establishes baseline without inventing rate.
        tr.record_download_sample(1_000_000, None, t0);
        assert_eq!(tr.speed_bps(), None);
        assert_eq!(tr.eta_seconds(true), None);

        // Second & third samples establish stable rate.
        tr.record_download_sample(3_000_000, Some(10_000_000), t0 + Duration::from_secs(1));
        assert!(
            tr.eta_seconds(true).is_none(),
            "single delta not yet stable"
        );
        tr.record_download_sample(5_000_000, Some(10_000_000), t0 + Duration::from_secs(2));
        let rate = tr.speed_bps().unwrap();
        assert!(rate > 1_500_000.0 && rate < 2_500_000.0);
        assert!(tr.eta_seconds(true).is_some());
        assert_eq!(tr.eta_seconds(false), None, "no ETA outside downloading");

        // Counter reset clears speed cleanly without underflow.
        tr.record_download_sample(100, Some(10_000_000), t0 + Duration::from_secs(3));
        assert_eq!(tr.speed_bps(), None);

        // Sleep gap resets rolling window.
        tr.record_download_sample(5_000_000, Some(10_000_000), t0 + Duration::from_secs(90));
        assert_eq!(tr.speed_bps(), None);
    }
}
