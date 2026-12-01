//! Écran de la boutique : cosmétiques par catégorie, et bonus contre des étoiles.

use macroquad::prelude::*;

use crate::cosmetics::{self, Cat, Item, BOOSTER_PRICE, CATS};
use crate::gfx::*;
use crate::i18n::{fill, tr, T};
use crate::play::{self, draw_booster_face, BOOSTER_COLORS};
use crate::save::{BOOSTERS, BOOSTER_UNLOCK, MAX_BOOSTER};
use crate::sfx::Sfx;
use crate::Ctx;

/// Ce qu'on a touché dans un onglet : un article, ou un bonus.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    Item(usize),
    Booster(usize),
}

#[derive(Default)]
pub struct ShopState {
    tab: usize,
    sel: Option<Pick>,
    toast: Option<(String, f32)>,
    t: f32,
}

const TABS: usize = 5;
const CARD: (f32, f32, f32) = (316.0, 226.0, 16.0);
const GRID_TOP: f32 = 178.0;

fn tab_rect(i: usize) -> Rect {
    let (w, gap) = (128.0, 8.0);
    let x0 = V_W * 0.5 - (TABS as f32 * w + (TABS - 1) as f32 * gap) * 0.5;
    Rect::new(x0 + i as f32 * (w + gap), 104.0, w, 58.0)
}

fn card_rect(k: usize) -> Rect {
    let (w, h, gap) = CARD;
    let x0 = V_W * 0.5 - (2.0 * w + gap) * 0.5;
    Rect::new(x0 + (k % 2) as f32 * (w + gap), GRID_TOP + (k / 2) as f32 * (h + gap), w, h)
}

fn buy_rect() -> Rect {
    Rect::new(150.0, 926.0, 420.0, 84.0)
}

fn back_rect() -> Rect {
    Rect::new(40.0, 1150.0, 240.0, 80.0)
}

/// Indices (dans `ITEMS`) des articles d'une catégorie.
fn tab_items(cat: Cat) -> Vec<usize> {
    cosmetics::ITEMS.iter().enumerate().filter(|(_, i)| i.cat == cat).map(|(k, _)| k).collect()
}

/// Pastille « réserve d'étoiles ».
pub fn wallet_chip(ctx: &Ctx, right: f32, y: f32) {
    let font = &ctx.fonts.main;
    let t = ctx.save.star_wallet.to_string();
    let w = text_size(font, &t, 28.0).x + 64.0;
    let r = Rect::new(right - w, y - 24.0, w, 48.0);
    rrect(r.x, r.y + 3.0, r.w, r.h, 24.0, Color::new(0.0, 0.0, 0.1, 0.18));
    rrect(r.x, r.y, r.w, r.h, 24.0, WHITE);
    icon_star(vec2(r.x + 26.0, y), 15.0, rgb(255, 200, 40));
    text_c(font, &t, r.x + 44.0 + (w - 56.0) * 0.5, y, 28.0, INK);
}

/// Le bouton Retour d'Android, ou Échap (v0.9) : il retire d'abord l'article choisi ; sinon, il renvoie `true`
/// pour revenir au menu, comme le bouton Retour de la boutique.
pub fn back(ctx: &mut Ctx, s: &mut ShopState) -> bool {
    ctx.audio.play(Sfx::Click);
    if s.sel.take().is_some() {
        return false;
    }
    ctx.save.store();
    true
}

