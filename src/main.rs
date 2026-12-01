//! Bouchon ! — application (menus, écrans, boucle principale).

mod back_button;
mod clock;
mod cosmetics;
mod defi_ui;
mod gfx;
mod haptics;
mod i18n;
mod play;
// « Donner mon avis » (v1.1) : le module commun Retours (`~/Projets/retours/integration/`), copié tel quel.
// Chaque plateforme n'en prend qu'une partie : le reste est du code mort pour elle.
#[allow(dead_code)]
mod retours;
#[cfg(target_os = "android")]
mod retours_android;
mod save;
mod sfx;
mod shop;

use macroquad::experimental::coroutines::start_coroutine;
use macroquad::prelude::*;

use bouchon::campaign::{campaign, chapter_of, tutorial_levels, CHAPTER_STARTS};
use bouchon::defi;
use bouchon::gen::{endless_params, endless_seed, generate};
use bouchon::logic::{Dir, GarageDef, Kind, LevelDef, VehicleDef};
use bouchon::skill::Skill;

use gfx::*;
use i18n::{fill, tr, Lang, T};
use play::{Play, PlayAction, PlayKind};
use bouchon::music::Scene;
use save::SaveData;
use sfx::{Audio, Music, Sfx};

pub struct Ctx {
    pub fonts: Fonts,
    pub audio: Audio,
    pub music: Music,
    pub save: SaveData,
    pub lang: Lang,
    /// Campagnes, une par difficulté (index de `Skill`).
    pub campaigns: Vec<Vec<LevelDef>>,
    /// Message court affiché dans le menu, et sa durée restante.
    pub toast: Option<(String, f32)>,
    /// Dernier défi généré (son numéro et son niveau) : « Recommencer » ne le regénère pas.
    pub defi_cache: Option<(u32, LevelDef)>,
    /// La dernière partie jouée depuis le lancement, décrite pour « Donner mon avis » (v1.1).
    pub derniere_partie: Option<String>,
}

impl Ctx {
    pub fn skill(&self) -> Skill {
        Skill::from_index(self.save.sk())
    }

    pub fn campaign(&self) -> &Vec<LevelDef> {
        &self.campaigns[self.save.sk()]
    }
}

enum Screen {
    Menu { t: f32 },
    Levels { page: usize },
    Langs,
    Shop(shop::ShopState),
    Play(Box<Play>),
    /// Le défi du jour : la carte du jour et le calendrier (v0.7).
    Defi(defi_ui::DefiState),
    /// Préparation du défi n° `day` : une image s'affiche, puis le niveau se génère.
    DefiPrep { day: u32, shown: bool },
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Bouchon !".to_owned(),
        window_width: 450,
        window_height: 800,
        high_dpi: true,
        #[cfg(target_os = "android")]
        sample_count: android_sample_count(),
        #[cfg(not(target_os = "android"))]
        sample_count: 4,
        window_resizable: true,
        ..Default::default()
    }
}

