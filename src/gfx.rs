//! Dessin « jouet » : formes arrondies, ombres, voitures, passagers, icônes, texte.
//!
//! Tout est dessiné dans un repère virtuel portrait de `V_W × V_H` unités (voir `main.rs`).

use macroquad::prelude::*;

pub const V_W: f32 = 720.0;
pub const V_H: f32 = 1280.0;

// ---------------------------------------------------------------------------------------------------
// Couleurs
// ---------------------------------------------------------------------------------------------------

pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

/// Palette des couleurs de jeu (voitures et passagers).
pub const PALETTE: [Color; 8] = [
    rgb(234, 67, 58),   // rouge
    rgb(52, 120, 232),  // bleu
    rgb(247, 197, 40),  // jaune
    rgb(52, 186, 90),   // vert
    rgb(156, 86, 214),  // violet
    rgb(246, 136, 36),  // orange
    rgb(40, 200, 214),  // cyan
    rgb(242, 104, 178), // rose
];

pub fn palette(c: u8) -> Color {
    PALETTE[c as usize % PALETTE.len()]
}

/// Assombrit (`f < 1`) ou éclaircit vers le blanc (`f > 1`).
pub fn shade(c: Color, f: f32) -> Color {
    if f <= 1.0 {
        Color::new(c.r * f, c.g * f, c.b * f, c.a)
    } else {
        let t = (f - 1.0).min(1.0);
        Color::new(c.r + (1.0 - c.r) * t, c.g + (1.0 - c.g) * t, c.b + (1.0 - c.b) * t, c.a)
    }
}

pub fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}

pub const INK: Color = rgb(38, 42, 64);
pub const GLASS: Color = rgb(44, 58, 92);
pub const ASPHALT: Color = rgb(84, 92, 114);
pub const ASPHALT_DARK: Color = rgb(66, 72, 92);
pub const GRASS: Color = rgb(128, 196, 104);
pub const GRASS_DARK: Color = rgb(104, 172, 86);
pub const PLAZA: Color = rgb(244, 230, 200);
pub const PLAZA_DARK: Color = rgb(228, 210, 172);

// ---------------------------------------------------------------------------------------------------
// Transformations et formes
// ---------------------------------------------------------------------------------------------------

/// Repère local : origine, rotation (radians, sens horaire à l'écran) et échelle.
#[derive(Clone, Copy, Debug)]
pub struct Xf {
    pub o: Vec2,
    pub rot: f32,
    pub s: f32,
}

impl Xf {
    pub fn new(o: Vec2, rot: f32, s: f32) -> Xf {
        Xf { o, rot, s }
    }

    #[inline]
    pub fn p(&self, x: f32, y: f32) -> Vec2 {
        let (sn, cs) = self.rot.sin_cos();
        let (x, y) = (x * self.s, y * self.s);
        vec2(self.o.x + x * cs - y * sn, self.o.y + x * sn + y * cs)
    }

    pub fn shifted(&self, d: Vec2) -> Xf {
        Xf { o: self.o + d, ..*self }
    }
}

/// Remplit un polygone convexe (éventail de triangles).
pub fn fill_convex(pts: &[Vec2], color: Color) {
    if pts.len() < 3 {
        return;
    }
    for i in 1..pts.len() - 1 {
        draw_triangle(pts[0], pts[i], pts[i + 1], color);
    }
}

fn rrect_local(cx: f32, cy: f32, w: f32, h: f32, r: f32, out: &mut Vec<(f32, f32)>) {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    let seg = if r < 6.0 { 3 } else if r < 16.0 { 5 } else { 7 };
    let corners = [
        (cx + w * 0.5 - r, cy - h * 0.5 + r, -std::f32::consts::FRAC_PI_2),
        (cx + w * 0.5 - r, cy + h * 0.5 - r, 0.0),
        (cx - w * 0.5 + r, cy + h * 0.5 - r, std::f32::consts::FRAC_PI_2),
        (cx - w * 0.5 + r, cy - h * 0.5 + r, std::f32::consts::PI),
    ];
    for (ccx, ccy, a0) in corners {
        for k in 0..=seg {
            let a = a0 + std::f32::consts::FRAC_PI_2 * k as f32 / seg as f32;
            out.push((ccx + r * a.cos(), ccy + r * a.sin()));
        }
    }
}

