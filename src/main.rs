//! Bouchon ! — application (menus, écrans, boucle principale).

mod gfx;
mod play;
mod save;
mod sfx;

use macroquad::experimental::coroutines::start_coroutine;
use macroquad::prelude::*;

use bouchon::campaign::campaign;
use bouchon::gen::{endless_params, generate};
use bouchon::logic::{Dir, GarageDef, Kind, LevelDef, VehicleDef};

use gfx::*;
use play::{Play, PlayAction, PlayKind};
use save::SaveData;
use sfx::{Audio, Sfx};

pub struct Ctx {
    pub fonts: Fonts,
    pub audio: Audio,
    pub save: SaveData,
    pub campaign: Vec<LevelDef>,
}

enum Screen {
    Menu { t: f32 },
    Levels { page: usize },
    Play(Box<Play>),
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Bouchon !".to_owned(),
        window_width: 450,
        window_height: 800,
        high_dpi: true,
        sample_count: 4,
        window_resizable: true,
        ..Default::default()
    }
}

/// Caméra qui place le repère virtuel portrait au centre de l'écran, sans déformation.
fn make_camera() -> (Camera2D, Rect) {
    let (sw, sh) = (screen_width().max(1.0), screen_height().max(1.0));
    let scale = (sw / V_W).min(sh / V_H);
    let (vw, vh) = (sw / scale, sh / scale);
    let view = Rect::new((V_W - vw) * 0.5, (V_H - vh) * 0.5, vw, vh);
    let mut cam = Camera2D::from_display_rect(view);
    // from_display_rect retourne l'axe y (pensé pour les cibles de rendu) : on le remet vers le bas.
    cam.zoom.y = -cam.zoom.y;
    (cam, view)
}

fn endless_seed(n: u32) -> u64 {
    0xB0C4_0000 ^ (n as u64).wrapping_mul(0x9E37_79B9)
}

fn start_campaign(ctx: &mut Ctx, i: usize, fails: u32) -> Screen {
    let i = i.min(ctx.campaign.len().saturating_sub(1));
    Screen::Play(Box::new(Play::new(ctx.campaign[i].clone(), PlayKind::Campaign(i), fails, ctx)))
}

/// Niveau de démonstration (touche D dans le menu) : toutes les directions, véhicules longs, garage.
fn demo_level() -> LevelDef {
    let v = |x: i32, y: i32, d: Dir, k: Kind, c: u8| VehicleDef { x, y, dir: d.to_u8(), kind: k.to_u8(), color: c };
    let vehicles = vec![
        v(0, 0, Dir::Left, Kind::Car, 0),
        v(3, 0, Dir::Right, Kind::Van, 1),
        v(5, 1, Dir::Up, Kind::Bus, 2),
        v(0, 3, Dir::Down, Kind::Van, 3),
        v(2, 2, Dir::Up, Kind::Car, 4),
        v(3, 5, Dir::Down, Kind::Car, 0),
        v(4, 4, Dir::Right, Kind::Car, 1),
        v(1, 6, Dir::Left, Kind::Car, 5),
    ];
    let garages = vec![GarageDef { x: 2, y: 5, dir: Dir::Up.to_u8(), cars: vec![2, 4, 5] }];
    let mut seats = [0u32; 8];
    for x in &vehicles {
        seats[x.color as usize] += Kind::from_u8(x.kind).capacity();
    }
    for &c in &garages[0].cars {
        seats[c as usize] += Kind::Car.capacity();
    }
    let mut queue = Vec::new();
    for (c, &n) in seats.iter().enumerate() {
        queue.extend(std::iter::repeat(c as u8).take(n as usize));
    }
    LevelDef { w: 6, h: 7, vehicles, garages, slots: 5, locked: 2, queue, tier: 1 }
}

