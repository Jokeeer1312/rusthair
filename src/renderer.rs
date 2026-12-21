use crate::config::{Color, Config, CrosshairStyle};

/// Renderiza la mirilla en un buffer BGRA premultiplicado (32-bit, top-down).
/// Devuelve `(width, height, pixels)`.
pub fn render_crosshair(cfg: &Config) -> (i32, i32, Vec<u32>) {
    let dim = cfg.canvas_size();
    let w = dim as usize;
    let h = dim as usize;

    // Mascara de dibujo principal: 0 = vacio, 1 = color de la mirilla
    let mut fg = vec![false; w * h];
    let cx = dim / 2;
    let cy = dim / 2;

    let mut use_orthogonal_outline = false;
    let mut effective_outline_thickness = cfg.outline_thickness.max(1);

    match cfg.style {
        CrosshairStyle::Cross => {
            draw_cross(&mut fg, dim, cx, cy, cfg.gap, cfg.size, cfg.thickness, true);
        }
        CrosshairStyle::Dot => {
            draw_dot(&mut fg, dim, cx, cy, cfg.dot_radius);
        }
        CrosshairStyle::CrossDot => {
            draw_cross(&mut fg, dim, cx, cy, cfg.gap, cfg.size, cfg.thickness, true);
            draw_dot(&mut fg, dim, cx, cy, cfg.dot_radius);
        }
        CrosshairStyle::Circle => {
            let radius = (cfg.size + cfg.gap / 2).max(4);
            draw_circle(&mut fg, dim, cx, cy, radius, cfg.thickness);
        }
        CrosshairStyle::CircleDot => {
            let radius = (cfg.size + cfg.gap / 2).max(4);
            draw_circle(&mut fg, dim, cx, cy, radius, cfg.thickness);
            draw_dot(&mut fg, dim, cx, cy, cfg.dot_radius);
        }
        CrosshairStyle::TShape => {
            draw_cross(&mut fg, dim, cx, cy, cfg.gap, cfg.size, cfg.thickness, false);
        }
        CrosshairStyle::XCross => {
            draw_x(&mut fg, dim, cx, cy, cfg.gap, cfg.size, cfg.thickness);
        }
        CrosshairStyle::CompactCross => {
            let (arm_len, arm_thick, inner, ot) = compact_cross_metrics(cfg.size);
            draw_compact_cross(&mut fg, dim, cx, cy, inner, arm_len, arm_thick);
            use_orthogonal_outline = true;
            effective_outline_thickness = ot;
        }
    }

    // Construimos el buffer final en BGRA premultiplicado
    let mut pixels = vec![0u32; w * h];
    let fg_px = pack_premultiplied(cfg.color, cfg.opacity);
    let outline_alpha = ((cfg.opacity as u32 * 245) / 255) as u8;
    let outline_px = pack_premultiplied(Color::rgb(0, 0, 0), outline_alpha);
    let ot = effective_outline_thickness;

    for y in 0..dim {
        for x in 0..dim {
            let idx = (y as usize) * w + (x as usize);
            if fg[idx] {
                pixels[idx] = fg_px;
            } else if cfg.outline {
                let is_edge = if use_orthogonal_outline {
                    has_orthogonal_neighbor(&fg, dim, x, y, ot)
                } else {
                    has_neighbor(&fg, dim, x, y, ot)
                };
                if is_edge {
                    pixels[idx] = outline_px;
                }
            }
        }
    }

    (dim, dim, pixels)
}

#[inline]
fn pack_premultiplied(c: Color, alpha: u8) -> u32 {
    let a = alpha as u32;
    let r = (c.r as u32 * a + 127) / 255;
    let g = (c.g as u32 * a + 127) / 255;
    let b = (c.b as u32 * a + 127) / 255;
    (a << 24) | (r << 16) | (g << 8) | b
}

#[inline]
fn set_px(mask: &mut [bool], dim: i32, x: i32, y: i32) {
    if x >= 0 && y >= 0 && x < dim && y < dim {
        mask[(y * dim + x) as usize] = true;
    }
}

fn fill_rect(mask: &mut [bool], dim: i32, x0: i32, y0: i32, x1: i32, y1: i32) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            set_px(mask, dim, x, y);
        }
    }
}