/// Rectangle arrondi dans un repère local.
pub fn rrect_xf(xf: &Xf, cx: f32, cy: f32, w: f32, h: f32, r: f32, color: Color) {
    let mut loc = Vec::with_capacity(32);
    rrect_local(cx, cy, w, h, r, &mut loc);
    let pts: Vec<Vec2> = loc.iter().map(|&(x, y)| xf.p(x, y)).collect();
    fill_convex(&pts, color);
}

/// Rectangle arrondi aligné sur les axes (coin haut-gauche `x, y`).
pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    if r < 0.5 {
        draw_rectangle(x, y, w, h, color);
        return;
    }
    if color.a >= 0.999 {
        draw_rectangle(x + r, y, w - 2.0 * r, h, color);
        draw_rectangle(x, y + r, r, h - 2.0 * r, color);
        draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, color);
        for (cx, cy) in [(x + r, y + r), (x + w - r, y + r), (x + r, y + h - r), (x + w - r, y + h - r)] {
            draw_circle(cx, cy, r, color);
        }
    } else {
        // Transparence : un seul polygone, sinon les recouvrements se voient.
        rrect_xf(&Xf::new(vec2(0.0, 0.0), 0.0, 1.0), x + w * 0.5, y + h * 0.5, w, h, r, color);
    }
}

/// Contour d'un rectangle arrondi, en tirets.
pub fn dashed_rrect(x: f32, y: f32, w: f32, h: f32, r: f32, thick: f32, dash: f32, color: Color) {
    let mut loc = Vec::with_capacity(32);
    rrect_local(x + w * 0.5, y + h * 0.5, w, h, r, &mut loc);
    loc.push(loc[0]);
    let mut acc = 0.0;
    let mut on = true;
    for i in 0..loc.len() - 1 {
        let a = vec2(loc[i].0, loc[i].1);
        let b = vec2(loc[i + 1].0, loc[i + 1].1);
        let len = a.distance(b);
        let mut t = 0.0;
        while t < len {
            let step = (dash - acc).min(len - t);
            if on {
                let p0 = a + (b - a) * (t / len);
                let p1 = a + (b - a) * ((t + step) / len);
                draw_line(p0.x, p0.y, p1.x, p1.y, thick, color);
            }
            acc += step;
            t += step;
            if acc >= dash - 1e-3 {
                acc = 0.0;
                on = !on;
            }
        }
    }
}

pub fn circle_xf(xf: &Xf, x: f32, y: f32, r: f32, color: Color) {
    let c = xf.p(x, y);
    draw_circle(c.x, c.y, r * xf.s, color);
}

pub fn tri_xf(xf: &Xf, a: (f32, f32), b: (f32, f32), c: (f32, f32), color: Color) {
    draw_triangle(xf.p(a.0, a.1), xf.p(b.0, b.1), xf.p(c.0, c.1), color);
}

/// Ombre portée douce sous une forme (deux couches).
pub fn soft_shadow_rrect(xf: &Xf, w: f32, h: f32, r: f32, a: f32) {
    let s1 = xf.shifted(vec2(3.0, 6.0) * xf.s.max(0.5));
    rrect_xf(&s1, 0.0, 0.0, w + 4.0, h + 4.0, r + 2.0, Color::new(0.0, 0.0, 0.1, 0.12 * a));
    rrect_xf(&s1, 0.0, 0.0, w, h, r, Color::new(0.0, 0.0, 0.1, 0.18 * a));
}

// ---------------------------------------------------------------------------------------------------
// Véhicules
// ---------------------------------------------------------------------------------------------------

/// Flèche blanche pointant vers le haut, centrée sur `(0, cy)` en local.
pub fn arrow_xf(xf: &Xf, cy: f32, size: f32, color: Color) {
    let hw = size * 0.5;
    let head = size * 0.48;
    let stem_w = size * 0.2;
    let stem_h = size * 0.42;
    let top = cy - (head + stem_h) * 0.5;
    let shadow = xf.shifted(vec2(1.5, 2.0) * xf.s);
    for (x, col) in [(&shadow, Color::new(0.0, 0.0, 0.0, 0.25 * color.a)), (xf, color)] {
        tri_xf(x, (0.0, top), (hw, top + head), (-hw, top + head), col);
        rrect_xf(x, 0.0, top + head + stem_h * 0.5 - 1.0, stem_w, stem_h + 2.0, stem_w * 0.3, col);
    }
}