/// Android : l'anticrénelage (MSAA) si le GPU le permet, sinon rien.
///
/// miniquad passe `sample_count` tel quel à `EGL_SAMPLES`, qui est un minimum : avec 1, seules les
/// configurations multi-échantillonnées conviennent, et s'il n'y en a aucune, miniquad s'arrête au
/// démarrage (`assertion failed: cfg_count > 0` dans egl.rs ; c'est le cas de l'émulateur en rendu
/// logiciel). Avec 0, tout convient, mais les bords ne sont plus lissés. On interroge donc EGL avec les
/// critères de miniquad avant qu'il ne choisisse.
#[cfg(target_os = "android")]
fn android_sample_count() -> i32 {
    use macroquad::miniquad::native::egl::*;
    let msaa = unsafe {
        match LibEgl::try_load() {
            Err(_) => false,
            Ok(egl) => {
                let display = (egl.eglGetDisplay)(std::ptr::null_mut());
                if display.is_null() || (egl.eglInitialize)(display, std::ptr::null_mut(), std::ptr::null_mut()) == 0 {
                    false
                } else {
                    #[rustfmt::skip]
                    let attributes = [
                        EGL_SURFACE_TYPE, EGL_WINDOW_BIT,
                        EGL_RED_SIZE, 8, EGL_GREEN_SIZE, 8, EGL_BLUE_SIZE, 8, EGL_ALPHA_SIZE, 0,
                        EGL_DEPTH_SIZE, 16, EGL_STENCIL_SIZE, 0,
                        EGL_SAMPLES, 1,
                        EGL_NONE,
                    ];
                    // Sans tableau de sortie, EGL renvoie seulement le nombre de configurations qui conviennent.
                    let mut count: EGLint = 0;
                    (egl.eglChooseConfig)(display, attributes.as_ptr() as _, std::ptr::null_mut(), 0, &mut count) != 0 && count > 0
                }
            }
        }
    };
    let message = std::ffi::CString::new(format!("bouchon : MSAA {}", if msaa { "disponible" } else { "indisponible, rendu sans anticrénelage" })).unwrap();
    unsafe { macroquad::miniquad::native::android::console_info(message.as_ptr()) };
    if msaa {
        1
    } else {
        0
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

fn start_campaign(ctx: &mut Ctx, i: usize, fails: u32) -> Screen {
    let i = i.min(ctx.campaign().len().saturating_sub(1));
    let level = ctx.campaign()[i].clone();
    let skill = ctx.skill();
    Screen::Play(Box::new(Play::new(level, PlayKind::Campaign(i), skill, fails, ctx)))
}

/// Écran `k` du tutoriel ; après le dernier (ou si `k` dépasse), le tutoriel est vu et l'on revient au menu.
fn start_tutorial(ctx: &mut Ctx, k: usize) -> Screen {
    match tutorial_levels().into_iter().nth(k) {
        Some(level) => {
            let skill = ctx.skill();
            Screen::Play(Box::new(Play::new(level, PlayKind::Tutorial(k), skill, 0, ctx)))
        }
        None => end_tutorial(ctx),
    }
}

/// Tutoriel fini ou passé : il ne se relance plus seul (bouton « ? » du menu).
fn end_tutorial(ctx: &mut Ctx) -> Screen {
    ctx.save.mark_seen(save::TUTORIAL);
    ctx.save.store();
    Screen::Menu { t: 0.0 }
}

/// Le défi n° `day`, joué en Difficile quelle que soit la difficulté choisie. Le niveau est généré une fois
/// (derrière l'image de préparation), puis gardé pour « Recommencer ».
fn start_defi(ctx: &mut Ctx, day: u32) -> Screen {
    let level = match &ctx.defi_cache {
        Some((d, level)) if *d == day => level.clone(),
        _ => {
            let level = defi::level(day);
            ctx.defi_cache = Some((day, level.clone()));
            level
        }
    };
    let fails = ctx.save.defi_fails(day);
    Screen::Play(Box::new(Play::new(level, PlayKind::Defi(day), Skill::Hard, fails, ctx)))
}

/// Ouvre le défi n° `day` : tout de suite si son niveau est déjà généré, sinon après l'image de préparation.
fn open_defi(ctx: &mut Ctx, day: u32) -> Screen {
    if ctx.defi_cache.as_ref().is_some_and(|(d, _)| *d == day) {
        start_defi(ctx, day)
    } else {
        Screen::DefiPrep { day, shown: false }
    }
}

fn start_endless(ctx: &mut Ctx, n: u32, fails: u32) -> Screen {
    let skill = ctx.skill();
    let level = generate(&endless_params(n, skill), endless_seed(n, skill));
    Screen::Play(Box::new(Play::new(level, PlayKind::Endless(n), skill, fails, ctx)))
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
    LevelDef { w: 6, h: 7, vehicles, garages, slots: 5, locked: 2, queue, tier: 1, ..Default::default() }
}

/// Langue au démarrage : celle choisie par le joueur, sinon celle du système, sinon le français.
fn initial_lang(save: &SaveData) -> Lang {
    Lang::from_code(&save.lang).or_else(|| save::system_locale().and_then(|l| Lang::from_code(&l))).unwrap_or(Lang::Fr)
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut font = load_ttf_font_from_bytes(include_bytes!("../assets/fonts/LilitaOne-Regular.ttf")).expect("police");
    font.set_filter(FilterMode::Linear);
    let mut save = SaveData::load();
    // Expert encore fermé (pas assez d'étoiles) : on repart en Difficile.
    if !save.skill_open(save.sk()) {
        save.skill = Skill::Hard.index() as u8;
    }
    cosmetics::apply(&save);
    // Les sons se chargent en tâche de fond : dans un navigateur, l'audio attend le premier geste. La
    // musique suit, à part : les bruitages ne l'attendent pas.
    let loader = start_coroutine(Audio::load());
    let music_loader = start_coroutine(Music::load());
    let lang = initial_lang(&save);
    let campaigns = Skill::ALL.iter().map(|&s| campaign(s)).collect();
    let mut ctx = Ctx { fonts: Fonts { main: font }, audio: Audio::silent(), music: Music::silent(), save, lang, campaigns, toast: None, defi_cache: None, derniere_partie: None };
    ctx.music.enabled = ctx.save.music;
    let mut audio_ready = false;
    let mut music_ready = false;
    rand::srand((get_time() * 1000.0) as u64);

    // Premier lancement : le tutoriel.
    let mut screen = if ctx.save.seen(save::TUTORIAL) { Screen::Menu { t: 0.0 } } else { start_tutorial(&mut ctx, 0) };
    // La page « Donner mon avis » était-elle ouverte à l'image d'avant ? (v1.1)
    let mut avis_avant = false;
    loop {
        if !audio_ready && loader.is_done() {
            if let Some(mut a) = loader.retrieve() {
                a.enabled = ctx.save.sound;
                ctx.audio = a;
            }
            audio_ready = true;
        }
        if !music_ready && music_loader.is_done() {
            if let Some(mut m) = music_loader.retrieve() {
                m.take_over(&mut ctx.music);
                ctx.music = m;
            }
            music_ready = true;
        }
        let (cam, view) = make_camera();
        set_camera(&cam);
        let mouse = cam.screen_to_world(Vec2::from(mouse_position()));
        let click = if is_mouse_button_pressed(MouseButton::Left) { Some(mouse) } else { None };
        clear_background(grass());
        // Le bouton Retour d'Android, ou Échap : voir `back_button`.
        let back = back_button::pressed();
        // « Donner mon avis » (v1.1) : tant que la page d'avis est ouverte par-dessus le jeu (web), le jeu est
        // en pause : ni toucher, ni touche, ni temps qui passe, et la musique se tait (le joueur peut parler).
        // Une image de plus après la fermeture : l'Échap qui ferme la page ne revient pas en Retour dans le jeu.
        // Sous Android, l'onglet de la page met l'activité en pause, comme un appel entrant.
        let avis = retours::ouvert();
        let en_pause = avis || avis_avant;
        avis_avant = avis;
        let (click, back) = if en_pause { (None, false) } else { (click, back) };

        let mut next: Option<Screen> = None;
        match &mut screen {
            Screen::Menu { t } => {
                if !en_pause {
                    *t += get_frame_time();
                }
                next = menu(&mut ctx, *t, view, mouse, click);
                if back && next.is_none() {
                    back_button::leave_app();
                }
            }
            Screen::Levels { page } => {
                next = levels(&mut ctx, page, view, mouse, click);
                if back && next.is_none() {
                    ctx.audio.play(Sfx::Click);
                    next = Some(Screen::Menu { t: 0.0 });
                }
            }
            Screen::Langs => {
                next = langs(&mut ctx, view, mouse, click);
                if back && next.is_none() {
                    ctx.audio.play(Sfx::Click);
                    next = Some(Screen::Menu { t: 0.0 });
                }
            }
            Screen::Shop(s) => {
                if shop::shop(&mut ctx, s, view, mouse, click) || (back && shop::back(&mut ctx, s)) {
                    next = Some(Screen::Menu { t: 0.0 });
                }
            }
            Screen::Defi(s) => {
                next = match defi_ui::screen(&mut ctx, s, view, mouse, click) {
                    Some(defi_ui::DefiNav::Back) => Some(Screen::Menu { t: 0.0 }),
                    Some(defi_ui::DefiNav::Play(day)) => Some(open_defi(&mut ctx, day)),
                    None if back && defi_ui::back(&mut ctx, s) => Some(Screen::Menu { t: 0.0 }),
                    None => None,
                };
            }
            Screen::DefiPrep { day, shown } => {
                // Une image d'abord (la génération peut prendre une fraction de seconde sur un téléphone).
                play::draw_backdrop(view);
                let t = tr(ctx.lang, T::DefiPreparing);
                text_c_outline(&ctx.fonts.main, t, V_W * 0.5, V_H * 0.5, fit_size(&ctx.fonts.main, t, 44.0, 600.0), WHITE, INK);
                if *shown {
                    let day = *day;
                    next = Some(start_defi(&mut ctx, day));
                } else {
                    *shown = true;
                }
            }
            Screen::Play(p) => {
                let input = play::PlayInput { pos: mouse, pressed: click.is_some(), released: is_mouse_button_released(MouseButton::Left), down: is_mouse_button_down(MouseButton::Left) };
                let mut action = if en_pause { PlayAction::None } else { p.update(&mut ctx, input) };
                if back && action == PlayAction::None {
                    action = p.back(&mut ctx);
                }
                p.draw(&ctx, view, mouse);
                match action {
                    PlayAction::None => {}
                    PlayAction::Home | PlayAction::Skip if p.in_tutorial() => {
                        next = Some(end_tutorial(&mut ctx));
                    }
                    PlayAction::Home | PlayAction::Skip => {
                        ctx.save.store();
                        next = Some(match p.kind {
                            PlayKind::Defi(day) => Screen::Defi(defi_ui::DefiState::new(&ctx, Some(day))),
                            _ => Screen::Menu { t: 0.0 },
                        });
                    }
                    PlayAction::Retry => {
                        let fails = p.fails;
                        next = Some(match p.kind {
                            PlayKind::Campaign(i) => start_campaign(&mut ctx, i, fails),
                            PlayKind::Endless(n) => start_endless(&mut ctx, n, fails),
                            PlayKind::Tutorial(k) => start_tutorial(&mut ctx, k),
                            PlayKind::Defi(day) => start_defi(&mut ctx, day),
                        });
                    }
                    PlayAction::Next => {
                        next = Some(match p.kind {
                            PlayKind::Campaign(i) => {
                                if i + 1 < ctx.campaign().len() {
                                    start_campaign(&mut ctx, i + 1, 0)
                                } else {
                                    let n = ctx.save.endless();
                                    start_endless(&mut ctx, n, 0)
                                }
                            }
                            PlayKind::Endless(_) => {
                                let n = ctx.save.endless();
                                start_endless(&mut ctx, n, 0)
                            }
                            PlayKind::Tutorial(k) => start_tutorial(&mut ctx, k + 1),
                            PlayKind::Defi(day) => Screen::Defi(defi_ui::DefiState::new(&ctx, Some(day))),
                        });
                    }
                }
            }
        }
        if let Some(s) = next {
            // La partie qu'on quitte devient « la dernière partie » de l'avis.
            if let Screen::Play(p) = &screen {
                ctx.derniere_partie = Some(partie_avis(&ctx, p));
            }
            screen = s;
        }
        let scene = match &screen {
            Screen::Play(p) => p.music_scene(),
            _ => Scene { menu: true, ..Default::default() },
        };
        // Pendant l'avis, la musique s'efface (sans toucher au réglage du joueur), puis revient.
        let musique = ctx.music.enabled;
        ctx.music.enabled = musique && !en_pause;
        ctx.music.update(get_frame_time(), scene);
        ctx.music.enabled = musique;
        next_frame().await
    }
}

// ---------------------------------------------------------------------------------------------------
// Menu principal
// ---------------------------------------------------------------------------------------------------

fn skill_names(lang: Lang) -> [&'static str; Skill::COUNT] {
    [tr(lang, T::Easy), tr(lang, T::Normal), tr(lang, T::Hard), tr(lang, T::Expert)]
}

fn pressed_on(r: Rect, mouse: Vec2) -> bool {
    r.contains(mouse) && is_mouse_button_down(MouseButton::Left)
}

fn big_button(font: &Font, r: Rect, color: Color, title: &str, subtitle: &str, mouse: Vec2) {
    let pressed = pressed_on(r, mouse);
    button_face(r, color, pressed, 30.0);
    let dy = button_content_dy(pressed);
    let tsize = fit_size(font, title, 42.0, r.w - 40.0);
    if subtitle.is_empty() {
        text_c_outline(font, title, r.x + r.w * 0.5, r.y + r.h * 0.5 + dy, fit_size(font, title, 44.0, r.w - 40.0), WHITE, shade(color, 0.5));
    } else {
        text_c_outline(font, title, r.x + r.w * 0.5, r.y + r.h * 0.5 - 16.0 + dy, tsize, WHITE, shade(color, 0.5));
        text_c(font, subtitle, r.x + r.w * 0.5, r.y + r.h * 0.5 + 24.0 + dy, fit_size(font, subtitle, 24.0, r.w - 40.0), Color::new(1.0, 1.0, 1.0, 0.92));
    }
}

const SKILL_COLORS: [Color; Skill::COUNT] = [rgb(76, 190, 100), rgb(90, 150, 240), rgb(232, 90, 70), rgb(142, 68, 173)];

fn menu(ctx: &mut Ctx, t: f32, view: Rect, mouse: Vec2, click: Option<Vec2>) -> Option<Screen> {
    let font = &ctx.fonts.main;
    let lang = ctx.lang;
    play::draw_backdrop(view);
    // Défilé de voitures sur une route
    let road_y = 470.0;
    draw_rectangle(view.x, road_y - 52.0, view.w, 104.0, asphalt());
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
        let py = 340.0 + (k / 18) as f32 * 22.0 + ((t * 6.0 + k as f32).sin() * 1.5);
        draw_person(vec2(px, py), palette(c), 1.1);
    }
    // Titre
    let wob = (t * 2.2).sin() * 6.0;
    text_c_outline(font, "Bouchon !", V_W * 0.5, 180.0 + wob, 118.0, rgb(255, 214, 64), rgb(120, 40, 30));
    let tag = tr(lang, T::Tagline);
    text_c(font, tag, V_W * 0.5, 275.0, fit_size(font, tag, 30.0, 640.0), INK);

    // Difficulté
    let names = skill_names(lang);
    let ns = Skill::COUNT;
    let (seg_w, seg_gap) = (150.0, 10.0);
    let x0 = V_W * 0.5 - (ns as f32 * seg_w + (ns - 1) as f32 * seg_gap) * 0.5;
    let seg: Vec<Rect> = (0..ns).map(|i| Rect::new(x0 + i as f32 * (seg_w + seg_gap), 566.0, seg_w, 70.0)).collect();
    let cur = ctx.save.sk();
    text_c(font, tr(lang, T::Difficulty), V_W * 0.5, 545.0, 22.0, Color::new(0.1, 0.2, 0.1, 0.7));
    for i in 0..ns {
        let r = seg[i];
        let sel = i == cur;
        if !ctx.save.skill_open(i) {
            // Fermé : cadenas et étoiles gagnées / seuil.
            button_face(r, rgb(210, 212, 220), false, 22.0);
            icon_lock(vec2(r.x + 30.0, r.y + r.h * 0.5 - 4.0), 30.0, WHITE, 4.0);
            let t = format!("{}/{}", ctx.save.stars_earned.min(save::EXPERT_STARS), save::EXPERT_STARS);
            text_c_outline(font, &t, r.x + r.w * 0.5 + 18.0, r.y + r.h * 0.5 - 4.0, fit_size(font, &t, 24.0, r.w - 64.0), WHITE, rgb(140, 144, 160));
            continue;
        }
        let col = if sel { SKILL_COLORS[i] } else { rgb(244, 244, 248) };
        let pressed = pressed_on(r, mouse);
        button_face(r, col, pressed || sel, 22.0);
        let dy = button_content_dy(pressed || sel);
        let size = fit_size(font, names[i], 28.0, r.w - 20.0);
        if sel {
            text_c_outline(font, names[i], r.x + r.w * 0.5, r.y + r.h * 0.5 + dy, size, WHITE, shade(col, 0.5));
        } else {
            text_c(font, names[i], r.x + r.w * 0.5, r.y + r.h * 0.5 + dy, size, shade(INK, 1.3));
        }
    }

    let camp = ctx.campaign();
    let n_levels = camp.len();
    let next = ctx.save.next_level(n_levels);
    let all_done = next.is_none();
    let next_level = next.unwrap_or(n_levels.saturating_sub(1));
    let play_r = Rect::new(150.0, 676.0, 420.0, 110.0);
    // La ligne de l'infini est coupée en deux : l'infini et le défi du jour (v0.7).
    let endless_r = Rect::new(150.0, 808.0, 205.0, 110.0);
    let defi_r = Rect::new(365.0, 808.0, 205.0, 110.0);
    let levels_r = Rect::new(150.0, 940.0, 205.0, 86.0);
    let shop_r = Rect::new(365.0, 940.0, 205.0, 86.0);
    let sub = if all_done { tr(lang, T::CampaignDone).to_string() } else { fill(tr(lang, T::LevelN), &[&(next_level + 1).to_string()]) };
    big_button(font, play_r, rgb(76, 190, 100), tr(lang, T::Play), &sub, mouse);
    let esub = fill(tr(lang, T::LevelN), &[&ctx.save.endless().to_string()]);
    big_button(font, endless_r, rgb(90, 150, 240), tr(lang, T::Endless), &esub, mouse);
    // Le défi du jour : son état, ou ce qui l'ouvre (des victoires).
    let today = defi_ui::today_number();
    if ctx.save.defi_open() {
        let d = ctx.save.defi_day(today);
        match d.filter(|d| d.won()) {
            Some(d) => {
                big_button(font, defi_r, rgb(38, 166, 146), tr(lang, T::DefiTitle), " ", mouse);
                let dy = button_content_dy(pressed_on(defi_r, mouse));
                for i in 0..3u8 {
                    icon_star(vec2(defi_r.x + defi_r.w * 0.5 + (i as f32 - 1.0) * 30.0, defi_r.y + defi_r.h * 0.5 + 24.0 + dy), 12.0, if i < d.stars { rgb(255, 214, 64) } else { Color::new(1.0, 1.0, 1.0, 0.45) });
                }
            }
            None => big_button(font, defi_r, rgb(38, 166, 146), tr(lang, T::DefiTitle), &defi_ui::status_text(lang, d), mouse),
        }
    } else {
        button_face(defi_r, rgb(210, 212, 220), false, 30.0);
        icon_lock(vec2(defi_r.x + 30.0, defi_r.y + 34.0), 30.0, WHITE, 4.0);
        let t = tr(lang, T::DefiTitle);
        text_c_outline(font, t, defi_r.x + defi_r.w * 0.5 + 14.0, defi_r.y + 38.0, fit_size(font, t, 30.0, defi_r.w - 70.0), WHITE, rgb(140, 144, 160));
        let t = fill(tr(lang, T::AfterWins), &[&defi::DEFI_WINS.to_string()]);
        text_c(font, &t, defi_r.x + defi_r.w * 0.5, defi_r.y + 80.0, fit_size(font, &t, 22.0, defi_r.w - 24.0), WHITE);
    }
    big_button(font, levels_r, rgb(250, 170, 50), tr(lang, T::Levels), "", mouse);
    big_button(font, shop_r, rgb(236, 90, 120), tr(lang, T::Shop), "", mouse);
    shop::wallet_chip(ctx, V_W - 18.0, 44.0);
    // Revoir le tutoriel.
    let help_r = help_rect();
    play::round_button(help_r, rgb(255, 255, 255), pressed_on(help_r, mouse));
    text_c(font, "?", help_r.x + help_r.w * 0.5, help_r.y + help_r.h * 0.5 - 4.0 + button_content_dy(pressed_on(help_r, mouse)), 44.0, INK);
    // Message court (par ex. : Expert fermé)
    if let Some((t, life)) = &mut ctx.toast {
        *life -= get_frame_time();
        let a = (*life * 3.0).clamp(0.0, 1.0);
        let w = text_size(font, t, 22.0).x.min(640.0) + 36.0;
        rrect(V_W * 0.5 - w * 0.5, 640.0, w, 34.0, 17.0, Color::new(0.1, 0.12, 0.22, 0.86 * a));
        text_c(font, t, V_W * 0.5, 657.0, fit_size(font, t, 22.0, 640.0), alpha(WHITE, a));
    }
    if ctx.toast.as_ref().is_some_and(|(_, l)| *l <= 0.0) {
        ctx.toast = None;
    }

    // Réglages, sur deux rangées : son, musique, vibrations ; formes, vitesse, langue.
    let bw = 196.0;
    let x0 = V_W * 0.5 - (3.0 * bw + 20.0) * 0.5;
    let col = |i: f32| x0 + i * (bw + 10.0);
    let snd_r = Rect::new(col(0.0), 1052.0, bw, 74.0);
    let mus_r = Rect::new(col(1.0), 1052.0, bw, 74.0);
    let vib_r = Rect::new(col(2.0), 1052.0, bw, 74.0);
    let sym_r = Rect::new(col(0.0), 1136.0, bw, 74.0);
    let fast_r = Rect::new(col(1.0), 1136.0, bw, 74.0);
    let lang_r = Rect::new(col(2.0), 1136.0, bw, 74.0);
    for (k, r) in [snd_r, sym_r, fast_r, lang_r, vib_r, mus_r].into_iter().enumerate() {
        let on = match k {
            0 => ctx.save.sound,
            1 => ctx.save.symbols,
            2 => ctx.save.fast,
            4 => !ctx.save.no_vibrate,
            5 => ctx.save.music,
            _ => true,
        };
        let pressed = pressed_on(r, mouse);
        button_face(r, if on { rgb(255, 255, 255) } else { rgb(200, 204, 214) }, pressed, 22.0);
        let dy = button_content_dy(pressed);
        let ic = vec2(r.x + 38.0, r.y + r.h * 0.5 + dy);
        let label = match k {
            0 => {
                icon_sound(ic, 40.0, INK, on);
                tr(lang, T::Sound)
            }
            1 => {
                play::symbol(ic + vec2(-9.0, 0.0), 8.0, 1, INK, 0.0);
                play::symbol(ic + vec2(11.0, 0.0), 8.0, 4, INK, 0.0);
                tr(lang, T::Shapes)
            }
            2 => {
                for dx in [-7.0, 5.0] {
                    draw_triangle(ic + vec2(dx - 6.0, -11.0), ic + vec2(dx - 6.0, 11.0), ic + vec2(dx + 8.0, 0.0), INK);
                }
                tr(lang, T::Fast)
            }
            4 => {
                // Téléphone qui vibre
                rrect(ic.x - 8.0, ic.y - 14.0, 16.0, 28.0, 4.0, INK);
                rrect(ic.x - 5.0, ic.y - 10.0, 10.0, 18.0, 2.0, WHITE);
                if on {
                    for sx in [-1.0f32, 1.0] {
                        draw_line(ic.x + sx * 13.0, ic.y - 7.0, ic.x + sx * 13.0, ic.y + 7.0, 2.5, INK);
                        draw_line(ic.x + sx * 18.0, ic.y - 4.0, ic.x + sx * 18.0, ic.y + 4.0, 2.5, INK);
                    }
                }
                tr(lang, T::Vibrations)
            }
            5 => {
                icon_music(ic, 40.0, INK, on);
                tr(lang, T::Music)
            }
            _ => {
                draw_circle_lines(ic.x, ic.y, 15.0, 3.0, INK);
                draw_line(ic.x - 15.0, ic.y, ic.x + 15.0, ic.y, 2.5, INK);
                draw_line(ic.x, ic.y - 15.0, ic.x, ic.y + 15.0, 2.5, INK);
                lang.name()
            }
        };
        text_c(font, label, r.x + 34.0 + (r.w - 34.0) * 0.5 + 8.0, r.y + r.h * 0.5 + dy, fit_size(font, label, 25.0, r.w - 84.0), INK);
    }
    // « Donner mon avis » (v1.1, module Retours) : discret, sous les réglages ; jamais sur l'aire de jeu.
    let avis_r = avis_rect(font, lang);
    let avis_pressed = pressed_on(avis_r, mouse);
    button_face(avis_r, rgb(255, 255, 255), avis_pressed, 21.0);
    let dy = button_content_dy(avis_pressed);
    icon_bubble(vec2(avis_r.x + 34.0, avis_r.y + avis_r.h * 0.5 + dy), INK);
    let label = tr(lang, T::Feedback);
    text_c(font, label, avis_r.x + 58.0 + (avis_r.w - 76.0) * 0.5, avis_r.y + avis_r.h * 0.5 + dy, fit_size(font, label, 22.0, avis_r.w - 76.0), INK);
    // La version, à droite du bouton.
    text_c(font, concat!("v", env!("CARGO_PKG_VERSION")), (avis_r.x + avis_r.w + V_W) * 0.5, avis_r.y + avis_r.h * 0.5 - 4.0, 18.0, Color::new(0.1, 0.2, 0.1, 0.5));

    if is_key_pressed(KeyCode::D) {
        let level = demo_level();
        if level.validate().is_ok() {
            let skill = ctx.skill();
            return Some(Screen::Play(Box::new(Play::new(level, PlayKind::Endless(0), skill, 0, ctx))));
        }
    }
    let m = click?;
    for (i, r) in seg.iter().enumerate() {
        if r.contains(m) && i != ctx.save.sk() {
            if !ctx.save.skill_open(i) {
                ctx.audio.play(Sfx::NoSlot);
                ctx.toast = Some((fill(tr(lang, T::ExpertNeedStars), &[&save::EXPERT_STARS.to_string()]), 3.0));
                continue;
            }
            ctx.save.skill = i as u8;
            ctx.save.store();
            ctx.audio.play(Sfx::Click);
        }
    }
    if help_rect().contains(m) {
        ctx.audio.play(Sfx::Click);
        return Some(start_tutorial(ctx, 0));
    }
    if avis_r.contains(m) {
        ctx.audio.play(Sfx::Click);
        ouvrir_avis(ctx);
        return None;
    }
    if play_r.contains(m) {
        ctx.audio.play(Sfx::Click);
        if all_done {
            let n = ctx.save.endless();
            return Some(start_endless(ctx, n, 0));
        }
        return Some(start_campaign(ctx, next_level, 0));
    }
    if endless_r.contains(m) {
        ctx.audio.play(Sfx::Click);
        let n = ctx.save.endless();
        return Some(start_endless(ctx, n, 0));
    }
    if defi_r.contains(m) {
        if !ctx.save.defi_open() {
            ctx.audio.play(Sfx::NoSlot);
            ctx.toast = Some((fill(tr(lang, T::AfterWins), &[&defi::DEFI_WINS.to_string()]), 3.0));
            return None;
        }
        ctx.audio.play(Sfx::Click);
        return Some(Screen::Defi(defi_ui::DefiState::new(ctx, None)));
    }
    if levels_r.contains(m) {
        ctx.audio.play(Sfx::Click);
        return Some(Screen::Levels { page: chapter_of(next_level) });
    }
    if shop_r.contains(m) {
        ctx.audio.play(Sfx::Click);
        return Some(Screen::Shop(shop::ShopState::default()));
    }
    if snd_r.contains(m) {
        ctx.save.sound = !ctx.save.sound;
        ctx.audio.enabled = ctx.save.sound;
        ctx.audio.play(Sfx::Click);
        ctx.save.store();
    }
    if mus_r.contains(m) {
        ctx.save.music = !ctx.save.music;
        ctx.music.enabled = ctx.save.music;
        ctx.audio.play(Sfx::Click);
        ctx.save.store();
    }
    if sym_r.contains(m) {
        ctx.save.symbols = !ctx.save.symbols;
        ctx.audio.play(Sfx::Click);
        ctx.save.store();
    }
    if vib_r.contains(m) {
        ctx.save.no_vibrate = !ctx.save.no_vibrate;
        ctx.audio.play(Sfx::Click);
        ctx.save.buzz(30);
        ctx.save.store();
    }
    if fast_r.contains(m) {
        ctx.save.fast = !ctx.save.fast;
        ctx.audio.play(Sfx::Click);
        ctx.save.store();
    }
    if lang_r.contains(m) {
        ctx.audio.play(Sfx::Click);
        return Some(Screen::Langs);
    }
    None
}

/// Bouton « ? » du menu : le tutoriel.
fn help_rect() -> Rect {
    Rect::new(18.0, 16.0, 56.0, 56.0)
}

// ---------------------------------------------------------------------------------------------------
// « Donner mon avis » (v1.1, module Retours : `~/Projets/retours/integration/`)
// ---------------------------------------------------------------------------------------------------

/// Le bouton « Donner mon avis », sous les réglages du menu.
fn avis_rect(font: &Font, lang: Lang) -> Rect {
    let w = (text_size(font, tr(lang, T::Feedback), 22.0).x + 96.0).clamp(250.0, 420.0);
    Rect::new(V_W * 0.5 - w * 0.5, 1226.0, w, 44.0)
}

/// Une bulle de dialogue, l'icône du bouton.
fn icon_bubble(c: Vec2, col: Color) {
    rrect(c.x - 15.0, c.y - 12.0, 30.0, 21.0, 7.0, col);
    draw_triangle(vec2(c.x - 10.0, c.y + 7.0), vec2(c.x - 2.0, c.y + 7.0), vec2(c.x - 12.0, c.y + 15.0), col);
    for dx in [-7.0, 0.0, 7.0] {
        draw_circle(c.x + dx, c.y - 1.5, 2.2, WHITE);
    }
}

/// Ouvre la page d'avis : sur le web, un calque par-dessus le jeu (avec l'image du jeu) ; sous Android, un
/// onglet Chrome partiel qui monte du bas ; sur ordinateur, le navigateur. Rien ne tourne avant ce clic
/// (le démarrage reste celui de la v0.9, à cause du Samsung A16).
fn ouvrir_avis(ctx: &Ctx) {
    let contexte = contexte_avis(ctx);
    let avis = retours::Avis {
        app: "bouchon",
        nom: "Bouchon !",
        version: env!("CARGO_PKG_VERSION"),
        commit: env!("RETOURS_COMMIT"),
        plateforme: retours::plateforme(),
        contexte: &contexte,
        langue: langue_avis(ctx.lang),
        couleur: "4CBE64",
    };
    #[cfg(target_arch = "wasm32")]
    retours::ouvrir_calque(&avis);
    #[cfg(target_os = "android")]
    retours_android::ouvrir(&retours::lien(&avis));
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    retours::ouvrir_navigateur(&retours::lien(&avis));
}

/// La langue de la page : celle du jeu si la page l'a (français, castillan, anglais), sinon celle du téléphone.
fn langue_avis(lang: Lang) -> &'static str {
    match lang {
        Lang::Fr => "fr",
        Lang::Es => "es",
        Lang::En => "en",
        _ => "",
    }
}

