//! Embedded local font bundles (Inter v4.1 and JetBrains Mono v2.304).
//!
//! Registered once with Iced before the first frame via `register_fonts`.

use std::borrow::Cow;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const INTER_REGULAR: &[u8] = include_bytes!("../../../../assets/fonts/inter/Inter-Regular.ttf");
pub const INTER_MEDIUM: &[u8] = include_bytes!("../../../../assets/fonts/inter/Inter-Medium.ttf");
pub const INTER_SEMIBOLD: &[u8] =
    include_bytes!("../../../../assets/fonts/inter/Inter-SemiBold.ttf");
pub const INTER_BOLD: &[u8] = include_bytes!("../../../../assets/fonts/inter/Inter-Bold.ttf");

pub const JETBRAINS_MONO_REGULAR: &[u8] =
    include_bytes!("../../../../assets/fonts/jetbrains-mono/JetBrainsMono-Regular.ttf");
pub const JETBRAINS_MONO_MEDIUM: &[u8] =
    include_bytes!("../../../../assets/fonts/jetbrains-mono/JetBrainsMono-Medium.ttf");
pub const JETBRAINS_MONO_SEMIBOLD: &[u8] =
    include_bytes!("../../../../assets/fonts/jetbrains-mono/JetBrainsMono-SemiBold.ttf");

static REGISTRATION_COUNT: AtomicUsize = AtomicUsize::new(0);

/// All bundled font byte slices in registration order.
pub fn bundled_fonts() -> Vec<Cow<'static, [u8]>> {
    REGISTRATION_COUNT.fetch_add(1, Ordering::Relaxed);
    vec![
        Cow::Borrowed(INTER_REGULAR),
        Cow::Borrowed(INTER_MEDIUM),
        Cow::Borrowed(INTER_SEMIBOLD),
        Cow::Borrowed(INTER_BOLD),
        Cow::Borrowed(JETBRAINS_MONO_REGULAR),
        Cow::Borrowed(JETBRAINS_MONO_MEDIUM),
        Cow::Borrowed(JETBRAINS_MONO_SEMIBOLD),
    ]
}

/// Number of times `bundled_fonts()` was requested in this process (should be 1 in production).
pub fn registration_requests() -> usize {
    REGISTRATION_COUNT.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_valid_sfnt(bytes: &[u8]) -> bool {
        bytes.len() > 1000
            && (bytes.starts_with(&[0x00, 0x01, 0x00, 0x00]) || bytes.starts_with(b"OTTO"))
    }

    #[test]
    fn all_bundled_fonts_are_valid_sfnt_files() {
        for (name, bytes) in [
            ("Inter-Regular", INTER_REGULAR),
            ("Inter-Medium", INTER_MEDIUM),
            ("Inter-SemiBold", INTER_SEMIBOLD),
            ("Inter-Bold", INTER_BOLD),
            ("JetBrainsMono-Regular", JETBRAINS_MONO_REGULAR),
            ("JetBrainsMono-Medium", JETBRAINS_MONO_MEDIUM),
            ("JetBrainsMono-SemiBold", JETBRAINS_MONO_SEMIBOLD),
        ] {
            assert!(is_valid_sfnt(bytes), "{name} failed SFNT header check");
        }
    }
}