fn draw_cross(
    mask: &mut [bool],
    dim: i32,
    cx: i32,
    cy: i32,
    gap: i32,
    size: i32,
    thickness: i32,
    include_top: bool,
) {
    let half_lo = (thickness - 1) / 2;
    let half_hi = thickness / 2;
    let inner = gap;
    let outer = gap + size - 1;

    // Izquierda
    fill_rect(mask, dim, cx - outer, cy - half_lo, cx - inner, cy + half_hi);
    // Derecha
    fill_rect(mask, dim, cx + inner, cy - half_lo, cx + outer, cy + half_hi);
    // Abajo
    fill_rect(mask, dim, cx - half_lo, cy + inner, cx + half_hi, cy + outer);
    // Arriba (opcional para forma T)
    if include_top {
        fill_rect(mask, dim, cx - half_lo, cy - outer, cx + half_hi, cy - inner);
    }
}

fn draw_dot(mask: &mut [bool], dim: i32, cx: i32, cy: i32, radius: i32) {
    let r = radius.max(1);
    let r2 = r * r;
    for dy in -r..=r {
        for dx in -r..=r {
            if dx * dx + dy * dy <= r2 {
                set_px(mask, dim, cx + dx, cy + dy);
            }
        }
    }
}

fn draw_circle(mask: &mut [bool], dim: i32, cx: i32, cy: i32, radius: i32, thickness: i32) {
    let half = (thickness as f32) * 0.5;
    let r_in = (radius as f32 - half).max(0.0);
    let r_out = radius as f32 + half;
    let r_in2 = r_in * r_in;
    let r_out2 = r_out * r_out;
    let bound = r_out.ceil() as i32;

    for dy in -bound..=bound {
        for dx in -bound..=bound {
            let d2 = (dx * dx + dy * dy) as f32;
            if d2 >= r_in2 && d2 <= r_out2 {
                set_px(mask, dim, cx + dx, cy + dy);
            }
        }
    }
}

fn draw_x(mask: &mut [bool], dim: i32, cx: i32, cy: i32, gap: i32, size: i32, thickness: i32) {
    let half = ((thickness - 1) / 2).max(0);
    let start = gap;
    let end = gap + size - 1;
    let dirs = [(1, 1), (-1, 1), (1, -1), (-1, -1)];

    for (sx, sy) in dirs {
        for step in start..=end {
            let bx = cx + sx * step;
            let by = cy + sy * step;
            fill_rect(mask, dim, bx - half, by - half, bx + half, by + half);
        }
    }
}

/// Calcula proporciones simetricas para la cruz compacta (estilo pixel con contorno recortado).
/// Devuelve `(arm_len, arm_thick, inner_offset, outline_thickness)`.
fn compact_cross_metrics(size: i32) -> (i32, i32, i32, i32) {
    let s = size.clamp(2, 60);
    // Grosor siempre impar para que quede perfectamente centrado en (cx, cy)
    let mut arm_thick = ((s as f32) * 0.45).round() as i32;
    if arm_thick < 1 {
        arm_thick = 1;
    }
    if arm_thick % 2 == 0 {
        arm_thick += 1;
    }
    let ot = ((s as f32) / 10.0).round() as i32;
    let ot = ot.clamp(1, 3);
    let half_gap = (arm_thick / 2).max(1);
    let inner = half_gap + ot + 1;
    (s, arm_thick, inner, ot)
}

fn draw_compact_cross(
    mask: &mut [bool],
    dim: i32,
    cx: i32,
    cy: i32,
    inner: i32,
    arm_len: i32,
    arm_thick: i32,
) {
    let half = arm_thick / 2;
    let outer = inner + arm_len - 1;

    // Izquierda
    fill_rect(mask, dim, cx - outer, cy - half, cx - inner, cy + half);
    // Derecha
    fill_rect(mask, dim, cx + inner, cy - half, cx + outer, cy + half);
    // Arriba
    fill_rect(mask, dim, cx - half, cy - outer, cx + half, cy - inner);
    // Abajo
    fill_rect(mask, dim, cx - half, cy + inner, cx + half, cy + outer);
}

fn has_orthogonal_neighbor(mask: &[bool], dim: i32, x: i32, y: i32, radius: i32) -> bool {
    for d in 1..=radius {
        let coords = [(x - d, y), (x + d, y), (x, y - d), (x, y + d)];
        for (nx, ny) in coords {
            if nx >= 0 && ny >= 0 && nx < dim && ny < dim && mask[(ny * dim + nx) as usize] {
                return true;
            }
        }
    }
    false
}

fn has_neighbor(mask: &[bool], dim: i32, x: i32, y: i32, radius: i32) -> bool {
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            if dx == 0 && dy == 0 {
                continue;
            }
            let nx = x + dx;
            let ny = y + dy;
            if nx >= 0 && ny >= 0 && nx < dim && ny < dim && mask[(ny * dim + nx) as usize] {
                return true;
            }
        }
    }
    false
}