/// Renvoie `true` pour revenir au menu.
pub fn shop(ctx: &mut Ctx, s: &mut ShopState, view: Rect, mouse: Vec2, click: Option<Vec2>) -> bool {
    let dt = get_frame_time();
    s.t += dt;
    if let Some((_, t)) = &mut s.toast {
        *t -= dt;
        if *t <= 0.0 {
            s.toast = None;
        }
    }
    draw(ctx, s, view, mouse);
    let Some(m) = click else { return false };
    if back_rect().contains(m) {
        ctx.audio.play(Sfx::Click);
        ctx.save.store();
        return true;
    }
    for i in 0..TABS {
        if tab_rect(i).contains(m) && i != s.tab {
            ctx.audio.play(Sfx::Click);
            s.tab = i;
            s.sel = None;
        }
    }
    // Achat de l'article choisi
    if let Some(p) = s.sel {
        if buy_rect().contains(m) {
            buy(ctx, s, p);
            return false;
        }
    }
    let picks: Vec<Pick> = if s.tab < CATS.len() { tab_items(CATS[s.tab]).into_iter().map(Pick::Item).collect() } else { (0..BOOSTERS).map(Pick::Booster).collect() };
    for (k, &p) in picks.iter().enumerate() {
        if card_rect(k).contains(m) {
            touch(ctx, s, p);
        }
    }
    false
}

fn toast(s: &mut ShopState, text: String) {
    s.toast = Some((text, 2.6));
}

/// Toucher une carte : choisir un article déjà acheté, sinon le sélectionner pour l'achat.
fn touch(ctx: &mut Ctx, s: &mut ShopState, p: Pick) {
    match p {
        Pick::Item(k) => {
            let it = &cosmetics::ITEMS[k];
            if !cosmetics::available(&ctx.save, &ctx.campaigns, it) {
                ctx.audio.play(Sfx::NoSlot);
                let t = match it.feat {
                    Some(f) => tr(ctx.lang, f.text()).to_string(),
                    None => fill(tr(ctx.lang, T::AfterWins), &[&it.wins.to_string()]),
                };
                toast(s, t);
            } else if cosmetics::owns(&ctx.save, it) {
                ctx.audio.play(Sfx::Click);
                cosmetics::equip(&mut ctx.save, it);
                ctx.save.store();
                s.sel = None;
            } else {
                ctx.audio.play(Sfx::Click);
                s.sel = Some(p);
            }
        }
        Pick::Booster(b) => {
            if !ctx.save.booster_unlocked(b) {
                ctx.audio.play(Sfx::NoSlot);
                toast(s, fill(tr(ctx.lang, T::BoosterLocked), &[&BOOSTER_UNLOCK[b].to_string()]));
            } else if ctx.save.boosters[b] >= MAX_BOOSTER {
                ctx.audio.play(Sfx::NoSlot);
                toast(s, tr(ctx.lang, T::ReserveFull).to_string());
            } else {
                ctx.audio.play(Sfx::Click);
                s.sel = Some(p);
            }
        }
    }
}

fn buy(ctx: &mut Ctx, s: &mut ShopState, p: Pick) {
    let price = match p {
        Pick::Item(k) => cosmetics::ITEMS[k].price,
        Pick::Booster(_) => BOOSTER_PRICE,
    };
    if ctx.save.star_wallet < price {
        ctx.audio.play(Sfx::NoSlot);
        toast(s, fill(tr(ctx.lang, T::NotEnoughStars), &[&(price - ctx.save.star_wallet).to_string()]));
        return;
    }
    match p {
        Pick::Item(k) => {
            let _ = cosmetics::buy(&mut ctx.save, &cosmetics::ITEMS[k]);
            s.sel = None;
        }
        Pick::Booster(b) => {
            ctx.save.star_wallet -= price;
            ctx.save.boosters[b] += 1;
            if ctx.save.boosters[b] >= MAX_BOOSTER {
                s.sel = None;
            }
        }
    }
    ctx.audio.play(Sfx::Unlock);
    ctx.save.store();
}

// ---------------------------------------------------------------------------------------------------
// Dessin
// ---------------------------------------------------------------------------------------------------