/// Ce qui part avec l'avis : l'écran, la dernière partie, puis la progression. En français : c'est lu par
/// Guillaume et par les agents qui reçoivent l'avis, pas par le joueur.
fn contexte_avis(ctx: &Ctx) -> String {
    let mut s = String::from("menu · ");
    match &ctx.derniere_partie {
        Some(p) => s.push_str(&format!("dernière partie : {p}")),
        None => s.push_str("aucune partie depuis le lancement"),
    }
    let n = ctx.campaign().len();
    let camp = match ctx.save.next_level(n) {
        Some(i) => format!("campagne au niveau {}/{n} (chapitre {})", i + 1, chapter_of(i) + 1),
        None => format!("campagne finie ({n} niveaux)"),
    };
    s.push_str(&format!(
        "\ndifficulté {} · {camp} · infini au niveau {} · {} étoile(s) · langue {}",
        skill_names(Lang::Fr)[ctx.save.sk()],
        ctx.save.endless(),
        ctx.save.stars_earned,
        ctx.lang.code()
    ));
    if ctx.save.defi_open() {
        let today = defi_ui::today_number();
        let etat = match ctx.save.defi_day(today) {
            Some(d) if d.won() => format!("gagné, {} étoile(s)", d.stars),
            Some(_) => "commencé".to_string(),
            None => "pas joué".to_string(),
        };
        s.push_str(&format!(" · défi du jour n° {today} : {etat}"));
    }
    s
}

