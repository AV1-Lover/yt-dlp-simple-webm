// Procedurally drawn application icon.
// This file is shared between the application (window icon) and build.rs
// (the .ico embedded into the executable), so it must stay dependency-free.

/// Renders the icon as straight (non-premultiplied) RGBA8, `size` x `size`.
pub fn render_icon(size: u32) -> Vec<u8> {
    const SS: u32 = 4; // supersampling per axis
    let mut out = vec![0u8; (size * size * 4) as usize];
    let s = size as f32;

    for py in 0..size {
        for px in 0..size {
            let (mut r, mut g, mut b, mut a) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = (px as f32 + (sx as f32 + 0.5) / SS as f32) / s;
                    let y = (py as f32 + (sy as f32 + 0.5) / SS as f32) / s;
                    if let Some((cr, cg, cb)) = sample(x, y) {
                        r += cr;
                        g += cg;
                        b += cb;
                        a += 1.0;
                    }
                }
            }
            let i = ((py * size + px) * 4) as usize;
            if a > 0.0 {
                out[i] = (r / a * 255.0).round() as u8;
                out[i + 1] = (g / a * 255.0).round() as u8;
                out[i + 2] = (b / a * 255.0).round() as u8;
                out[i + 3] = (a / (SS * SS) as f32 * 255.0).round() as u8;
            }
        }
    }
    out
}

fn sample(x: f32, y: f32) -> Option<(f32, f32, f32)> {
    if !in_round_rect(x, y, 0.06, 0.06, 0.94, 0.94, 0.22) {
        return None;
    }
    // White glyph: a down arrow dropping onto a tray.
    let shaft = (0.44..=0.56).contains(&x) && (0.20..=0.50).contains(&y);
    let head = in_triangle(x, y, (0.27, 0.47), (0.73, 0.47), (0.50, 0.71));
    let tray = in_round_rect(x, y, 0.24, 0.77, 0.76, 0.85, 0.04);
    if shaft || head || tray {
        return Some((1.0, 1.0, 1.0));
    }
    // Diagonal gradient: violet -> sky blue.
    let t = ((x + y) / 2.0).clamp(0.0, 1.0);
    let c0 = (0.42, 0.25, 0.86);
    let c1 = (0.05, 0.62, 0.86);
    Some((
        c0.0 + (c1.0 - c0.0) * t,
        c0.1 + (c1.1 - c0.1) * t,
        c0.2 + (c1.2 - c0.2) * t,
    ))
}

fn in_round_rect(x: f32, y: f32, x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> bool {
    if x < x0 || x > x1 || y < y0 || y > y1 {
        return false;
    }
    let cx = x.clamp(x0 + r, x1 - r);
    let cy = y.clamp(y0 + r, y1 - r);
    let (dx, dy) = (x - cx, y - cy);
    dx * dx + dy * dy <= r * r
}

fn in_triangle(x: f32, y: f32, a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    let cross = |p: (f32, f32), q: (f32, f32)| (q.0 - p.0) * (y - p.1) - (q.1 - p.1) * (x - p.0);
    let d1 = cross(a, b);
    let d2 = cross(b, c);
    let d3 = cross(c, a);
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}
