//! Cached Level 2 pre-blurred backdrop image generation.
//!
//! Runs once off the UI thread (downsampled Gaussian approximation via `imageops::fast_blur`)
//! so translucent glass panels achieve genuine frosted depth at zero per-frame GPU blur cost.

use std::sync::OnceLock;

use iced::widget::image::Handle;
use image::imageops::FilterType;

#[cfg(test)]
const DEFAULT_BACKDROP_JPEG: &[u8] = include_bytes!("../../../../assets/backgrounds/pal1.jpeg");
const SERVER_CARD_ART_1: &[u8] = include_bytes!("../../../../assets/backgrounds/pal1.jpeg");
const SPLASH_ARTWORK_JPEG: &[u8] = include_bytes!("../../../../assets/backgrounds/pal2.jpeg");
const SERVER_CARD_ART_3: &[u8] = include_bytes!("../../../../assets/backgrounds/pal3.jpeg");
const SERVER_CARD_ART_4: &[u8] = include_bytes!("../../../../assets/backgrounds/pal4.jpeg");
const SERVER_CARD_ART_5: &[u8] = include_bytes!("../../../../assets/backgrounds/pal5.jpeg");

static CACHED_BLURRED_BACKDROP: OnceLock<Option<Handle>> = OnceLock::new();
static CACHED_SPLASH_ARTWORK: OnceLock<Option<Handle>> = OnceLock::new();
static CACHED_SERVER_CARDS: OnceLock<[Option<Handle>; 5]> = OnceLock::new();

/// Returns a deterministic cached artwork banner (`400×120` RGBA) for a server card,
/// cropping out the baked top-left logo and applying a dark bottom scrim for legibility.
/// At most five small handles are ever decoded regardless of server count.
pub fn cached_server_card_artwork(server_id: i64) -> Option<Handle> {
    let bank = CACHED_SERVER_CARDS.get_or_init(|| {
        [
            build_card_banner(SERVER_CARD_ART_1, 400, 120),
            build_card_banner(SPLASH_ARTWORK_JPEG, 400, 120),
            build_card_banner(SERVER_CARD_ART_3, 400, 120),
            build_card_banner(SERVER_CARD_ART_4, 400, 120),
            build_card_banner(SERVER_CARD_ART_5, 400, 120),
        ]
    });
    let idx = (server_id.unsigned_abs() % 5) as usize;
    bank[idx].clone()
}

/// Decodes `bytes`, crops out the top wordmark band, scales to `target_w × target_h`,
/// and applies a dark gradient scrim protecting status badges and card content edges.
pub fn build_card_banner(bytes: &[u8], target_w: u32, target_h: u32) -> Option<Handle> {
    let decoded = image::load_from_memory(bytes).ok()?;
    let (src_w, src_h) = (decoded.width(), decoded.height());
    if src_w < 32 || src_h < 32 {
        return None;
    }
    let crop_y = (src_h as f32 * 0.22).round() as u32;
    let crop_h = src_h.saturating_sub(crop_y).max(32);
    let cropped = decoded.crop_imm(0, crop_y, src_w, crop_h);
    let out_w = target_w.max(64);
    let out_h = target_h.max(32);
    let resized = cropped.resize_to_fill(out_w, out_h, FilterType::Triangle);
    let mut rgba = resized.to_rgba8();

    let (bg_r, bg_g, bg_b) = (12.0_f32, 19.0_f32, 31.0_f32);
    for y in 0..out_h {
        let ny = y as f32 / (out_h.saturating_sub(1).max(1)) as f32;
        let top = (1.0 - (ny / 0.35).clamp(0.0, 1.0)).powi(2) * 0.34;
        let bottom = ((ny - 0.30) / 0.70).clamp(0.0, 1.0).powf(1.4) * 0.78;
        let scrim = top.max(bottom).max(0.20).clamp(0.20, 0.90);
        let keep = 1.0 - scrim;
        for x in 0..out_w {
            let px = rgba.get_pixel_mut(x, y);
            px[0] = (px[0] as f32 * 0.88 * keep + bg_r * scrim)
                .round()
                .clamp(0.0, 255.0) as u8;
            px[1] = (px[1] as f32 * 0.94 * keep + bg_g * scrim)
                .round()
                .clamp(0.0, 255.0) as u8;
            px[2] = (px[2] as f32 * 1.02 * keep + bg_b * scrim)
                .round()
                .clamp(0.0, 255.0) as u8;
            px[3] = 255;
        }
    }

    let (w, h) = rgba.dimensions();
    Some(Handle::from_rgba(w, h, rgba.into_raw()))
}

/// Computes or returns the cached downsampled pre-blurred backdrop handle.
/// Safe to call repeatedly across redraws — decoding and blurring run at most once.
///
/// Uses `pal2.jpeg` cropped below the baked top-left logo so the main workspace shares
/// the same cool dark-navy / cyan palette as the Phase 3 startup splash.
pub fn cached_blurred_backdrop() -> Option<Handle> {
    CACHED_BLURRED_BACKDROP
        .get_or_init(|| build_cropped_blurred_backdrop(SPLASH_ARTWORK_JPEG, 0.21, 320, 180, 14.0))
        .clone()
}

