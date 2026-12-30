//! Native startup splash architecture, state machine, initialization coordinator,
//! recovery diagnostics, animation choreography, and window transition policy.

pub mod animation;
pub mod coordinator;
pub mod copy;
pub mod first_launch;
#[cfg(feature = "startup-preview")]
pub mod preview;
pub mod progress;
pub mod recovery;
pub mod stage;
pub mod state;
pub mod timing;
pub mod transition;

pub use animation::SplashAnimations;
pub use coordinator::{CancelHandle, StartupEvent};
pub use first_launch::LaunchContext;
pub use state::{StartupMachine, StartupState, WindowPhase};

/// Parsed startup command-line options.
#[derive(Debug, Clone, Default)]
pub struct LaunchOptions {
    pub safe_mode: bool,
    pub compact_splash: bool,
}

impl LaunchOptions {
    pub fn from_args(args: &[String]) -> Self {
        Self {
            safe_mode: args.iter().any(|a| a == "--safe-mode"),
            compact_splash: args.iter().any(|a| a == "--compact-splash"),
        }
    }
}
