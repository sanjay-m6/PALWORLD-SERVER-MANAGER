//! Cached Level 2 pre-blurred backdrop image generation.
//!
//! Runs once off the UI thread (downsampled Gaussian approximation via `imageops::fast_blur`)
//! so translucent glass panels achieve genuine frosted depth at zero per-frame GPU blur cost.

use std::sync::OnceLock;

use iced::widget::image::Handle;
use image::imageops::FilterType;

const DEFAULT_BACKDROP_JPEG: &[u8] = include_bytes!("../../../../assets/backgrounds/pal1.jpeg");

static CACHED_BLURRED_BACKDROP: OnceLock<Option<Handle>> = OnceLock::new();

/// Computes or returns the cached downsampled pre-blurred backdrop handle.
/// Safe to call repeatedly across redraws — decoding and blurring run at most once.
pub fn cached_blurred_backdrop() -> Option<Handle> {
    CACHED_BLURRED_BACKDROP
        .get_or_init(|| build_blurred_backdrop(DEFAULT_BACKDROP_JPEG, 320, 180, 12.0))
        .clone()
}

/// Decodes `bytes`, downsamples to `target_w × target_h`, applies `fast_blur(sigma)`,
/// and returns an RGBA `Handle` suitable for `iced::widget::image`.
pub fn build_blurred_backdrop(
    bytes: &[u8],
    target_w: u32,
    target_h: u32,
    sigma: f32,
) -> Option<Handle> {
    let decoded = image::load_from_memory(bytes).ok()?;
    let small = decoded.resize_to_fill(target_w.max(32), target_h.max(32), FilterType::Triangle);
    let blurred = image::imageops::fast_blur(&small.to_rgba8(), sigma.max(0.5));
    let (w, h) = blurred.dimensions();
    Some(Handle::from_rgba(w, h, blurred.into_raw()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_cached_pre_blurred_backdrop() {
        let handle = build_blurred_backdrop(DEFAULT_BACKDROP_JPEG, 160, 90, 8.0);
        assert!(
            handle.is_some(),
            "expected pal1.jpeg to decode and blur cleanly"
        );
    }
}
