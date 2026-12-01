//! L'écran du défi du jour (v0.7) : la carte du jour choisi (ses modificateurs, son état, « Jouer » et
//! « Partager »), le calendrier du mois, et le texte de partage. Spécification : `docs/idees/defi_du_jour.md`,
//! §6 et §7. Rien ici ne génère de niveau : les modificateurs se calculent sur la date seule.

use macroquad::prelude::*;

use bouchon::defi::{self, Date, Modifier, EPOCH};
use bouchon::logic::LevelDef;

use crate::clock;
use crate::gfx::*;
use crate::i18n::{fill, month_name, tr, weekday_initials, Lang, T};
use crate::play;
use crate::save::DefiDay;
use crate::sfx::Sfx;
use crate::Ctx;

/// Le site du jeu, à la fin du texte de partage.
pub const SITE: &str = "https://guiwald.github.io/bouchon/";
/// Conseil « défi présenté ».
const SEEN: &str = "defi";

/// Numéro du défi d'aujourd'hui.
pub fn today_number() -> u32 {
    defi::number(clock::today())
}

/// Numéro d'une date, sans plancher : 0 ou moins pour une date d'avant le n° 1.
fn raw_number(date: Date) -> i64 {
    date.days() - EPOCH.days() + 1
}

/// Ce qu'on fait en quittant l'écran du défi.
pub enum DefiNav {
    Back,
    Play(u32),
}

pub struct DefiState {
    /// Jour montré dans la carte.
    pub selected: u32,
    /// Mois du calendrier.
    y: i32,
    m: u32,
    /// Carte de présentation de la première visite, ouverte depuis…
    intro: Option<f32>,
    share: Option<SharePanel>,
}

impl DefiState {
    /// L'écran du défi, sur le jour `selected` (aujourd'hui par défaut).
    pub fn new(ctx: &Ctx, selected: Option<u32>) -> DefiState {
        let today = today_number();
        let day = selected.unwrap_or(today).clamp(1, today);
        let d = defi::date_of(day);
        let intro = if ctx.save.seen(SEEN) { None } else { Some(0.0) };
        DefiState { selected: day, y: d.y, m: d.m, intro, share: None }
    }
}

// ---------------------------------------------------------------------------------------------------
// Le texte de partage
// ---------------------------------------------------------------------------------------------------

/// Texte de partage d'un défi réussi : le numéro, la date et le code du niveau ; les étoiles et les essais de
/// la première victoire (le résultat officiel) ; le site. Rien du niveau lui-même. Seulement des caractères du
/// plan de base (★, ☆, ·) : sur Android, la copie passe par `NewStringUTF`.
pub fn share_text(lang: Lang, day: u32, d: &DefiDay) -> String {
    let date = defi::date_of(day);
    let stars: String = (0..3u8).map(|i| if i < d.first_stars { '★' } else { '☆' }).collect();
    let code = if d.code.is_empty() { String::new() } else { format!(" · {}", d.code) };
    format!("Bouchon ! {} · {:02}/{:02}/{}{}\n{} {}\n{}", fill(tr(lang, T::DefiN), &[&day.to_string()]), date.d, date.m, date.y, code, stars, how(lang, d), SITE)
}

/// « du premier coup » ou « en 3 essais ».
fn how(lang: Lang, d: &DefiDay) -> String {
    if d.first_try() {
        tr(lang, T::DefiShareFirst).to_string()
    } else {
        fill(tr(lang, T::DefiShareTries), &[&d.won_at.to_string()])
    }
}

/// Le texte de partage, copié dans le presse-papiers et montré dans tous les cas.
pub struct SharePanel {
    /// La première ligne, le reste de la deuxième (après les étoiles, dessinées en icônes), et le nombre
    /// d'étoiles.
    head: String,
    tail: String,
    stars: u8,
    copied: clock::Copy,
    pub t: f32,
}

/// Ouvre le texte de partage du défi n° `day`, s'il est réussi, et le copie.
pub fn share_panel(ctx: &mut Ctx, day: u32, level: &LevelDef) -> Option<SharePanel> {
    let mut d = ctx.save.defi_day(day).filter(|d| d.won())?.clone();
    if d.code.is_empty() {
        d.code = defi::code(level);
    }
    Some(SharePanel::new(ctx.lang, day, &d))
}