/// Dessine un véhicule pointant vers le haut dans `xf`, de longueur `len` et largeur `wid` (unités
/// locales). `cells` = 1 voiture, 2 camionnette, 3 bus.
pub fn draw_vehicle(xf: &Xf, cells: i32, len: f32, wid: f32, color: Color, arrow: Option<Color>, a: f32) {
    let r = wid * 0.34;
    soft_shadow_rrect(xf, wid, len, r, a);
    // Roues
    let wheel = Color::new(0.13, 0.14, 0.18, a);
    let wl = (len * if cells == 1 { 0.2 } else { 0.11 }).min(16.0);
    let wy = [len * 0.5 - len * if cells == 1 { 0.24 } else { 0.13 }, -(len * 0.5 - len * if cells == 1 { 0.26 } else { 0.14 })];
    for &y in &wy {
        for sx in [-1.0f32, 1.0] {
            rrect_xf(xf, sx * (wid * 0.5 - 1.5), y, 7.0, wl, 2.5, wheel);
        }
    }
    if cells == 3 {
        for sx in [-1.0f32, 1.0] {
            rrect_xf(xf, sx * (wid * 0.5 - 1.5), len * 0.5 - len * 0.32, 7.0, wl, 2.5, wheel);
        }
    }
    let body = alpha(color, a);
    rrect_xf(xf, 0.0, 0.0, wid, len, r, alpha(shade(color, 0.62), a));
    rrect_xf(xf, 0.0, -1.0, wid - 5.0, len - 6.0, r * 0.85, body);
    // Lumière sur le flanc gauche
    rrect_xf(xf, -wid * 0.28, -len * 0.04, wid * 0.12, len * 0.62, wid * 0.06, Color::new(1.0, 1.0, 1.0, 0.28 * a));
    let glass = alpha(GLASS, a);
    let shine = Color::new(1.0, 1.0, 1.0, 0.35 * a);
    match cells {
        1 => {
            // Pare-brise, toit, lunette arrière
            let ws_y = -len * 0.5 + len * 0.3;
            rrect_xf(xf, 0.0, ws_y, wid * 0.74, len * 0.16, 4.0, glass);
            rrect_xf(xf, -wid * 0.18, ws_y - len * 0.025, wid * 0.2, len * 0.04, 2.0, shine);
            rrect_xf(xf, 0.0, len * 0.5 - len * 0.2, wid * 0.66, len * 0.11, 4.0, glass);
            rrect_xf(xf, 0.0, len * 0.07, wid * 0.7, len * 0.3, 6.0, alpha(shade(color, 1.18), a));
        }
        2 => {
            let ws_y = -len * 0.5 + len * 0.17;
            rrect_xf(xf, 0.0, ws_y, wid * 0.76, len * 0.09, 4.0, glass);
            rrect_xf(xf, -wid * 0.18, ws_y - len * 0.015, wid * 0.22, len * 0.025, 2.0, shine);
            rrect_xf(xf, 0.0, len * 0.12, wid * 0.74, len * 0.58, 7.0, alpha(shade(color, 1.16), a));
            rrect_xf(xf, 0.0, len * 0.5 - len * 0.06, wid * 0.6, len * 0.035, 2.0, alpha(shade(color, 0.7), a));
        }
        _ => {
            let ws_y = -len * 0.5 + len * 0.1;
            rrect_xf(xf, 0.0, ws_y, wid * 0.78, len * 0.06, 4.0, glass);
            rrect_xf(xf, -wid * 0.18, ws_y - len * 0.01, wid * 0.22, len * 0.018, 2.0, shine);
            rrect_xf(xf, 0.0, len * 0.08, wid * 0.62, len * 0.7, 6.0, alpha(shade(color, 1.16), a));
            // Rangée de fenêtres latérales
            let n = 5;
            for i in 0..n {
                let y = -len * 0.5 + len * 0.22 + i as f32 * len * 0.135;
                for sx in [-1.0f32, 1.0] {
                    rrect_xf(xf, sx * wid * 0.36, y, wid * 0.1, len * 0.09, 2.0, glass);
                }
            }
        }
    }
    if let Some(ac) = arrow {
        let size = (wid * 0.62).min(len * 0.6);
        let cy = if cells == 1 { len * 0.07 } else { 0.0 };
        arrow_xf(xf, cy, size, alpha(ac, a));
    }
}