/// Computes or returns the cached splash artwork handle prepared from `pal2.jpeg`.
///
/// Crops toward the right-side focal area (keeping the moon and glowing cyan creature
/// clear of the left branding column and excluding the top-left baked logo) and applies
/// a smooth directional dark navy gradient scrim once off the UI thread.
pub fn cached_splash_artwork() -> Option<Handle> {
    CACHED_SPLASH_ARTWORK
        .get_or_init(|| build_splash_artwork(SPLASH_ARTWORK_JPEG, 600, 340))
        .clone()
}

/// Decodes `bytes`, crops for right-side visual focus, resizes to `target_w × target_h`,
/// and composites a smooth dark navy directional scrim for legible foreground text.
pub fn build_splash_artwork(bytes: &[u8], target_w: u32, target_h: u32) -> Option<Handle> {
    let decoded = image::load_from_memory(bytes).ok()?;
    let (src_w, src_h) = (decoded.width(), decoded.height());
    if src_w < 32 || src_h < 32 {
        return None;
    }

    // Focus on the right ~75% and lower ~81% of pal2.jpeg so the baked top-left
    // "PALWORLD" wordmark is completely excluded while the cyan creature and moon frame the right.
    let crop_x = (src_w as f32 * 0.25).round() as u32;
    let crop_y = (src_h as f32 * 0.19).round() as u32;
    let crop_w = src_w.saturating_sub(crop_x).max(32);
    let crop_h = src_h.saturating_sub(crop_y).max(32);
    let cropped = decoded.crop_imm(crop_x, crop_y, crop_w, crop_h);

    let out_w = target_w.max(64);
    let out_h = target_h.max(64);
    let resized = cropped.resize_to_fill(out_w, out_h, FilterType::Triangle);
    let mut rgba = resized.to_rgba8();

    // Base dark navy (#090E17) directional scrim matching psm_theme::palette::dark::BG_PRIMARY.
    let (bg_r, bg_g, bg_b) = (9.0_f32, 14.0_f32, 23.0_f32);
    for y in 0..out_h {
        let ny = y as f32 / (out_h.saturating_sub(1).max(1)) as f32;
        // Subtle top vignette + stronger bottom scrim protecting status bar readability.
        let top_scrim = (1.0 - (ny / 0.26).clamp(0.0, 1.0)).powi(2) * 0.30;
        let bottom_scrim = ((ny - 0.64) / 0.36).clamp(0.0, 1.0).powi(2) * 0.72;
        let vert_scrim = top_scrim.max(bottom_scrim);

        for x in 0..out_w {
            let nx = x as f32 / (out_w.saturating_sub(1).max(1)) as f32;
            // Left branding area stays strongly dark; right artwork emerges smoothly.
            let t = ((nx - 0.18) / 0.64).clamp(0.0, 1.0);
            let smooth = t * t * (3.0 - 2.0 * t);
            let horiz_scrim = 0.96 - smooth * 0.64; // 0.96 on left -> 0.32 on right
            let right_edge = ((nx - 0.88) / 0.12).clamp(0.0, 1.0) * 0.14;
            let scrim = (horiz_scrim.max(vert_scrim) + right_edge).clamp(0.24, 0.97);
            let keep = 1.0 - scrim;

            let px = rgba.get_pixel_mut(x, y);
            // Slightly cool and restrain saturation for cohesive frosted glass look.
            let r = px[0] as f32 * 0.86;
            let g = px[1] as f32 * 0.94;
            let b = (px[2] as f32 * 1.02).min(255.0);
            px[0] = (r * keep + bg_r * scrim).round().clamp(0.0, 255.0) as u8;
            px[1] = (g * keep + bg_g * scrim).round().clamp(0.0, 255.0) as u8;
            px[2] = (b * keep + bg_b * scrim).round().clamp(0.0, 255.0) as u8;
            px[3] = 255;
        }
    }

    let (w, h) = rgba.dimensions();
    Some(Handle::from_rgba(w, h, rgba.into_raw()))
}

/// Decodes `bytes`, crops away the top fraction (`crop_top_frac`), downsamples to
/// `target_w × target_h`, applies `fast_blur(sigma)`, and returns an RGBA `Handle`.
pub fn build_cropped_blurred_backdrop(
    bytes: &[u8],
    crop_top_frac: f32,
    target_w: u32,
    target_h: u32,
    sigma: f32,
) -> Option<Handle> {
    let decoded = image::load_from_memory(bytes).ok()?;
    let (src_w, src_h) = (decoded.width(), decoded.height());
    if src_w < 32 || src_h < 32 {
        return None;
    }
    let crop_y = (src_h as f32 * crop_top_frac.clamp(0.0, 0.5)).round() as u32;
    let crop_h = src_h.saturating_sub(crop_y).max(32);
    let cropped = decoded.crop_imm(0, crop_y, src_w, crop_h);
    let small = cropped.resize_to_fill(target_w.max(32), target_h.max(32), FilterType::Triangle);
    let blurred = image::imageops::fast_blur(&small.to_rgba8(), sigma.max(0.5));
    let (w, h) = blurred.dimensions();
    Some(Handle::from_rgba(w, h, blurred.into_raw()))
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

    #[test]
    fn builds_splash_artwork_and_rejects_invalid_bytes() {
        let handle = build_splash_artwork(SPLASH_ARTWORK_JPEG, 300, 170);
        assert!(
            handle.is_some(),
            "expected pal2.jpeg to decode and compose splash artwork cleanly"
        );
        assert!(
            build_splash_artwork(b"not-an-image", 300, 170).is_none(),
            "invalid decorative image must return None for safe fallback"
        );
    }
}
