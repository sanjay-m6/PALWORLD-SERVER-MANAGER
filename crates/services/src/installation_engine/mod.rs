//! Modular, non-blocking installation task engine primitives:
//! typed lifecycle state machine, bounded console buffer, honest transfer metrics,
//! read-only preflight checks, file verification, diagnostics, and owned child process runner.

pub mod buffer;
pub mod metrics;
pub mod preflight;
pub mod runner;
pub mod types;
pub mod verification;

pub use buffer::{BoundedConsoleBuffer, ConsoleLine, LogSeverity};
pub use metrics::{TransferPoint, TransferTracker};
pub use preflight::{run_preflight, PreflightCheckItem, PreflightReport, PreflightStatus};
pub use runner::{run_owned_process, ProcessOutcome, ProcessStreamLine};
pub use types::{InstallationJobSnapshot, OperationKind, QueuedJobSummary, TaskLifecycle};
pub use verification::{diagnose_failure, verify_installation, VerificationResult};