fn draw(ctx: &Ctx, s: &ShopState, view: Rect, mouse: Vec2) {
    let font = &ctx.fonts.main;
    let lang = ctx.lang;
    play::draw_backdrop_to(view, 1030.0);
    text_c_outline(font, tr(lang, T::Shop), V_W * 0.5, 44.0, 52.0, WHITE, INK);
    wallet_chip(ctx, V_W - 18.0, 44.0);
    // Onglets
    let names = [tr(lang, T::TabCars), tr(lang, T::TabLot), tr(lang, T::TabCrowd), tr(lang, T::TabWin), tr(lang, T::TabBonus)];
    for (i, name) in names.iter().enumerate() {
        let r = tab_rect(i);
        let sel = i == s.tab;
        let col = if sel { rgb(236, 90, 120) } else { rgb(255, 255, 255) };
        button_face(r, col, sel, 18.0);
        let dy = button_content_dy(sel);
        let size = fit_size(font, name, 24.0, r.w - 14.0);
        if sel {
            text_c_outline(font, name, r.x + r.w * 0.5, r.y + r.h * 0.5 + dy, size, WHITE, shade(col, 0.5));
        } else {
            text_c(font, name, r.x + r.w * 0.5, r.y + r.h * 0.5 + dy, size, shade(INK, 1.3));
        }
    }
    // Cartes
    if s.tab < CATS.len() {
        for (k, idx) in tab_items(CATS[s.tab]).into_iter().enumerate() {
            item_card(ctx, card_rect(k), &cosmetics::ITEMS[idx], s.sel == Some(Pick::Item(idx)), mouse);
        }
    } else {
        for b in 0..BOOSTERS {
            booster_card(ctx, card_rect(b), b, s.sel == Some(Pick::Booster(b)));
        }
    }
    // Achat
    if let Some(p) = s.sel {
        let (name, price) = match p {
            Pick::Item(k) => (cosmetics::ITEMS[k].name(lang), cosmetics::ITEMS[k].price),
            Pick::Booster(b) => (play::booster_name(lang, b), BOOSTER_PRICE),
        };
        let r = buy_rect();
        let afford = ctx.save.star_wallet >= price;
        let col = if afford { rgb(76, 190, 100) } else { rgb(170, 176, 190) };
        let pressed = r.contains(mouse) && is_mouse_button_down(MouseButton::Left);
        button_face(r, col, pressed, 28.0);
        let dy = button_content_dy(pressed);
        let t = format!("{} · {}", tr(lang, T::Buy), name);
        let size = fit_size(font, &t, 32.0, r.w - 130.0);
        let tw = text_size(font, &t, size).x;
        let px = r.x + r.w * 0.5 - (tw + 80.0) * 0.5;
        text_c_outline(font, &t, px + tw * 0.5, r.y + r.h * 0.5 + dy, size, WHITE, shade(col, 0.5));
        icon_star(vec2(px + tw + 30.0, r.y + r.h * 0.5 + dy), 15.0, rgb(255, 214, 64));
        text_c_outline(font, &price.to_string(), px + tw + 64.0, r.y + r.h * 0.5 + dy, size, WHITE, shade(col, 0.5));
    }
    if let Some((t, life)) = &s.toast {
        let a = (life * 3.0).min(1.0);
        let size = 24.0;
        let w = text_size(font, t, size).x.min(620.0) + 40.0;
        rrect(V_W * 0.5 - w * 0.5, 1040.0, w, 46.0, 23.0, Color::new(0.1, 0.12, 0.22, 0.86 * a));
        text_c(font, t, V_W * 0.5, 1063.0, fit_size(font, t, size, 620.0), alpha(WHITE, a));
    }
    let back = back_rect();
    let pressed = back.contains(mouse) && is_mouse_button_down(MouseButton::Left);
    button_face(back, rgb(150, 160, 190), pressed, 26.0);
    let t = tr(lang, T::Back);
    text_c_outline(font, t, back.x + back.w * 0.5, back.y + back.h * 0.5 + button_content_dy(pressed), fit_size(font, t, 40.0, back.w - 40.0), WHITE, rgb(80, 90, 120));
}