// ---------------------------------------------------------------------------------------------------
// Passagers
// ---------------------------------------------------------------------------------------------------

pub fn draw_person(p: Vec2, color: Color, s: f32) {
    draw_circle(p.x + 1.5 * s, p.y + 3.0 * s, 8.5 * s, Color::new(0.0, 0.0, 0.1, 0.2));
    draw_circle(p.x, p.y, 8.8 * s, shade(color, 0.66));
    draw_circle(p.x, p.y - 0.6 * s, 7.4 * s, color);
    draw_circle(p.x - 2.4 * s, p.y - 3.4 * s, 2.6 * s, Color::new(1.0, 1.0, 1.0, 0.5));
}

// ---------------------------------------------------------------------------------------------------
// Texte
// ---------------------------------------------------------------------------------------------------

pub struct Fonts {
    pub main: Font,
}

/// Mesure d'un texte à une taille « monde » donnée.
pub fn text_size(font: &Font, text: &str, size: f32) -> Vec2 {
    let (fs, sc, _) = camera_font_scale(size);
    let d = measure_text(text, Some(font), fs, sc);
    vec2(d.width, d.height)
}

/// Texte centré sur `(x, y)`.
pub fn text_c(font: &Font, text: &str, x: f32, y: f32, size: f32, color: Color) {
    let (fs, sc, asp) = camera_font_scale(size);
    let d = measure_text(text, Some(font), fs, sc);
    draw_text_ex(
        text,
        x - d.width * 0.5,
        y + size * 0.36,
        TextParams { font: Some(font), font_size: fs, font_scale: sc, font_scale_aspect: asp, rotation: 0.0, color },
    );
}

/// Texte centré avec contour et ombre (titres, chiffres).
pub fn text_c_outline(font: &Font, text: &str, x: f32, y: f32, size: f32, color: Color, outline: Color) {
    // Contour un peu plus épais sur les grands titres : à 0,07, l'ouverture du « c » de « Bouchon ! »
    // restait une petite île de fond dans le contour.
    let o = (size * if size >= 80.0 { 0.085 } else { 0.07 }).max(1.5);
    text_c(font, text, x + o * 0.4, y + o * 1.6, size, Color::new(0.0, 0.0, 0.1, 0.25 * color.a));
    // Contour : copies décalées sur deux anneaux (16 directions au rayon `o`, 8 à mi-rayon), pour
    // boucher aussi les creux étroits des lettres (l'ouverture du « c » des grands titres).
    for i in 0..16 {
        let a = i as f32 * std::f32::consts::TAU / 16.0;
        text_c(font, text, x + a.cos() * o, y + a.sin() * o, size, outline);
    }
    for i in 0..8 {
        let a = (i as f32 + 0.5) * std::f32::consts::TAU / 8.0;
        text_c(font, text, x + a.cos() * o * 0.5, y + a.sin() * o * 0.5, size, outline);
    }
    text_c(font, text, x, y, size, color);
}

// ---------------------------------------------------------------------------------------------------
// Icônes (dessinées dans un carré de côté `s` centré sur `c`)
// ---------------------------------------------------------------------------------------------------

pub fn icon_home(c: Vec2, s: f32, col: Color) {
    let h = s * 0.5;
    draw_triangle(vec2(c.x, c.y - h * 0.9), vec2(c.x + h * 0.95, c.y - h * 0.05), vec2(c.x - h * 0.95, c.y - h * 0.05), col);
    rrect(c.x - h * 0.65, c.y - h * 0.15, h * 1.3, h * 0.95, 3.0, col);
}

