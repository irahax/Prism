//! The "looks": everything behind the controls is painted here with Cairo.

use crate::engine::BANDS;
use gtk::{cairo, gdk_pixbuf::Pixbuf, prelude::*};
use std::f64::consts::{PI, TAU};

pub const STYLES: [&str; 5] = ["کاور", "صفحه‌ی گرامافون", "افق", "حلقه‌ی صدا", "آینه"];

pub struct Scene {
    pub cover: Option<Pixbuf>,
    pub color: (f64, f64, f64),
    pub levels: [f64; BANDS],
    pub angle: f64,
    pub phase: f64,
    pub style: usize,
}

impl Default for Scene {
    fn default() -> Self {
        Self { cover: None, color: (0.55, 0.45, 0.85), levels: [0.0; BANDS], angle: 0.0, phase: 0.0, style: 0 }
    }
}

/// A lively accent colour taken from the artwork.
pub fn accent(p: &Pixbuf) -> (f64, f64, f64) {
    let fallback = (0.55, 0.45, 0.85);
    let Some(small) = p.scale_simple(24, 24, gtk::gdk_pixbuf::InterpType::Bilinear) else { return fallback };
    let n = small.n_channels() as usize;
    let stride = small.rowstride() as usize;
    let bytes = small.read_pixel_bytes();
    let (mut sum, mut weight) = ([0.0; 3], 0.0);
    for y in 0..24 {
        for x in 0..24 {
            let i = y * stride + x * n;
            let c = [bytes[i], bytes[i + 1], bytes[i + 2]].map(|v| f64::from(v) / 255.0);
            let max = c[0].max(c[1]).max(c[2]);
            let min = c[0].min(c[1]).min(c[2]);
            let w = (max - min).powi(2) * max + 0.002;
            for k in 0..3 {
                sum[k] += c[k] * w;
            }
            weight += w;
        }
    }
    let c = sum.map(|v| v / weight);
    // Lift dark colours so they stay visible on the dark background.
    let max = c[0].max(c[1]).max(c[2]).max(0.01);
    let k = (0.85 / max).max(1.0);
    let c = c.map(|v| (v * k).min(1.0));
    (c[0], c[1], c[2])
}

fn rounded(cr: &cairo::Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -PI / 2.0, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, PI / 2.0);
    cr.arc(x + r, y + h - r, r, PI / 2.0, PI);
    cr.arc(x + r, y + r, r, PI, PI * 1.5);
    cr.close_path();
}

/// Fills the current path with the artwork (or a placeholder), centre-cropped.
fn fill_art(cr: &cairo::Context, s: &Scene, x: f64, y: f64, size: f64) {
    let _ = cr.save();
    cr.clip();
    match &s.cover {
        Some(p) => {
            let side = f64::from(p.width().min(p.height()));
            let k = size / side;
            cr.translate(x, y);
            cr.scale(k, k);
            cr.set_source_pixbuf(p, -(f64::from(p.width()) - side) / 2.0, -(f64::from(p.height()) - side) / 2.0);
            let _ = cr.paint();
        }
        None => {
            let (r, g, b) = s.color;
            let grad = cairo::LinearGradient::new(x, y, x + size, y + size);
            grad.add_color_stop_rgb(0.0, r, g, b);
            grad.add_color_stop_rgb(1.0, r * 0.3, g * 0.3, b * 0.3);
            let _ = cr.set_source(&grad);
            let _ = cr.paint();
        }
    }
    let _ = cr.restore();
}

pub fn draw(cr: &cairo::Context, w: f64, h: f64, s: &Scene) {
    let (r, g, b) = s.color;
    let bg = cairo::LinearGradient::new(0.0, 0.0, w * 0.4, h);
    bg.add_color_stop_rgb(0.0, 0.05 + r * 0.22, 0.05 + g * 0.22, 0.07 + b * 0.22);
    bg.add_color_stop_rgb(1.0, 0.045, 0.045, 0.06);
    let _ = cr.set_source(&bg);
    let _ = cr.paint();
}