/// Une partie qu'on quitte, décrite pour l'avis : le mode, le niveau, la difficulté, comment elle a fini.
fn partie_avis(ctx: &Ctx, p: &Play) -> String {
    let skill = if p.is_defi() { Skill::Hard } else { ctx.skill() };
    let mode = match p.kind {
        PlayKind::Campaign(i) => format!("campagne, chapitre {}, niveau {}", chapter_of(i) + 1, i + 1),
        PlayKind::Endless(n) => format!("infini, niveau {n}"),
        PlayKind::Tutorial(k) => format!("tutoriel, écran {}", k + 1),
        PlayKind::Defi(day) => format!("défi du jour n° {day}"),
    };
    format!("{mode} ({}) · {} · {} échec(s) avant cet essai", skill_names(Lang::Fr)[skill.index()], p.issue_avis(), p.fails)
}

// ---------------------------------------------------------------------------------------------------
// Choix de la langue
// ---------------------------------------------------------------------------------------------------

fn langs(ctx: &mut Ctx, view: Rect, mouse: Vec2, click: Option<Vec2>) -> Option<Screen> {
    let font = &ctx.fonts.main;
    play::draw_backdrop(view);
    text_c_outline(font, tr(ctx.lang, T::Language), V_W * 0.5, 120.0, 56.0, WHITE, INK);
    let mut chosen = None;
    for (i, l) in Lang::ALL.iter().enumerate() {
        let r = Rect::new(150.0, 230.0 + i as f32 * 128.0, 420.0, 100.0);
        let sel = *l == ctx.lang;
        let col = if sel { rgb(76, 190, 100) } else { rgb(90, 150, 240) };
        big_button(font, r, col, l.name(), "", mouse);
        if sel {
            icon_star(vec2(r.x + 40.0, r.y + r.h * 0.5 - 7.0), 18.0, rgb(255, 214, 64));
        }
        if let Some(m) = click {
            if r.contains(m) {
                chosen = Some(*l);
            }
        }
    }
    let back = Rect::new(150.0, 1040.0, 420.0, 86.0);
    big_button(font, back, rgb(150, 160, 190), tr(ctx.lang, T::Back), "", mouse);
    if let Some(l) = chosen {
        ctx.lang = l;
        ctx.save.lang = l.code().to_string();
        ctx.save.store();
        ctx.audio.play(Sfx::Click);
        return Some(Screen::Menu { t: 0.0 });
    }
    if back.contains(click?) {
        ctx.audio.play(Sfx::Click);
        return Some(Screen::Menu { t: 0.0 });
    }
    None
}