pub fn icon_restart(c: Vec2, s: f32, col: Color, th: f32) {
    let r = s * 0.34;
    let n = 18;
    let a0 = -0.6f32;
    let a1 = a0 + 5.0;
    for i in 0..n {
        let t0 = a0 + (a1 - a0) * i as f32 / n as f32;
        let t1 = a0 + (a1 - a0) * (i + 1) as f32 / n as f32;
        draw_line(c.x + r * t0.cos(), c.y + r * t0.sin(), c.x + r * t1.cos(), c.y + r * t1.sin(), th, col);
    }
    let tip = vec2(c.x + r * a0.cos(), c.y + r * a0.sin());
    let tang = vec2(-a0.sin(), a0.cos()) * -1.0;
    let nrm = vec2(a0.cos(), a0.sin());
    draw_triangle(tip + tang * s * 0.2, tip + nrm * s * 0.17 - tang * s * 0.05, tip - nrm * s * 0.17 - tang * s * 0.05, col);
}

pub fn icon_undo(c: Vec2, s: f32, col: Color, th: f32) {
    let r = s * 0.28;
    let center = vec2(c.x + s * 0.05, c.y + s * 0.05);
    let n = 14;
    for i in 0..n {
        let t0 = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / n as f32;
        let t1 = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * (i + 1) as f32 / n as f32;
        draw_line(center.x + r * t0.cos(), center.y + r * t0.sin(), center.x + r * t1.cos(), center.y + r * t1.sin(), th, col);
    }
    let top = vec2(center.x, center.y - r);
    draw_line(top.x, top.y, center.x - s * 0.18, top.y, th, col);
    let tip = vec2(center.x - s * 0.36, top.y);
    draw_triangle(tip, tip + vec2(s * 0.2, -s * 0.15), tip + vec2(s * 0.2, s * 0.15), col);
    let bot = vec2(center.x, center.y + r);
    draw_line(bot.x, bot.y, center.x - s * 0.22, bot.y, th, col);
}

pub fn icon_lock(c: Vec2, s: f32, col: Color, th: f32) {
    let w = s * 0.56;
    rrect(c.x - w * 0.5, c.y - s * 0.05, w, s * 0.44, s * 0.08, col);
    let r = s * 0.17;
    let cy = c.y - s * 0.05;
    let n = 10;
    for i in 0..n {
        let t0 = std::f32::consts::PI + std::f32::consts::PI * i as f32 / n as f32;
        let t1 = std::f32::consts::PI + std::f32::consts::PI * (i + 1) as f32 / n as f32;
        draw_line(c.x + r * t0.cos(), cy - s * 0.04 + r * t0.sin(), c.x + r * t1.cos(), cy - s * 0.04 + r * t1.sin(), th, col);
    }
    draw_line(c.x - r, cy - s * 0.04, c.x - r, cy + 1.0, th, col);
    draw_line(c.x + r, cy - s * 0.04, c.x + r, cy + 1.0, th, col);
}

pub fn icon_magnet(c: Vec2, s: f32, col: Color, tip: Color) {
    let th = s * 0.2;
    let r = s * 0.26;
    let cy = c.y - s * 0.02;
    let n = 12;
    for i in 0..n {
        let t0 = std::f32::consts::PI * i as f32 / n as f32;
        let t1 = std::f32::consts::PI * (i + 1) as f32 / n as f32;
        draw_line(c.x + r * t0.cos(), cy + r * t0.sin(), c.x + r * t1.cos(), cy + r * t1.sin(), th, col);
    }
    for sx in [-1.0f32, 1.0] {
        let x = c.x + sx * r;
        draw_line(x, cy, x, cy - s * 0.22, th, col);
        draw_rectangle(x - th * 0.5, cy - s * 0.36, th, s * 0.12, tip);
    }
}

pub fn icon_plus(c: Vec2, s: f32, col: Color, th: f32) {
    draw_line(c.x - s * 0.3, c.y, c.x + s * 0.3, c.y, th, col);
    draw_line(c.x, c.y - s * 0.3, c.x, c.y + s * 0.3, th, col);
}