fn card_face(r: Rect, sel: bool, equipped: bool) {
    rrect(r.x + 3.0, r.y + 6.0, r.w, r.h, 26.0, Color::new(0.0, 0.0, 0.1, 0.15));
    let border = if sel {
        rgb(255, 200, 40)
    } else if equipped {
        rgb(76, 190, 100)
    } else {
        rgb(255, 255, 255)
    };
    rrect(r.x, r.y, r.w, r.h, 26.0, border);
    rrect(r.x + 5.0, r.y + 5.0, r.w - 10.0, r.h - 10.0, 22.0, rgb(255, 252, 246));
}

/// Aperçu d'un cosmétique dans le rectangle `r`.
fn preview(it: &Item, r: Rect, time: f32) {
    let c = vec2(r.x + r.w * 0.5, r.y + r.h * 0.5);
    match it.cat {
        Cat::Car => {
            let cur = look();
            set_look(Look { car: it.idx, ..cur });
            // Une voiture et une camionnette, de profil comme sur la route du menu.
            for (k, (col, cells, len, x)) in [(2u8, 1, 74.0, 62.0), (0, 2, 124.0, 192.0)].into_iter().enumerate() {
                let y = c.y + if k == 0 { 18.0 } else { -14.0 };
                let xf = Xf::new(vec2(r.x + x, y), std::f32::consts::FRAC_PI_2, 1.0);
                draw_vehicle(&xf, cells, len, 52.0, palette(col), Some(WHITE), 1.0);
            }
            set_look(cur);
        }
        Cat::Lot => {
            let th = THEMES[it.idx as usize];
            rrect(r.x, r.y, r.w, r.h, 16.0, th.grass);
            for k in 0..6 {
                rrect(r.x + 8.0 + k as f32 * 48.0, r.y + 6.0, 24.0, 24.0, 4.0, th.grass_dark);
            }
            rrect(r.x + 26.0, r.y + 34.0, r.w - 52.0, r.h - 46.0, 14.0, th.asphalt);
            rrect(r.x + 38.0, r.y + 46.0, r.w - 76.0, r.h - 70.0, 10.0, th.asphalt_dark);
            for (k, col) in [1u8, 3, 5].iter().enumerate() {
                let xf = Xf::new(vec2(r.x + 84.0 + k as f32 * 64.0, c.y + 12.0), 0.0, 0.8);
                draw_vehicle(&xf, 1, 62.0, 42.0, palette(*col), Some(WHITE), 1.0);
            }
        }
        Cat::Crowd => {
            for k in 0..5 {
                let p = vec2(r.x + 46.0 + k as f32 * 50.0, c.y + 14.0 + if k % 2 == 0 { 0.0 } else { -6.0 });
                draw_person_as(p, palette(k as u8), 2.0, it.idx);
            }
        }
        Cat::Win => {
            for k in 0..9 {
                let fx = (k as f32 * 0.37 + time * 0.25).fract();
                let p = vec2(r.x + 20.0 + (k as f32 * 31.0) % (r.w - 40.0), r.y + 14.0 + fx * (r.h - 28.0));
                let col = match it.idx {
                    1 => mix(palette(k as u8), rgb(255, 214, 64), 0.5),
                    2 => [rgb(240, 80, 110), rgb(255, 130, 170), rgb(220, 60, 90)][k % 3],
                    _ => palette(k as u8),
                };
                match it.idx {
                    1 => star_xf(&Xf::new(p, time + k as f32, 1.0), 0.0, 0.0, 11.0, col),
                    2 => heart(p, 9.0, col),
                    3 => {
                        let a = k as f32 / 9.0 * std::f32::consts::TAU;
                        let q = c + vec2(a.cos(), a.sin()) * (20.0 + 40.0 * (time * 0.8).fract());
                        draw_circle(q.x, q.y, 9.0, alpha(col, 0.3));
                        draw_circle(q.x, q.y, 4.0, mix(col, WHITE, 0.5));
                    }
                    _ => rrect_xf(&Xf::new(p, time * 3.0 + k as f32, 1.0), 0.0, 0.0, 14.0, 8.0, 1.0, col),
                }
            }
        }
    }
}