impl SharePanel {
    fn new(lang: Lang, day: u32, d: &DefiDay) -> SharePanel {
        let text = share_text(lang, day, d);
        let copied = clock::copy_text(&text);
        let head = text.lines().next().unwrap_or("").to_string();
        SharePanel { head, tail: how(lang, d), stars: d.first_stars, copied, t: 0.0 }
    }

    /// Avance l'animation, et lit la réponse du navigateur à la copie.
    pub fn update(&mut self, dt: f32) {
        self.t += dt;
        if self.copied == clock::Copy::Pending {
            self.copied = clock::copy_state();
        }
    }

    pub fn draw(&self, ctx: &Ctx) {
        let font = &ctx.fonts.main;
        let k = ease_out_back((self.t / 0.3).min(1.0));
        draw_rectangle(-1000.0, -1000.0, 3000.0, 4000.0, Color::new(0.06, 0.07, 0.15, 0.5 * (self.t / 0.2).min(1.0)));
        let card = Rect::new(50.0, 380.0 + (1.0 - k) * 300.0, V_W - 100.0, 500.0);
        rrect(card.x + 4.0, card.y + 10.0, card.w, card.h, 34.0, Color::new(0.0, 0.0, 0.1, 0.25));
        rrect(card.x, card.y, card.w, card.h, 34.0, rgb(255, 250, 240));
        let x = V_W * 0.5;
        let t = tr(ctx.lang, T::DefiShare);
        text_c_outline(font, t, x, card.y + 56.0, fit_size(font, t, 48.0, card.w - 60.0), rgb(255, 210, 60), rgb(200, 90, 20));
        // Le texte, tel qu'il est copié : les étoiles en icônes (la police n'a pas ★).
        let paper = Rect::new(card.x + 30.0, card.y + 100.0, card.w - 60.0, 196.0);
        rrect(paper.x, paper.y, paper.w, paper.h, 18.0, rgb(238, 240, 246));
        text_c(font, &self.head, x, paper.y + 40.0, fit_size(font, &self.head, 26.0, paper.w - 30.0), INK);
        let size = fit_size(font, &self.tail, 26.0, paper.w - 170.0);
        let w = 3.0 * 30.0 + 14.0 + text_size(font, &self.tail, size).x;
        let x0 = x - w * 0.5;
        for i in 0..3u8 {
            icon_star(vec2(x0 + 15.0 + i as f32 * 30.0, paper.y + 96.0), 13.0, if i < self.stars { rgb(255, 200, 40) } else { rgb(205, 200, 190) });
        }
        text_c(font, &self.tail, x0 + 104.0 + (w - 104.0) * 0.5, paper.y + 96.0, size, INK);
        text_c(font, SITE, x, paper.y + 152.0, fit_size(font, SITE, 22.0, paper.w - 30.0), shade(INK, 1.6));
        let (msg, col) = match self.copied {
            clock::Copy::Done => (tr(ctx.lang, T::DefiCopied), rgb(40, 140, 70)),
            clock::Copy::Failed => (tr(ctx.lang, T::DefiNotCopied), rgb(190, 70, 50)),
            clock::Copy::Pending => ("…", shade(INK, 1.6)),
        };
        text_wrap_c(font, msg, x, card.y + 316.0, 26.0, card.w - 60.0, col);
        let r = Rect::new(card.x + card.w * 0.5 - 150.0, card.y + card.h - 90.0, 300.0, 70.0);
        button_face(r, rgb(76, 190, 100), false, 24.0);
        let t = tr(ctx.lang, T::GotIt);
        text_c_outline(font, t, r.x + r.w * 0.5, r.y + r.h * 0.5 - 6.0, fit_size(font, t, 30.0, r.w - 30.0), WHITE, rgb(40, 120, 60));
    }
}

// ---------------------------------------------------------------------------------------------------
// Les icônes des modificateurs
// ---------------------------------------------------------------------------------------------------