pub fn icon_sound(c: Vec2, s: f32, col: Color, on: bool) {
    rrect(c.x - s * 0.34, c.y - s * 0.12, s * 0.18, s * 0.24, 2.0, col);
    draw_triangle(vec2(c.x - s * 0.2, c.y - s * 0.12), vec2(c.x + s * 0.04, c.y - s * 0.32), vec2(c.x + s * 0.04, c.y + s * 0.32), col);
    draw_triangle(vec2(c.x - s * 0.2, c.y - s * 0.12), vec2(c.x + s * 0.04, c.y + s * 0.32), vec2(c.x - s * 0.2, c.y + s * 0.12), col);
    if on {
        for (i, r) in [s * 0.2, s * 0.34].iter().enumerate() {
            let n = 8;
            for k in 0..n {
                let t0 = -0.7 + 1.4 * k as f32 / n as f32;
                let t1 = -0.7 + 1.4 * (k + 1) as f32 / n as f32;
                draw_line(c.x + 0.08 * s + r * t0.cos(), c.y + r * t0.sin(), c.x + 0.08 * s + r * t1.cos(), c.y + r * t1.sin(), s * 0.07, alpha(col, 1.0 - i as f32 * 0.2));
            }
        }
    } else {
        draw_line(c.x + s * 0.14, c.y - s * 0.14, c.x + s * 0.38, c.y + s * 0.14, s * 0.08, col);
        draw_line(c.x + s * 0.38, c.y - s * 0.14, c.x + s * 0.14, c.y + s * 0.14, s * 0.08, col);
    }
}

pub fn icon_star(c: Vec2, r: f32, col: Color) {
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let rr = if i % 2 == 0 { r } else { r * 0.45 };
        pts.push(c + vec2(a.cos(), a.sin()) * rr);
    }
    for i in 0..10 {
        draw_triangle(c, pts[i], pts[(i + 1) % 10], col);
    }
}

// ---------------------------------------------------------------------------------------------------
// Boutons
// ---------------------------------------------------------------------------------------------------

/// Bouton « jouet » : face colorée sur une tranche plus sombre. `pressed` l'enfonce.
pub fn button_face(r: Rect, color: Color, pressed: bool, radius: f32) {
    let depth = 7.0;
    let off = if pressed { depth - 2.0 } else { 0.0 };
    rrect(r.x + 2.0, r.y + 6.0, r.w, r.h, radius, Color::new(0.0, 0.0, 0.1, 0.18));
    rrect(r.x, r.y + off, r.w, r.h, radius, shade(color, 0.68));
    rrect(r.x, r.y + off - depth + off * 0.0, r.w, r.h - 0.0, radius, color);
    rrect(r.x + 8.0, r.y + off - depth + 5.0, r.w - 16.0, (r.h * 0.32).min(18.0), radius * 0.6, Color::new(1.0, 1.0, 1.0, 0.2));
}

/// Décalage vertical du contenu d'un bouton (pour suivre la face).
pub fn button_content_dy(pressed: bool) -> f32 {
    if pressed {
        -2.0
    } else {
        -7.0
    }
}

pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// Rotation la plus courte de `a` vers `b`, d'une fraction `t`.
pub fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    let mut d = (b - a) % std::f32::consts::TAU;
    if d > std::f32::consts::PI {
        d -= std::f32::consts::TAU;
    }
    if d < -std::f32::consts::PI {
        d += std::f32::consts::TAU;
    }
    a + d * t
}

/// Taille de police réduite pour que `text` tienne dans `max_w` (traductions longues).
pub fn fit_size(font: &Font, text: &str, size: f32, max_w: f32) -> f32 {
    let w = text_size(font, text, size).x;
    if w > max_w && w > 0.0 {
        (size * max_w / w).max(size * 0.45)
    } else {
        size
    }
}

/// Texte centré sur plusieurs lignes, coupé aux espaces pour tenir dans `max_w`. Renvoie la hauteur.
pub fn text_wrap_c(font: &Font, text: &str, x: f32, y_top: f32, size: f32, max_w: f32, color: Color) -> f32 {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for w in text.split(' ') {
        let cand = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
        if text_size(font, &cand, size).x > max_w && !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
            cur = w.to_string();
        } else {
            cur = cand;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    let lh = size * 1.3;
    for (i, l) in lines.iter().enumerate() {
        text_c(font, l, x, y_top + lh * (i as f32 + 0.5), size, color);
    }
    lh * lines.len() as f32
}
