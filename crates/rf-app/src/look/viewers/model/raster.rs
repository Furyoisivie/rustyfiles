//! The triangles drawn by the processor, on every core. (GPUI takes finished pictures, not geometry.)

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};

use super::mesh::{Mesh, Point, Triangle, at_once, cores};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    /// Where the part's middle is, from the view's middle, in parts of the view's shorter side.
    pub pan: (f32, f32),
}

impl Default for Camera {
    fn default() -> Self {
        Self { yaw: -0.6, pitch: 0.5, zoom: 1.0, pan: (0.0, 0.0) }
    }
}

/// The picture in straight BGRA, transparent around the part; nothing once `stop` is set.
pub fn draw(mesh: &Mesh, cam: Camera, (w, h): (usize, usize), stop: &AtomicBool) -> Option<Vec<u8>> {
    let (ys, yc) = cam.yaw.sin_cos();
    let (ps, pc) = cam.pitch.sin_cos();
    let side = w.min(h) as f32;
    let scale = side * 0.47 * cam.zoom;
    let (cx, cy) = (w as f32 * 0.5 + cam.pan.0 * side, h as f32 * 0.5 + cam.pan.1 * side);
    // (x and y in pixels, z towards the eye in the same measure)
    let project = |[x, y, z]: Point| {
        let deep = z * yc - x * ys;
        [cx + (x * yc + z * ys) * scale, cy - (y * pc - deep * ps) * scale, (y * ps + deep * pc) * scale]
    };
    // All threads draw into one picture. A pixel is its depth in the high half and its colour in the low one: the nearest is the greatest
    // number, kept without a lock, and the picture is the same whichever thread comes first.
    let pixels: Vec<AtomicU64> = std::iter::repeat_with(AtomicU64::default).take(w * h).collect();
    // (a few triangles at a time, so that a thread with the big faces does not keep the others waiting)
    let (next, share) = (AtomicUsize::new(0), (mesh.triangles.len() / (cores() * 32)).clamp(1, 1024));
    at_once(0..cores().min(mesh.triangles.len()), |_| {
        while !stop.load(Relaxed) {
            let Some(share) = mesh.triangles.chunks(share).nth(next.fetch_add(1, Relaxed)) else { break };
            for t in share {
                fill(&pixels, w, h, t.map(project), scale);
            }
        }
    });
    if stop.load(Relaxed) {
        return None;
    }
    let mut out = vec![0u8; w * h * 4];
    let band = h.div_ceil(cores()) * w;
    at_once(out.chunks_mut(band * 4).zip(pixels.chunks(band)), |(out, pixels)| {
        for (px, drawn) in out.chunks_exact_mut(4).zip(pixels) {
            px.copy_from_slice(&(drawn.load(Relaxed) as u32).to_le_bytes());
        }
    });
    Some(out)
}

fn fill(pixels: &[AtomicU64], w: usize, h: usize, [a, b, c]: Triangle, scale: f32) {
    // The pixels whose middle may be inside. Most triangles of a detailed part are smaller than a pixel and end here.
    let span = |k: usize, max: usize| {
        let (lo, hi) = (a[k].min(b[k]).min(c[k]), a[k].max(b[k]).max(c[k]));
        ((lo - 0.5).ceil().max(0.0) as usize, ((hi + 0.5).floor().max(0.0) as usize).min(max))
    };
    let ((x0, x1), (y0, y1)) = (span(0, w), span(1, h));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
    let normal = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    if normal[2] == 0.0 {
        return; // seen exactly from the side
    }
    // lit from the upper left, both sides alike: many files have faces turned inside out
    let length = normal.iter().map(|n| n * n).sum::<f32>().sqrt();
    let light = (normal[0] * -0.35 + normal[1] * -0.55 + normal[2] * 0.76) * normal[2].signum() / length;
    // (faces turned away from the light still differ from each other: an edge between two of them is seen)
    let shade = 0.25 + 0.75 * (0.5 + 0.5 * light).powi(2);
    let colour = u32::from_le_bytes([(236.0 * shade) as u8, (214.0 * shade) as u8, (196.0 * shade) as u8, 255]) as u64;
    // the depth changes by the same step from each pixel to the next
    let (dx, dy) = (-normal[0] / normal[2], -normal[1] / normal[2]);
    let (near, far) = (a[2].max(b[2]).max(c[2]), a[2].min(b[2]).min(c[2]));
    // Each side from its upper end down, whichever triangle it is read from: two neighbours then find the very same place for their
    // common side, and neither a gap nor a stray pixel is left along it.
    let sides = [(a, b), (b, c), (c, a)].map(|(p, q)| {
        let (p, q) = if (p[1], p[0]) <= (q[1], q[0]) { (p, q) } else { (q, p) };
        (p[0], p[1], q[1], (q[0] - p[0]) / (q[1] - p[1]))
    });
    for y in y0..y1 {
        let at = y as f32 + 0.5;
        // where this row enters and leaves the triangle
        let (mut from, mut to) = (f32::MAX, f32::MIN);
        for (x, top, bottom, slope) in sides {
            if top <= at && at <= bottom {
                // (no number for a side lying on the row: min and max pass over it, the other two sides give its ends)
                let x = x + (at - top) * slope;
                from = from.min(x);
                to = to.max(x);
            }
        }
        let first = (from - 0.5).ceil().max(x0 as f32) as usize;
        let last = ((to + 0.5).floor().max(0.0) as usize).min(x1);
        if first >= last {
            continue;
        }
        let row = a[2] + (at - a[1]) * dy + (0.5 - a[0]) * dx;
        for (x, px) in pixels[y * w + first..y * w + last].iter().enumerate() {
            let z = (row + (first + x) as f32 * dx).min(near).max(far);
            // (between 1 and 3: the bits of such numbers are in the same order as the numbers)
            let new = ((z / scale + 2.0).to_bits() as u64) << 32 | colour;
            if new > px.load(Relaxed) {
                px.fetch_max(new, Relaxed);
            }
        }
    }
}