/// The artwork area (left pane).
pub fn draw_art(cr: &cairo::Context, w: f64, h: f64, s: &Scene) {
    let (r, g, b) = s.color;
    let (cx, cy) = (w / 2.0, h / 2.0);
    let size = (w.min(h) * 0.74).max(40.0);
    let bass = s.levels[..8].iter().sum::<f64>() / 8.0;
    match s.style {
        // Spinning record
        1 => {
            let rad = size * 0.56;
            cr.arc(cx, cy, rad, 0.0, TAU);
            cr.set_source_rgb(0.03, 0.03, 0.035);
            let _ = cr.fill();
            cr.set_line_width(1.0);
            for i in 0..14 {
                cr.arc(cx, cy, rad * (0.52 + 0.033 * f64::from(i)), 0.0, TAU);
                cr.set_source_rgba(1.0, 1.0, 1.0, 0.06);
                let _ = cr.stroke();
            }
            let label = rad * 0.48;
            let _ = cr.save();
            cr.translate(cx, cy);
            cr.rotate(s.angle);
            cr.arc(0.0, 0.0, label, 0.0, TAU);
            fill_art(cr, s, -label, -label, label * 2.0);
            let _ = cr.restore();
            cr.arc(cx, cy, rad * 0.035, 0.0, TAU);
            cr.set_source_rgb(0.8, 0.8, 0.82);
            let _ = cr.fill();
        }
        // Sun over a wavy sea
        2 => {
            let horizon = h * 0.55;
            let rad = w.min(h) * 0.23 * (1.0 + bass * 0.04);
            let _ = cr.save();
            cr.rectangle(0.0, 0.0, w, horizon);
            cr.clip();
            let sun = horizon - rad * 0.72;
            cr.arc(cx, sun, rad, 0.0, TAU);
            fill_art(cr, s, cx - rad, sun - rad, rad * 2.0);
            let _ = cr.restore();
            cr.set_line_width(1.2);
            for row in 0..16 {
                let depth = f64::from(row) / 16.0;
                let y = horizon + (h - horizon) * depth * depth + 2.0;
                cr.set_source_rgba(0.6 + r * 0.4, 0.6 + g * 0.4, 0.6 + b * 0.4, 0.15 + depth * 0.45);
                let steps = 96;
                for i in 0..=steps {
                    let t = f64::from(i) / f64::from(steps);
                    let level = s.levels[(i as usize * 2 + row as usize * 3) % (BANDS - 8)];
                    let swell = (t * 17.0 + s.phase + depth * 9.0).sin() * 2.0 + (t * 41.0 - s.phase * 1.7 + f64::from(row)).sin();
                    let centre = (-((t - 0.5) * 2.6).powi(2)).exp();
                    let py = y + (swell * 2.0 - level * 46.0 * centre) * depth;
                    if i == 0 {
                        cr.move_to(t * w, py);
                    } else {
                        cr.line_to(t * w, py);
                    }
                }
                let _ = cr.stroke();
            }
        }
        // Radial spectrum
        3 => {
            let rad = w.min(h) * 0.26;
            let ring = rad + 10.0;
            cr.set_line_cap(cairo::LineCap::Round);
            cr.set_line_width((TAU * ring / (BANDS as f64 * 2.0) * 0.55).max(2.0));
            for i in 0..BANDS * 2 {
                let level = s.levels[if i < BANDS { i } else { BANDS * 2 - 1 - i }];
                let a = -PI / 2.0 + (i as f64 + 0.5) / (BANDS as f64 * 2.0) * TAU;
                let len = 3.0 + level * w.min(h) * 0.19;
                cr.move_to(cx + a.cos() * ring, cy + a.sin() * ring);
                cr.line_to(cx + a.cos() * (ring + len), cy + a.sin() * (ring + len));
                cr.set_source_rgba(r, g, b, 0.45 + level * 0.55);
                let _ = cr.stroke();
            }
            cr.arc(cx, cy, rad * (1.0 + bass * 0.05), 0.0, TAU);
            fill_art(cr, s, cx - rad * 1.06, cy - rad * 1.06, rad * 2.12);
        }
        // Cover with mirrored bars
        4 => {
            let side = size * 0.68;
            let base = cy + side * 0.32;
            rounded(cr, cx - side / 2.0, base - side - 8.0, side, side, 18.0);
            fill_art(cr, s, cx - side / 2.0, base - side - 8.0, side);
            let step = w * 0.9 / BANDS as f64;
            for (i, level) in s.levels.iter().enumerate() {
                let x = w * 0.05 + i as f64 * step;
                let len = 3.0 + level * (h - base) * 0.8;
                cr.set_source_rgba(r, g, b, 0.9);
                rounded(cr, x, base + 4.0, step * 0.6, len, step * 0.25);
                let _ = cr.fill();
                cr.set_source_rgba(r, g, b, 0.2);
                rounded(cr, x, base - len * 0.5, step * 0.6, len * 0.5, step * 0.25);
                let _ = cr.fill();
            }
        }
        // Big cover
        _ => {
            let side = size * (1.0 + bass * 0.012);
            let (x, y) = (cx - side / 2.0, cy - side / 2.0);
            for i in (1..=6).rev() {
                let grow = f64::from(i) * 5.0;
                rounded(cr, x - grow, y - grow + 8.0, side + grow * 2.0, side + grow * 2.0, 24.0 + grow);
                cr.set_source_rgba(0.0, 0.0, 0.0, 0.05);
                let _ = cr.fill();
            }
            rounded(cr, x, y, side, side, 24.0);
            fill_art(cr, s, x, y, side);
        }
    }
}

pub fn load_cover(data: &[u8]) -> Option<Pixbuf> {
    let texture_loader = gtk::gdk_pixbuf::PixbufLoader::new();
    // Downscale huge artwork while decoding to keep memory low.
    texture_loader.connect_size_prepared(|l, w, h| {
        let k = 800.0 / f64::from(w.max(h));
        if k < 1.0 {
            l.set_size((f64::from(w) * k) as i32, (f64::from(h) * k) as i32);
        }
    });
    texture_loader.write(data).ok()?;
    texture_loader.close().ok()?;
    texture_loader.pixbuf()
}