/// Texte d'un modificateur.
pub fn modifier_text(lang: Lang, m: Modifier) -> &'static str {
    tr(
        lang,
        match m {
            Modifier::Place => T::ModPlace,
            Modifier::Bench => T::ModBench,
            Modifier::Barriers => T::ModBarriers,
            Modifier::Groups => T::ModGroups,
            Modifier::Garages => T::ModGarages,
            Modifier::Buses => T::ModBuses,
            Modifier::Cars => T::ModCars,
            Modifier::BigLot => T::ModBigLot,
            Modifier::SmallLot => T::ModSmallLot,
        },
    )
}

/// Icône d'un modificateur, dans un carré de côté `s` centré en `c` : chacune a sa forme (lecture sans la
/// couleur).
pub fn modifier_icon(m: Modifier, c: Vec2, s: f32) {
    let ink = INK;
    match m {
        Modifier::Place => {
            // Une place de parking, et un « + ».
            dashed_rrect(c.x - s * 0.42, c.y - s * 0.3, s * 0.84, s * 0.6, s * 0.1, 3.0, 8.0, ink);
            icon_plus(c, s * 0.5, rgb(250, 180, 50), s * 0.1);
        }
        Modifier::Bench => {
            let wood = rgb(176, 112, 64);
            let w = s * 0.86;
            for dx in [-0.34f32, 0.28] {
                rrect(c.x + dx * s, c.y + s * 0.02, s * 0.07, s * 0.22, 2.0, ink);
            }
            rrect(c.x - w * 0.5, c.y - s * 0.3, w, s * 0.12, 4.0, shade(wood, 0.62));
            rrect(c.x - w * 0.52, c.y - s * 0.08, w * 1.04, s * 0.14, 4.0, wood);
        }
        Modifier::Barriers => {
            // Un poteau et une barre rayée.
            rrect(c.x - s * 0.44, c.y - s * 0.3, s * 0.1, s * 0.62, 3.0, ink);
            let (x0, w, h) = (c.x - s * 0.36, s * 0.8, s * 0.18);
            rrect(x0, c.y - h * 0.5, w, h, h * 0.4, WHITE);
            for i in 0..4 {
                let x = x0 + i as f32 * w / 4.0;
                draw_rectangle(x + w / 16.0, c.y - h * 0.5, w / 8.0, h, rgb(232, 76, 61));
            }
            draw_rectangle_lines(x0, c.y - h * 0.5, w, h, 2.0, ink);
        }
        Modifier::Groups => {
            for (i, dx) in [-0.26f32, 0.0, 0.26].into_iter().enumerate() {
                draw_person(c + vec2(dx * s, (i == 1) as u8 as f32 * -s * 0.06 + s * 0.04), palette(2), s / 50.0);
            }
            draw_circle_lines(c.x, c.y, s * 0.46, 3.0, ink);
        }
        Modifier::Garages => {
            // Une maison de garage : toit, murs, porte rayée.
            draw_triangle(c + vec2(-s * 0.46, -s * 0.06), c + vec2(s * 0.46, -s * 0.06), c + vec2(0.0, -s * 0.44), ink);
            rrect(c.x - s * 0.36, c.y - s * 0.08, s * 0.72, s * 0.5, 3.0, rgb(220, 214, 200));
            rrect(c.x - s * 0.22, c.y + s * 0.04, s * 0.44, s * 0.38, 2.0, rgb(120, 128, 150));
            for i in 1..4 {
                let y = c.y + s * 0.04 + i as f32 * s * 0.095;
                draw_line(c.x - s * 0.22, y, c.x + s * 0.22, y, 2.0, ink);
            }
        }
        Modifier::Buses => {
            let xf = Xf::new(c, std::f32::consts::FRAC_PI_2, s / 150.0);
            draw_vehicle(&xf, 3, 140.0, 46.0, palette(1), Some(WHITE), 1.0);
        }
        Modifier::Cars => {
            for dx in [-0.22f32, 0.22] {
                let xf = Xf::new(c + vec2(dx * s, 0.0), 0.0, s / 80.0);
                draw_vehicle(&xf, 1, 62.0, 46.0, palette(if dx < 0.0 { 0 } else { 3 }), Some(WHITE), 1.0);
            }
        }
        Modifier::BigLot | Modifier::SmallLot => {
            // Une grille de cases : grande et clairsemée, ou petite et pleine.
            let (n, fill_all) = if m == Modifier::BigLot { (5, false) } else { (3, true) };
            let cell = s * 0.84 / n as f32;
            let x0 = c.x - cell * n as f32 * 0.5;
            let y0 = c.y - cell * n as f32 * 0.5;
            for i in 0..n {
                for j in 0..n {
                    let full = fill_all || (i * 7 + j * 3) % 4 == 0;
                    let r = Rect::new(x0 + i as f32 * cell + 1.5, y0 + j as f32 * cell + 1.5, cell - 3.0, cell - 3.0);
                    if full {
                        rrect(r.x, r.y, r.w, r.h, 3.0, ink);
                    } else {
                        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, alpha(ink, 0.5));
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------
// L'écran
// ---------------------------------------------------------------------------------------------------

const CARD: Rect = Rect { x: 30.0, y: 92.0, w: 660.0, h: 410.0 };
const PLAY_R: Rect = Rect { x: 60.0, y: 404.0, w: 290.0, h: 80.0 };
const SHARE_R: Rect = Rect { x: 370.0, y: 404.0, w: 290.0, h: 80.0 };
const PREV_R: Rect = Rect { x: 34.0, y: 516.0, w: 96.0, h: 64.0 };
const NEXT_R: Rect = Rect { x: 590.0, y: 516.0, w: 96.0, h: 64.0 };
const BACK_R: Rect = Rect { x: 150.0, y: 1184.0, w: 420.0, h: 80.0 };
/// Le calendrier : 7 colonnes, 6 rangées au plus.
const CELL: (f32, f32, f32) = (86.0, 76.0, 7.0);
const GRID_TOP: f32 = 636.0;
const INTRO_OK: Rect = Rect { x: 190.0, y: 760.0, w: 340.0, h: 76.0 };

fn cell_rect(row: usize, col: usize) -> Rect {
    let (w, h, gap) = CELL;
    let x0 = V_W * 0.5 - (7.0 * w + 6.0 * gap) * 0.5;
    Rect::new(x0 + col as f32 * (w + gap), GRID_TOP + row as f32 * (h + gap), w, h)
}

fn pressed_on(r: Rect, mouse: Vec2) -> bool {
    r.contains(mouse) && is_mouse_button_down(MouseButton::Left)
}

/// État d'un jour, en mots (carte du jour et menu).
pub fn status_text(lang: Lang, d: Option<&DefiDay>) -> String {
    match d {
        Some(d) if d.won() && d.first_try() => tr(lang, T::DefiFirstTry).to_string(),
        Some(d) if d.won() => fill(tr(lang, T::DefiWonIn), &[&d.won_at.to_string()]),
        Some(d) if d.tries == 1 => tr(lang, T::DefiTriesOne).to_string(),
        Some(d) if d.tries > 1 => fill(tr(lang, T::DefiTries), &[&d.tries.to_string()]),
        _ => tr(lang, T::DefiToPlay).to_string(),
    }
}

/// Le bouton Retour d'Android, ou Échap (v0.9) : il ferme d'abord la carte de présentation ou le texte de
/// partage, comme un toucher ; sinon, il renvoie `true` pour revenir au menu.
pub fn back(ctx: &mut Ctx, st: &mut DefiState) -> bool {
    if let Some(t) = st.intro {
        if t > 0.4 {
            ctx.audio.play(Sfx::Click);
            st.intro = None;
            ctx.save.mark_seen(SEEN);
            ctx.save.store();
        }
        return false;
    }
    ctx.audio.play(Sfx::Click);
    st.share.take().is_none()
}

/// L'écran du défi. Renvoie ce qu'il faut faire en le quittant.
pub fn screen(ctx: &mut Ctx, st: &mut DefiState, view: Rect, mouse: Vec2, click: Option<Vec2>) -> Option<DefiNav> {
    let dt = get_frame_time().min(0.05);
    let lang = ctx.lang;
    let today = today_number();
    st.selected = st.selected.clamp(1, today);
    play::draw_backdrop_to(view, 1168.0);
    {
        let font = &ctx.fonts.main;
        text_c_outline(font, tr(lang, T::DefiTitle), V_W * 0.5, 48.0, fit_size(font, tr(lang, T::DefiTitle), 50.0, 600.0), WHITE, INK);
        draw_card(ctx, st, mouse);
        draw_calendar(ctx, st, today, mouse);
        big(font, BACK_R, rgb(150, 160, 190), tr(lang, T::Back), pressed_on(BACK_R, mouse));
    }
    if let Some(t) = &mut st.intro {
        *t += dt;
        draw_intro(ctx, *t);
    }
    if let Some(p) = &mut st.share {
        p.update(dt);
        p.draw(ctx);
    }
    let m = click?;
    // Les fenêtres par-dessus : un toucher les ferme.
    if let Some(t) = st.intro {
        if t > 0.4 && INTRO_OK.contains(m) {
            ctx.audio.play(Sfx::Click);
            st.intro = None;
            ctx.save.mark_seen(SEEN);
            ctx.save.store();
        }
        return None;
    }
    if let Some(p) = &st.share {
        if p.t > 0.3 {
            ctx.audio.play(Sfx::Click);
            st.share = None;
        }
        return None;
    }
    if BACK_R.contains(m) {
        ctx.audio.play(Sfx::Click);
        return Some(DefiNav::Back);
    }
    if PLAY_R.contains(m) {
        ctx.audio.play(Sfx::Click);
        return Some(DefiNav::Play(st.selected));
    }
    if SHARE_R.contains(m) {
        if let Some(d) = ctx.save.defi_day(st.selected).filter(|d| d.won()).cloned() {
            ctx.audio.play(Sfx::Click);
            st.share = Some(SharePanel::new(lang, st.selected, &d));
        }
        return None;
    }
    let (first, last) = month_bounds(today);
    if PREV_R.contains(m) && (st.y, st.m) > first {
        ctx.audio.play(Sfx::Click);
        (st.y, st.m) = if st.m == 1 { (st.y - 1, 12) } else { (st.y, st.m - 1) };
    }
    if NEXT_R.contains(m) && (st.y, st.m) < last {
        ctx.audio.play(Sfx::Click);
        (st.y, st.m) = if st.m == 12 { (st.y + 1, 1) } else { (st.y, st.m + 1) };
    }
    for (row, col, date) in month_cells(st.y, st.m) {
        let n = raw_number(date);
        if n >= 1 && n <= today as i64 && cell_rect(row, col).contains(m) {
            ctx.audio.play(Sfx::Click);
            st.selected = n as u32;
        }
    }
    None
}

/// Premier et dernier mois du calendrier : celui du n° 1, et celui d'aujourd'hui.
fn month_bounds(today: u32) -> ((i32, u32), (i32, u32)) {
    let t = defi::date_of(today);
    ((EPOCH.y, EPOCH.m), (t.y, t.m))
}

/// Les jours d'un mois, avec leur rangée et leur colonne (lundi d'abord).
fn month_cells(y: i32, m: u32) -> Vec<(usize, usize, Date)> {
    let first = Date { y, m, d: 1 };
    let offset = first.weekday() as usize;
    (1..=defi::days_in_month(y, m)).map(|d| {
        let k = offset + d as usize - 1;
        (k / 7, k % 7, Date { y, m, d })
    }).collect()
}

fn big(font: &Font, r: Rect, col: Color, title: &str, pressed: bool) {
    button_face(r, col, pressed, 24.0);
    let dy = button_content_dy(pressed);
    text_c_outline(font, title, r.x + r.w * 0.5, r.y + r.h * 0.5 - 4.0 + dy, fit_size(font, title, 36.0, r.w - 30.0), WHITE, shade(col, 0.5));
}

/// La carte du jour choisi : numéro et date, modificateurs, état, « Jouer » et « Partager ».
fn draw_card(ctx: &Ctx, st: &DefiState, mouse: Vec2) {
    let font = &ctx.fonts.main;
    let lang = ctx.lang;
    let day = st.selected;
    let date = defi::date_of(day);
    rrect(CARD.x + 4.0, CARD.y + 8.0, CARD.w, CARD.h, 30.0, Color::new(0.0, 0.0, 0.1, 0.18));
    rrect(CARD.x, CARD.y, CARD.w, CARD.h, 30.0, rgb(255, 250, 240));
    let head = format!("{} · {:02}/{:02}/{}", fill(tr(lang, T::DefiN), &[&day.to_string()]), date.d, date.m, date.y);
    text_c(font, &head, V_W * 0.5, CARD.y + 40.0, fit_size(font, &head, 34.0, CARD.w - 40.0), INK);
    // Les modificateurs : une icône et son texte, sur une ou deux rangées.
    let mods = defi::modifiers(day);
    // Centrés entre l'en-tête et l'état du jour.
    let top = CARD.y + 70.0 + (180.0 - (mods.len() as f32 * 92.0 - 12.0)) * 0.5;
    for (i, &m) in mods.iter().enumerate() {
        let y = top + i as f32 * 92.0;
        let tile = Rect::new(CARD.x + 22.0, y, 80.0, 80.0);
        rrect(tile.x, tile.y, tile.w, tile.h, 20.0, rgb(232, 236, 246));
        modifier_icon(m, vec2(tile.x + 40.0, tile.y + 40.0), 62.0);
        let text = modifier_text(lang, m);
        let w = CARD.w - 150.0;
        let lines = if text_size(font, text, 27.0).x > w { 2.0 } else { 1.0 };
        text_wrap_c(font, text, CARD.x + 120.0 + w * 0.5, y + 40.0 - lines * 16.0, 27.0, w, INK);
    }
    // L'état du jour : les étoiles (les meilleures) et les essais.
    let d = ctx.save.defi_day(day);
    let y = CARD.y + 280.0;
    let status = status_text(lang, d);
    let won = d.is_some_and(|d| d.won());
    let size = fit_size(font, &status, 28.0, CARD.w - 200.0);
    let w = text_size(font, &status, size).x + if won { 110.0 } else { 0.0 };
    let x0 = V_W * 0.5 - w * 0.5;
    if let Some(d) = d.filter(|d| d.won()) {
        for i in 0..3u8 {
            icon_star(vec2(x0 + 16.0 + i as f32 * 32.0, y), 14.0, if i < d.stars { rgb(255, 200, 40) } else { rgb(214, 210, 200) });
        }
    }
    text_c(font, &status, x0 + (w + if won { 110.0 } else { 0.0 }) * 0.5, y, size, if won { rgb(40, 120, 60) } else { INK });
    big(font, PLAY_R, rgb(76, 190, 100), tr(lang, T::Play), pressed_on(PLAY_R, mouse));
    if won {
        big(font, SHARE_R, rgb(90, 150, 240), tr(lang, T::DefiShare), pressed_on(SHARE_R, mouse));
    } else {
        button_face(SHARE_R, rgb(214, 216, 224), false, 24.0);
        let t = tr(lang, T::DefiShare);
        text_c(font, t, SHARE_R.x + SHARE_R.w * 0.5, SHARE_R.y + SHARE_R.h * 0.5 - 4.0, fit_size(font, t, 32.0, SHARE_R.w - 30.0), rgb(150, 154, 168));
    }
}

/// Le calendrier du mois : chaque jour se lit sans la couleur (§6 de la spécification).
fn draw_calendar(ctx: &Ctx, st: &DefiState, today: u32, mouse: Vec2) {
    let font = &ctx.fonts.main;
    let lang = ctx.lang;
    let (first, last) = month_bounds(today);
    let title = format!("{} {}", month_name(lang, st.m), st.y);
    text_c_outline(font, &title, V_W * 0.5, 548.0, fit_size(font, &title, 40.0, 420.0), WHITE, INK);
    for (r, on, label) in [(PREV_R, (st.y, st.m) > first, "<"), (NEXT_R, (st.y, st.m) < last, ">")] {
        let col = if on { rgb(250, 170, 50) } else { rgb(196, 198, 206) };
        button_face(r, col, on && pressed_on(r, mouse), 20.0);
        text_c_outline(font, label, r.x + r.w * 0.5, r.y + r.h * 0.5 - 4.0, 40.0, WHITE, shade(col, 0.5));
    }
    for (col, w) in weekday_initials(lang).iter().enumerate() {
        let r = cell_rect(0, col);
        text_c(font, w, r.x + r.w * 0.5, GRID_TOP - 18.0, 24.0, alpha(INK, 0.75));
    }
    let mut won = 0;
    let mut open = 0;
    for (row, col, date) in month_cells(st.y, st.m) {
        let r = cell_rect(row, col);
        let n = raw_number(date);
        let num = date.d.to_string();
        if n < 1 || n > today as i64 {
            // Avant le n° 1, ou à venir : le chiffre seul, pâle.
            text_c(font, &num, r.x + r.w * 0.5, r.y + r.h * 0.5 - 4.0, 28.0, alpha(INK, 0.3));
            continue;
        }
        let n = n as u32;
        open += 1;
        let d = ctx.save.defi_day(n);
        let is_won = d.is_some_and(|d| d.won());
        won += is_won as u32;
        if n == st.selected {
            rrect(r.x - 6.0, r.y - 6.0, r.w + 12.0, r.h + 12.0, 22.0, Color::new(1.0, 0.85, 0.25, 0.95));
        }
        let face = if is_won { rgb(76, 190, 100) } else { rgb(252, 252, 255) };
        button_face(r, face, pressed_on(r, mouse), 18.0);
        let dy = button_content_dy(pressed_on(r, mouse));
        let ink = if is_won { WHITE } else { INK };
        text_c(font, &num, r.x + r.w * 0.5, r.y + 24.0 + dy, 28.0, ink);
        if n == today {
            rrect_ring(r.x - 2.0, r.y - 2.0, r.w + 4.0, r.h + 4.0, 19.0, 5.0, INK);
        }
        match d {
            Some(d) if d.won() => {
                // Une coche, les meilleures étoiles, et une médaille « 1 » au premier essai.
                let c = vec2(r.x + r.w - 17.0, r.y + 15.0 + dy);
                draw_line(c.x - 7.0, c.y, c.x - 2.0, c.y + 5.0, 3.5, WHITE);
                draw_line(c.x - 2.0, c.y + 5.0, c.x + 7.0, c.y - 6.0, 3.5, WHITE);
                for i in 0..3u8 {
                    icon_star(vec2(r.x + r.w * 0.5 + (i as f32 - 1.0) * 20.0, r.y + r.h - 18.0 + dy), 8.5, if i < d.stars { rgb(255, 214, 64) } else { Color::new(0.0, 0.1, 0.05, 0.3) });
                }
                if d.first_try() {
                    let c = vec2(r.x + 16.0, r.y + 15.0 + dy);
                    draw_circle(c.x, c.y, 12.0, rgb(255, 214, 64));
                    draw_circle_lines(c.x, c.y, 12.0, 2.0, shade(rgb(255, 214, 64), 0.6));
                    text_c(font, "1", c.x, c.y - 1.0, 18.0, INK);
                }
            }
            Some(d) if d.tries > 0 => {
                // Essayé, pas encore réussi : un petit cercle vide.
                draw_circle_lines(r.x + r.w * 0.5, r.y + r.h - 18.0 + dy, 8.0, 3.0, INK);
            }
            _ => {}
        }
    }
    let t = fill(tr(lang, T::DefiMonthCount), &[&won.to_string(), &open.to_string()]);
    text_c(font, &t, V_W * 0.5, 1146.0, fit_size(font, &t, 28.0, 600.0), INK);
}

/// Carte de la première visite.
fn draw_intro(ctx: &Ctx, t: f32) {
    let font = &ctx.fonts.main;
    let k = ease_out_back((t / 0.35).min(1.0));
    draw_rectangle(-1000.0, -1000.0, 3000.0, 4000.0, Color::new(0.06, 0.07, 0.15, 0.5 * (t / 0.25).min(1.0)));
    let off = (1.0 - k) * 300.0;
    let card = Rect::new(60.0, 380.0 + off, V_W - 120.0, 480.0);
    rrect(card.x + 4.0, card.y + 10.0, card.w, card.h, 34.0, Color::new(0.0, 0.0, 0.1, 0.25));
    rrect(card.x, card.y, card.w, card.h, 34.0, rgb(255, 250, 240));
    let title = tr(ctx.lang, T::DefiTitle);
    text_c_outline(font, title, V_W * 0.5, card.y + 64.0, fit_size(font, title, 56.0, card.w - 60.0), rgb(255, 210, 60), rgb(200, 90, 20));
    // Un petit calendrier dessiné.
    let c = vec2(V_W * 0.5, card.y + 150.0);
    rrect(c.x - 50.0, c.y - 40.0, 100.0, 84.0, 12.0, WHITE);
    rrect(c.x - 50.0, c.y - 40.0, 100.0, 24.0, 12.0, rgb(232, 76, 61));
    text_c(font, &defi::date_of(today_number()).d.to_string(), c.x, c.y + 14.0, 40.0, INK);
    text_wrap_c(font, tr(ctx.lang, T::DefiIntro), V_W * 0.5, card.y + 214.0, 28.0, card.w - 70.0, INK);
    let r = Rect::new(INTRO_OK.x, INTRO_OK.y + off, INTRO_OK.w, INTRO_OK.h);
    button_face(r, rgb(76, 190, 100), false, 26.0);
    let t = tr(ctx.lang, T::GotIt);
    text_c_outline(font, t, r.x + r.w * 0.5, r.y + r.h * 0.5 - 6.0, fit_size(font, t, 34.0, r.w - 30.0), WHITE, rgb(40, 120, 60));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le texte de partage : la forme attendue, rien du niveau, seulement des caractères du plan de base, et
    /// des glyphes de la police pour tout ce que le panneau écrit (les étoiles sont dessinées en icônes).
    #[test]
    fn share_text_is_spoiler_free_and_portable() {
        let font = include_bytes!("../assets/fonts/LilitaOne-Regular.ttf");
        let face = ttf_parser::Face::parse(font, 0).expect("police");
        let first = DefiDay { day: 12, tries: 1, won_at: 1, first_stars: 2, stars: 3, aids: 0, ver: 1, code: "a3f9".into() };
        let third = DefiDay { won_at: 3, tries: 3, first_stars: 3, ..first.clone() };
        assert_eq!(share_text(Lang::Fr, 12, &first), format!("Bouchon ! Défi n° 12 · 12/12/2026 · a3f9\n★★☆ du premier coup\n{SITE}"));
        assert_eq!(share_text(Lang::En, 12, &third), format!("Bouchon ! Challenge #12 · 12/12/2026 · a3f9\n★★★ in 3 tries\n{SITE}"));
        for lang in Lang::ALL {
            for d in [&first, &third] {
                let text = share_text(lang, 12, d);
                assert_eq!(text.lines().count(), 3);
                assert!(text.chars().all(|c| (c as u32) < 0x10000), "{lang:?} : hors du plan de base");
                for ch in text.chars().filter(|&c| c != '★' && c != '☆' && c != '\n' && c != ' ') {
                    assert!(face.glyph_index(ch).is_some(), "glyphe manquant {ch:?} ({lang:?})");
                }
            }
        }
    }

    #[test]
    fn calendar_cells() {
        // Décembre 2026 commence un mardi (deuxième colonne) et tient sur 5 rangées.
        let cells = month_cells(2026, 12);
        assert_eq!(cells.len(), 31);
        assert_eq!((cells[0].0, cells[0].1), (0, 1));
        assert_eq!((cells[30].0, cells[30].1), (4, 3));
        // Au plus 6 rangées, quel que soit le mois.
        for y in 2026..2030 {
            for m in 1..=12 {
                assert!(month_cells(y, m).iter().all(|c| c.0 < 6 && c.1 < 7));
            }
        }
        assert_eq!(raw_number(Date { y: 2026, m: 11, d: 30 }), 0);
        assert_eq!(raw_number(EPOCH), 1);
    }
}