fn start_endless(ctx: &mut Ctx, n: u32, fails: u32) -> Screen {
    let level = generate(&endless_params(n), endless_seed(n));
    Screen::Play(Box::new(Play::new(level, PlayKind::Endless(n), fails, ctx)))
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut font = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/LilitaOne-Regular.ttf")).expect("police");
    font.set_filter(FilterMode::Linear);
    let save = SaveData::load();
    // Les sons se chargent en tâche de fond : dans un navigateur, l'audio attend le premier geste.
    let loader = start_coroutine(Audio::load());
    let mut ctx = Ctx { fonts: Fonts { main: font }, audio: Audio::silent(), save, campaign: campaign() };
    let mut audio_ready = false;
    rand::srand((get_time() * 1000.0) as u64);

    let mut screen = Screen::Menu { t: 0.0 };
    loop {
        if !audio_ready && loader.is_done() {
            if let Some(mut a) = loader.retrieve() {
                a.enabled = ctx.save.sound;
                ctx.audio = a;
            }
            audio_ready = true;
        }
        let (cam, view) = make_camera();
        set_camera(&cam);
        let mouse = cam.screen_to_world(Vec2::from(mouse_position()));
        let click = if is_mouse_button_pressed(MouseButton::Left) { Some(mouse) } else { None };
        clear_background(GRASS);

        let mut next: Option<Screen> = None;
        match &mut screen {
            Screen::Menu { t } => {
                *t += get_frame_time();
                if let Some(s) = menu(&mut ctx, *t, view, mouse, click) {
                    next = Some(s);
                }
            }
            Screen::Levels { page } => {
                if let Some(s) = levels(&mut ctx, page, view, mouse, click) {
                    next = Some(s);
                }
            }
            Screen::Play(p) => {
                let action = p.update(&mut ctx, click);
                p.draw(&ctx, view, mouse);
                match action {
                    PlayAction::None => {}
                    PlayAction::Home => {
                        ctx.save.store();
                        next = Some(Screen::Menu { t: 0.0 });
                    }
                    PlayAction::Retry => {
                        let fails = p.fails;
                        next = Some(match p.kind {
                            PlayKind::Campaign(i) => start_campaign(&mut ctx, i, fails),
                            PlayKind::Endless(n) => start_endless(&mut ctx, n, fails),
                        });
                    }
                    PlayAction::Next => {
                        next = Some(match p.kind {
                            PlayKind::Campaign(i) => {
                                ctx.save.set_done(i);
                                ctx.save.unlocked = ctx.save.unlocked.max(i as u32 + 1);
                                ctx.save.store();
                                if i + 1 < ctx.campaign.len() {
                                    start_campaign(&mut ctx, i + 1, 0)
                                } else {
                                    let n = ctx.save.endless;
                                    start_endless(&mut ctx, n, 0)
                                }
                            }
                            PlayKind::Endless(n) => {
                                ctx.save.endless = n + 1;
                                ctx.save.endless_best = ctx.save.endless_best.max(n);
                                ctx.save.store();
                                start_endless(&mut ctx, n + 1, 0)
                            }
                        });
                    }
                }
            }
        }
        if let Some(s) = next {
            screen = s;
        }
        next_frame().await
    }
}

// ---------------------------------------------------------------------------------------------------
// Menu principal
// ---------------------------------------------------------------------------------------------------

fn big_button(font: &Font, r: Rect, color: Color, title: &str, subtitle: &str, mouse: Vec2) {
    let pressed = r.contains(mouse) && is_mouse_button_down(MouseButton::Left);
    button_face(r, color, pressed, 30.0);
    let dy = button_content_dy(pressed);
    if subtitle.is_empty() {
        text_c_outline(font, title, r.x + r.w * 0.5, r.y + r.h * 0.5 + dy, 44.0, WHITE, shade(color, 0.5));
    } else {
        text_c_outline(font, title, r.x + r.w * 0.5, r.y + r.h * 0.5 - 16.0 + dy, 42.0, WHITE, shade(color, 0.5));
        text_c(font, subtitle, r.x + r.w * 0.5, r.y + r.h * 0.5 + 24.0 + dy, 24.0, Color::new(1.0, 1.0, 1.0, 0.92));
    }
}

