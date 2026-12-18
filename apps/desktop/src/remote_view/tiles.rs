//! The remote picture as GPU tiles: the framebuffer is cut into [`TILE`]-pixel squares; only damaged tiles are
//! re-uploaded, and they are painted letterboxed into the pane ([`Fit`]).

use gpui::{Bounds, Corners, Pixels, RenderImage, Window, point, px, size as gsize};
use myxterm_remote_display::{Damage, Fit, Framebuffer, Rect};
use std::sync::Arc;

/// Tile side in remote pixels.
pub const TILE: u16 = 256;

/// One uploaded tile.
pub struct Tile {
    pub rect: Rect,
    pub image: Arc<RenderImage>,
}

/// The tiles of a `w` x `h` desktop: [`TILE`]-sized squares in rows, the last row and column cut to the edge.
pub fn tiles_for(w: u16, h: u16) -> Vec<Rect> {
    let mut out = Vec::new();
    let mut y = 0;
    while y < h {
        let th = TILE.min(h - y);
        let mut x = 0;
        while x < w {
            let tw = TILE.min(w - x);
            out.push(Rect { x, y, w: tw, h: th });
            x += tw;
        }
        y += th;
    }
    out
}

/// The indices of the tiles `damage` touches (all of them when it is full).
pub fn stale(tiles: &[Rect], damage: &Damage) -> Vec<usize> {
    if damage.is_empty() {
        return Vec::new();
    }
    (0..tiles.len())
        .filter(|&i| damage.is_full() || damage.rects().iter().any(|r| r.intersects(&tiles[i])))
        .collect()
}

/// One tile as an image. The helper's alpha byte is forced opaque (remote pixels are never transparent).
pub fn tile_image(fb: &Framebuffer, r: Rect) -> Option<Arc<RenderImage>> {
    let mut buf = vec![0u8; usize::from(r.w) * usize::from(r.h) * 4];
    fb.copy_rect(r, &mut buf).ok()?;
    for px in buf.as_chunks_mut::<4>().0 {
        px[3] = 0xFF;
    }
    let img = image::RgbaImage::from_raw(u32::from(r.w), u32::from(r.h), buf)?;
    Some(Arc::new(RenderImage::new([image::Frame::new(img)])))
}

/// Re-uploads what changed: every tile after a size change (`generation` moved, or no tiles yet), else only the
/// damaged ones. Replaced images go to `retired` (the caller drops them from the window's atlas).
pub fn upload(
    fb: &mut Framebuffer,
    tiles: &mut Vec<Tile>,
    retired: &mut Vec<Arc<RenderImage>>,
    generation: &mut u64,
) {
    let (w, h) = (fb.width(), fb.height());
    if w == 0 || h == 0 {
        return;
    }
    let damage = fb.take_damage();
    if fb.generation() != *generation || tiles.is_empty() {
        *generation = fb.generation();
        retired.extend(tiles.drain(..).map(|t| t.image));
        for rect in tiles_for(w, h) {
            if let Some(image) = tile_image(fb, rect) {
                tiles.push(Tile { rect, image });
            }
        }
        return;
    }
    let rects: Vec<Rect> = tiles.iter().map(|t| t.rect).collect();
    for i in stale(&rects, &damage) {
        let t = &mut tiles[i];
        if let Some(image) = tile_image(fb, t.rect) {
            retired.push(std::mem::replace(&mut t.image, image));
        }
    }
}

/// Paints `tiles` of a `remote` desktop letterboxed into `bounds`, aspect kept.
///
/// Every tile edge is snapped to a whole device pixel (#354): at a fractional display scale (125 %, 150 %) or a
/// fractional fit the edges would otherwise fall between pixels, and the GPU's edge blending left a visible grid of
/// lines where tiles meet. Both edges of a tile come from the same function of the remote coordinate, so the right
/// edge of one tile is exactly the left edge of the next: no gap and no overlap.
pub fn paint(
    bounds: Bounds<Pixels>,
    remote: (u16, u16),
    tiles: Vec<(Rect, Arc<RenderImage>)>,
    window: &mut Window,
) {
    if remote.0 == 0 || remote.1 == 0 {
        return;
    }
    let fit = Fit::new(
        f32::from(bounds.size.width),
        f32::from(bounds.size.height),
        remote.0,
        remote.1,
    );
    let scale = fit.w / f32::from(remote.0);
    let device = window.scale_factor();
    let x0 = f32::from(bounds.origin.x) + fit.x;
    let y0 = f32::from(bounds.origin.y) + fit.y;
    for (r, img) in tiles {
        let (left, right) = snapped_span(x0, scale, device, r.x, r.w);
        let (top, bottom) = snapped_span(y0, scale, device, r.y, r.h);
        let tb = Bounds {
            origin: point(px(left), px(top)),
            size: gsize(px(right - left), px(bottom - top)),
        };
        let _ = window.paint_image(tb, tb, Corners::default(), img, 0, false);
    }
}

/// The logical start and end of a tile that covers remote pixels `start .. start + len`, placed at `origin` with
/// `scale` logical pixels per remote pixel, both ends rounded to a whole device pixel (`device` = window scale
/// factor). Adjacent tiles share the edge value because it depends only on the remote coordinate.
pub fn snapped_span(origin: f32, scale: f32, device: f32, start: u16, len: u16) -> (f32, f32) {
    let device = if device.is_finite() && device > 0.0 {
        device
    } else {
        1.0
    };
    let edge = |at: u16| ((origin + f32::from(at) * scale) * device).round() / device;
    (edge(start), edge(start.saturating_add(len)))
}

#[cfg(test)]
mod snap_tests {
    use super::*;

    /// Tiles of a desktop, laid side by side at fractional fits and display scales, meet exactly on whole device
    /// pixels: no gap, no overlap (#354).
    #[test]
    fn adjacent_tiles_share_whole_device_pixel_edges() {
        for device in [1.0_f32, 1.25, 1.5, 1.75, 2.0] {
            for (origin, scale) in [
                (0.0, 1.0),
                (7.3, 0.6667),
                (12.5, 0.8333),
                (3.1, 1.137),
                (0.4, 0.5003),
            ] {
                let tiles = tiles_for(1920, 1080);
                for (i, a) in tiles.iter().enumerate() {
                    let (l, r) = snapped_span(origin, scale, device, a.x, a.w);
                    for v in [l, r] {
                        let d = v * device;
                        assert!(
                            (d - d.round()).abs() < 1e-3,
                            "edge {v} is not on a device pixel at {device}"
                        );
                    }
                    assert!(r > l, "tile {i} has no width");
                    if let Some(b) = tiles.get(i + 1).filter(|b| b.y == a.y) {
                        let (nl, _) = snapped_span(origin, scale, device, b.x, b.w);
                        assert_eq!(
                            r.to_bits(),
                            nl.to_bits(),
                            "gap or overlap between tiles {i} and {}",
                            i + 1
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_whole_picture_keeps_its_size_within_a_device_pixel() {
        for device in [1.0_f32, 1.25, 1.5, 1.75] {
            let (l, r) = snapped_span(10.0, 0.75, device, 0, 1920);
            assert!(((r - l) - 1440.0).abs() <= 1.0 / device + 1e-3);
        }
    }

    #[test]
    fn a_bad_scale_factor_falls_back_to_one() {
        assert_eq!(snapped_span(0.4, 1.0, 0.0, 0, 10), (0.0, 10.0));
        assert_eq!(snapped_span(0.4, 1.0, f32::NAN, 0, 10), (0.0, 10.0));
    }
}