fn item_card(ctx: &Ctx, r: Rect, it: &Item, sel: bool, _mouse: Vec2) {
    let font = &ctx.fonts.main;
    let lang = ctx.lang;
    let avail = cosmetics::available(&ctx.save, &ctx.campaigns, it);
    let owned = cosmetics::owns(&ctx.save, it);
    let equipped = cosmetics::equipped(&ctx.save, it.cat).id == it.id;
    card_face(r, sel, equipped);
    let pr = Rect::new(r.x + 16.0, r.y + 14.0, r.w - 32.0, 128.0);
    preview(it, pr, get_time() as f32);
    if !avail {
        rrect(pr.x, pr.y, pr.w, pr.h, 16.0, Color::new(1.0, 0.99, 0.96, 0.72));
        icon_lock(vec2(pr.x + pr.w * 0.5, pr.y + pr.h * 0.5), 54.0, rgb(150, 156, 170), 6.0);
    }
    let name = it.name(lang);
    text_c(font, name, r.x + r.w * 0.5, r.y + 166.0, fit_size(font, name, 28.0, r.w - 30.0), INK);
    let y = r.y + 200.0;
    if equipped {
        text_c(font, tr(lang, T::Equipped), r.x + r.w * 0.5, y, 22.0, rgb(50, 150, 75));
    } else if owned {
        text_c(font, tr(lang, T::Equip), r.x + r.w * 0.5, y, 22.0, shade(INK, 1.6));
    } else if !avail {
        let t = match it.feat {
            Some(f) => tr(lang, f.text()).to_string(),
            None => fill(tr(lang, T::AfterWins), &[&it.wins.to_string()]),
        };
        text_c(font, &t, r.x + r.w * 0.5, y, fit_size(font, &t, 22.0, r.w - 30.0), shade(INK, 1.7));
    } else {
        price_tag(ctx, vec2(r.x + r.w * 0.5, y), it.price);
    }
}

fn price_tag(ctx: &Ctx, c: Vec2, price: u32) {
    let font = &ctx.fonts.main;
    let t = price.to_string();
    let w = text_size(font, &t, 26.0).x;
    let x = c.x - (w + 34.0) * 0.5;
    icon_star(vec2(x + 12.0, c.y), 13.0, rgb(255, 200, 40));
    let afford = ctx.save.star_wallet >= price;
    text_c(font, &t, x + 34.0 + w * 0.5, c.y, 26.0, if afford { INK } else { rgb(200, 90, 80) });
}

fn booster_card(ctx: &Ctx, r: Rect, b: usize, sel: bool) {
    let font = &ctx.fonts.main;
    let lang = ctx.lang;
    card_face(r, sel, false);
    let unlocked = ctx.save.booster_unlocked(b);
    let face = Rect::new(r.x + 34.0, r.y + 40.0, r.w - 68.0, 82.0);
    if unlocked {
        draw_booster_face(ctx, face, b, BOOSTER_COLORS[b], false);
    } else {
        button_face(face, rgb(176, 180, 192), false, 22.0);
        icon_lock(vec2(face.x + face.w * 0.5, face.y + face.h * 0.5 - 4.0), 44.0, WHITE, 5.0);
    }
    let n = ctx.save.boosters[b];
    let t = format!("{n} / {MAX_BOOSTER}");
    text_c(font, &t, r.x + r.w * 0.5, r.y + 160.0, 26.0, INK);
    let y = r.y + 200.0;
    if !unlocked {
        let t = fill(tr(lang, T::AfterWins), &[&BOOSTER_UNLOCK[b].to_string()]);
        text_c(font, &t, r.x + r.w * 0.5, y, fit_size(font, &t, 22.0, r.w - 30.0), shade(INK, 1.7));
    } else if n >= MAX_BOOSTER {
        text_c(font, tr(lang, T::ReserveFull), r.x + r.w * 0.5, y, 22.0, shade(INK, 1.6));
    } else {
        price_tag(ctx, vec2(r.x + r.w * 0.5, y), BOOSTER_PRICE);
    }
}