fn menu(ctx: &mut Ctx, t: f32, view: Rect, mouse: Vec2, click: Option<Vec2>) -> Option<Screen> {
    let font = &ctx.fonts.main;
    play::draw_backdrop(view);
    // Défilé de voitures sur une route
    let road_y = 560.0;
    draw_rectangle(view.x, road_y - 52.0, view.w, 104.0, ASPHALT);
    let mut x = view.x;
    while x < view.x + view.w {
        draw_rectangle(x, road_y - 2.0, 22.0, 4.0, Color::new(1.0, 1.0, 1.0, 0.5));
        x += 44.0;
    }
    let span = view.w + 200.0;
    for i in 0..7 {
        let cells = [1, 1, 2, 1, 3, 1, 2][i];
        let len = [62.0, 62.0, 100.0, 62.0, 140.0, 62.0, 100.0][i];
        let px = view.x - 100.0 + ((t * 150.0 + i as f32 * span / 7.0) % span);
        let bob = (t * 9.0 + i as f32).sin() * 1.2;
        let xf = Xf::new(vec2(px, road_y + bob), std::f32::consts::FRAC_PI_2, 1.0);
        draw_vehicle(&xf, cells, len, 46.0, palette(i as u8), Some(WHITE), 1.0);
    }
    // Petite foule qui attend
    for k in 0..36 {
        let c = (k / 6) as u8;
        let px = 120.0 + (k % 18) as f32 * 27.0 + ((k / 18) as f32) * 13.0;
        let py = 410.0 + (k / 18) as f32 * 22.0 + ((t * 6.0 + k as f32).sin() * 1.5);
        draw_person(vec2(px, py), palette(c), 1.1);
    }
    // Titre
    let wob = (t * 2.2).sin() * 6.0;
    text_c_outline(font, "Bouchon !", V_W * 0.5, 210.0 + wob, 118.0, rgb(255, 214, 64), rgb(120, 40, 30));
    text_c(font, "Sors les voitures, embarque la foule.", V_W * 0.5, 315.0, 30.0, INK);

    let n_levels = ctx.campaign.len();
    let next_level = (ctx.save.unlocked as usize).min(n_levels.saturating_sub(1));
    let all_done = ctx.save.unlocked as usize >= n_levels;
    let play_r = Rect::new(150.0, 700.0, 420.0, 112.0);
    let endless_r = Rect::new(150.0, 840.0, 420.0, 112.0);
    let levels_r = Rect::new(150.0, 980.0, 420.0, 90.0);
    let sub = if all_done { "Campagne terminée !".to_string() } else { format!("Niveau {}", next_level + 1) };
    big_button(font, play_r, rgb(76, 190, 100), "Jouer", &sub, mouse);
    let esub = if ctx.save.endless_best > 0 { format!("Niveau {} · record {}", ctx.save.endless, ctx.save.endless_best) } else { format!("Niveau {}", ctx.save.endless) };
    big_button(font, endless_r, rgb(90, 150, 240), "Mode infini", &esub, mouse);
    big_button(font, levels_r, rgb(250, 170, 50), "Niveaux", "", mouse);

    // Réglages
    let snd_r = Rect::new(150.0, 1110.0, 200.0, 80.0);
    let sym_r = Rect::new(370.0, 1110.0, 200.0, 80.0);
    for (r, label, on) in [(snd_r, "Son", ctx.save.sound), (sym_r, "Formes", ctx.save.symbols)] {
        let pressed = r.contains(mouse) && is_mouse_button_down(MouseButton::Left);
        button_face(r, if on { rgb(255, 255, 255) } else { rgb(200, 204, 214) }, pressed, 22.0);
        let dy = button_content_dy(pressed);
        if label == "Son" {
            icon_sound(vec2(r.x + 46.0, r.y + r.h * 0.5 + dy), 42.0, INK, on);
        } else {
            play::symbol(vec2(r.x + 36.0, r.y + r.h * 0.5 + dy), 9.0, 1, INK, 0.0);
            play::symbol(vec2(r.x + 60.0, r.y + r.h * 0.5 + dy), 9.0, 4, INK, 0.0);
        }
        text_c(font, label, r.x + 130.0, r.y + r.h * 0.5 + dy, 28.0, INK);
    }
    text_c(font, concat!("v", env!("CARGO_PKG_VERSION")), V_W * 0.5, 1236.0, 20.0, Color::new(0.1, 0.2, 0.1, 0.5));

    if is_key_pressed(KeyCode::D) {
        let level = demo_level();
        if let Err(e) = level.validate() {
            eprintln!("niveau de démo invalide : {e:?}");
        } else {
            return Some(Screen::Play(Box::new(Play::new(level, PlayKind::Endless(0), 0, ctx))));
        }
    }
    let m = click?;
    if play_r.contains(m) {
        ctx.audio.play(Sfx::Click);
        if all_done {
            let n = ctx.save.endless;
            return Some(start_endless(ctx, n, 0));
        }
        return Some(start_campaign(ctx, next_level, 0));
    }
    if endless_r.contains(m) {
        ctx.audio.play(Sfx::Click);
        let n = ctx.save.endless;
        return Some(start_endless(ctx, n, 0));
    }
    if levels_r.contains(m) {
        ctx.audio.play(Sfx::Click);
        return Some(Screen::Levels { page: next_level / LEVELS_PER_PAGE });
    }
    if snd_r.contains(m) {
        ctx.save.sound = !ctx.save.sound;
        ctx.audio.enabled = ctx.save.sound;
        ctx.audio.play(Sfx::Click);
        ctx.save.store();
    }
    if sym_r.contains(m) {
        ctx.save.symbols = !ctx.save.symbols;
        ctx.audio.play(Sfx::Click);
        ctx.save.store();
    }
    None
}