// ---------------------------------------------------------------------------------------------------
// Choix du niveau
// ---------------------------------------------------------------------------------------------------

/// Une page par chapitre (40, 20 et 20 niveaux) ; la plus remplie fixe la hauteur du cadre.
const LEVELS_PER_PAGE: usize = 40;
const LEVEL_COLS: usize = 5;
const LEVELS_TOP: f32 = 150.0;
/// Bouton de niveau : largeur, hauteur, écart.
const LEVEL_BTN: (f32, f32, f32) = (112.0, 94.0, 16.0);

fn levels(ctx: &mut Ctx, page: &mut usize, view: Rect, mouse: Vec2, click: Option<Vec2>) -> Option<Screen> {
    let font = &ctx.fonts.main;
    let lang = ctx.lang;
    // Le cadre clair entoure la grille de la page la plus remplie (même hauteur sur toutes les pages).
    let (bw, bh, gap) = LEVEL_BTN;
    let rows = ctx.campaign().len().clamp(1, LEVELS_PER_PAGE).div_ceil(LEVEL_COLS);
    play::draw_backdrop_to(view, LEVELS_TOP + rows as f32 * (bh + gap) - gap + 22.0);
    text_c_outline(font, tr(lang, T::Levels), V_W * 0.5, 44.0, 52.0, WHITE, INK);
    let sk = ctx.save.sk();
    let skill_name = skill_names(lang)[sk];
    let w = text_size(font, skill_name, 22.0).x + 32.0;
    rrect(V_W * 0.5 - w * 0.5, 86.0, w, 32.0, 16.0, SKILL_COLORS[sk]);
    text_c(font, skill_name, V_W * 0.5, 102.0, 22.0, WHITE);
    let camp = ctx.campaign();
    let n = camp.len();
    let pages = (1..CHAPTER_STARTS.len()).filter(|&c| CHAPTER_STARTS[c - 1] < n).count().max(1);
    *page = (*page).min(pages - 1);
    let start = CHAPTER_STARTS[*page];
    let end = CHAPTER_STARTS[*page + 1].min(n);
    // Une page par chapitre : son numéro, et ce qui ouvre le chapitre s'il est fermé.
    if pages > 1 {
        let t = fill(tr(lang, T::ChapterN), &[&(*page + 1).to_string()]);
        text_c(font, &t, V_W * 0.5, 134.0, 22.0, shade(INK, 1.3));
        let locked = match *page {
            1 if !ctx.save.chapter2_open() => Some(fill(tr(lang, T::Chapter2Locked), &[&save::CHAPTER2_STARS.to_string(), &ctx.save.chapter1_stars().to_string()])),
            2 if !ctx.save.chapter3_open() => Some(fill(tr(lang, T::Chapter3Locked), &[&save::CHAPTER3_STARS.to_string(), &ctx.save.chapter2_stars().to_string()])),
            _ => None,
        };
        if let Some(t) = locked {
            let rows2 = (end - start).div_ceil(LEVEL_COLS) as f32;
            text_wrap_c(font, &t, V_W * 0.5, LEVELS_TOP + rows2 * (bh + gap) + 10.0, 24.0, 560.0, INK);
        }
    }
    let cols = LEVEL_COLS;
    let x0 = V_W * 0.5 - (cols as f32 * bw + (cols - 1) as f32 * gap) * 0.5;
    let y0 = LEVELS_TOP;
    let mut chosen = None;
    for k in 0..LEVELS_PER_PAGE {
        let i = start + k;
        if i >= end {
            break;
        }
        let r = Rect::new(x0 + (k % cols) as f32 * (bw + gap), y0 + (k / cols) as f32 * (bh + gap), bw, bh);
        let unlocked = ctx.save.level_open(i);
        let done = ctx.save.is_done(i);
        let tier = camp[i].tier;
        let col = if !unlocked {
            rgb(170, 176, 190)
        } else if done {
            rgb(76, 190, 100)
        } else if tier >= 1 {
            rgb(232, 90, 70)
        } else {
            rgb(90, 150, 240)
        };
        let pressed = unlocked && pressed_on(r, mouse);
        button_face(r, col, pressed, 22.0);
        let dy = button_content_dy(pressed);
        if unlocked {
            let ny = if done { -12.0 } else { -4.0 };
            text_c_outline(font, &format!("{}", i + 1), r.x + r.w * 0.5, r.y + r.h * 0.5 + dy + ny, 40.0, WHITE, shade(col, 0.5));
            if done {
                let n = ctx.save.level_stars(i);
                for k in 0..3u8 {
                    let c = vec2(r.x + r.w * 0.5 + (k as f32 - 1.0) * 24.0, r.y + r.h - 22.0 + dy);
                    icon_star(c, 10.0, if k < n { rgb(255, 214, 64) } else { Color::new(1.0, 1.0, 1.0, 0.35) });
                }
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
    let back = Rect::new(40.0, 1150.0, 240.0, 80.0);
    let prev = Rect::new(330.0, 1150.0, 150.0, 80.0);
    let nextp = Rect::new(500.0, 1150.0, 150.0, 80.0);
    big_button(font, back, rgb(150, 160, 190), tr(lang, T::Back), "", mouse);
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