// ---------------------------------------------------------------------------------------------------
// Choix du niveau
// ---------------------------------------------------------------------------------------------------

const LEVELS_PER_PAGE: usize = 30;

fn levels(ctx: &mut Ctx, page: &mut usize, view: Rect, mouse: Vec2, click: Option<Vec2>) -> Option<Screen> {
    let font = &ctx.fonts.main;
    play::draw_backdrop(view);
    text_c_outline(font, "Niveaux", V_W * 0.5, 44.0, 52.0, WHITE, INK);
    let n = ctx.campaign.len();
    let pages = n.div_ceil(LEVELS_PER_PAGE).max(1);
    *page = (*page).min(pages - 1);
    let cols = 5;
    let (bw, bh, gap) = (112.0, 104.0, 18.0);
    let x0 = V_W * 0.5 - (cols as f32 * bw + (cols - 1) as f32 * gap) * 0.5;
    let y0 = 150.0;
    let mut chosen = None;
    let start = *page * LEVELS_PER_PAGE;
    for k in 0..LEVELS_PER_PAGE {
        let i = start + k;
        if i >= n {
            break;
        }
        let r = Rect::new(x0 + (k % cols) as f32 * (bw + gap), y0 + (k / cols) as f32 * (bh + gap), bw, bh);
        let unlocked = i as u32 <= ctx.save.unlocked;
        let done = ctx.save.is_done(i);
        let tier = ctx.campaign[i].tier;
        let col = if !unlocked {
            rgb(170, 176, 190)
        } else if done {
            rgb(76, 190, 100)
        } else if tier >= 1 {
            rgb(232, 90, 70)
        } else {
            rgb(90, 150, 240)
        };
        let pressed = unlocked && r.contains(mouse) && is_mouse_button_down(MouseButton::Left);
        button_face(r, col, pressed, 22.0);
        let dy = button_content_dy(pressed);
        if unlocked {
            text_c_outline(font, &format!("{}", i + 1), r.x + r.w * 0.5, r.y + r.h * 0.5 + dy - 4.0, 44.0, WHITE, shade(col, 0.5));
            if done {
                icon_star(vec2(r.x + r.w - 18.0, r.y + 16.0 + dy), 13.0, rgb(255, 214, 64));
            }
        } else {
            icon_lock(vec2(r.x + r.w * 0.5, r.y + r.h * 0.5 + dy), 44.0, WHITE, 5.0);
        }
        if let Some(m) = click {
            if unlocked && r.contains(m) {
                chosen = Some(i);
            }
        }
    }
    // Navigation
    let back = Rect::new(40.0, 1150.0, 200.0, 80.0);
    let prev = Rect::new(330.0, 1150.0, 150.0, 80.0);
    let nextp = Rect::new(500.0, 1150.0, 150.0, 80.0);
    big_button(font, back, rgb(150, 160, 190), "Retour", "", mouse);
    if pages > 1 {
        big_button(font, prev, if *page > 0 { rgb(250, 170, 50) } else { rgb(190, 190, 200) }, "<", "", mouse);
        big_button(font, nextp, if *page + 1 < pages { rgb(250, 170, 50) } else { rgb(190, 190, 200) }, ">", "", mouse);
        text_c(font, &format!("{}/{}", *page + 1, pages), 490.0, 1120.0, 24.0, INK);
    }
    if let Some(i) = chosen {
        ctx.audio.play(Sfx::Click);
        return Some(start_campaign(ctx, i, 0));
    }
    let m = click?;
    if back.contains(m) {
        ctx.audio.play(Sfx::Click);
        return Some(Screen::Menu { t: 0.0 });
    }
    if pages > 1 && prev.contains(m) && *page > 0 {
        *page -= 1;
        ctx.audio.play(Sfx::Click);
    }
    if pages > 1 && nextp.contains(m) && *page + 1 < pages {
        *page += 1;
        ctx.audio.play(Sfx::Click);
    }
    None
}
