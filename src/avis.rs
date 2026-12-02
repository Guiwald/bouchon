// module-retours : le bouton « Donner mon avis » de Bouchon ! (v1.1) et le contexte de l'avis. Tout le branchement
// côté jeu tient dans ce fichier, plus les lignes marquées module-retours ailleurs (`git grep -n module-retours`).
// Débrancher : supprimer ce fichier et le dossier `src/retours/`, puis chaque ligne listée.

use std::sync::Mutex;

use macroquad::prelude::*;

use bouchon::campaign::chapter_of;
use bouchon::skill::Skill;

use crate::gfx::*;
use crate::i18n::Lang;
use crate::play::{Play, PlayKind};
use crate::retours;
use crate::sfx::Sfx;
use crate::{defi_ui, skill_names, Ctx};

/// La dernière partie quittée depuis le lancement, décrite pour le contexte de l'avis.
static DERNIERE_PARTIE: Mutex<Option<String>> = Mutex::new(None);

/// Le libellé du bouton, celui du module, le même dans toutes les créations (« Donner mon avis », « Dar mi
/// opinión »…), dans les six langues du jeu.
fn libelle(lang: Lang) -> &'static str {
    retours::libelle(lang.code())
}

/// Le bouton, sous les réglages du menu : aligné sur leur première colonne, à gauche de la version, qui reste au
/// centre comme avant.
fn rect(font: &Font, label: &str) -> Rect {
    let w = (text_size(font, label, 22.0).x + 96.0).clamp(230.0, 262.0);
    Rect::new(56.0, 1228.0, w, 44.0)
}

/// Dessine le bouton dans le menu ; au toucher, ouvre la page d'avis et rend vrai. Rien ne tourne avant ce
/// toucher (le démarrage reste celui de la v0.9, à cause du Samsung A16).
pub fn bouton(ctx: &Ctx, mouse: Vec2, click: Option<Vec2>) -> bool {
    let font = &ctx.fonts.main;
    let label = libelle(ctx.lang);
    let r = rect(font, label);
    let pressed = r.contains(mouse) && is_mouse_button_down(MouseButton::Left);
    button_face(r, rgb(255, 255, 255), pressed, 21.0);
    let dy = button_content_dy(pressed);
    icon_bubble(vec2(r.x + 34.0, r.y + r.h * 0.5 + dy), INK);
    text_c(font, label, r.x + 58.0 + (r.w - 76.0) * 0.5, r.y + r.h * 0.5 + dy, fit_size(font, label, 22.0, r.w - 76.0), INK);
    if click.is_some_and(|m| r.contains(m)) {
        ctx.audio.play(Sfx::Click);
        ouvrir(ctx);
        return true;
    }
    false
}

/// Une bulle de dialogue, l'icône du bouton.
fn icon_bubble(c: Vec2, col: Color) {
    rrect(c.x - 15.0, c.y - 12.0, 30.0, 21.0, 7.0, col);
    draw_triangle(vec2(c.x - 10.0, c.y + 7.0), vec2(c.x - 2.0, c.y + 7.0), vec2(c.x - 12.0, c.y + 15.0), col);
    for dx in [-7.0, 0.0, 7.0] {
        draw_circle(c.x + dx, c.y - 1.5, 2.2, WHITE);
    }
}

/// Ouvre la page d'avis : sur le web, un calque par-dessus le jeu (avec l'image du jeu) ; sous Android, un onglet
/// Chrome partiel qui monte du bas ; sur ordinateur, le navigateur. Le module met lui-même le commit et la plateforme.
fn ouvrir(ctx: &Ctx) {
    let contexte = contexte(ctx);
    retours::ouvrir(&retours::Avis {
        app: "bouchon",
        nom: "Bouchon !",
        version: env!("CARGO_PKG_VERSION"),
        contexte: &contexte,
        langue: langue(ctx.lang),
        // Le vert du bouton Jouer, pour la page.
        couleur: "4CBE64",
        // Sous Android, la barre du panneau : le vert de l'herbe (`theme-color` du web).
        barre: "80C468",
        ..Default::default()
    });
}

/// La langue de la page : celle du jeu si la page l'a (français, castillan, anglais), sinon celle du téléphone.
fn langue(lang: Lang) -> &'static str {
    match lang {
        Lang::Fr => "fr",
        Lang::Es => "es",
        Lang::En => "en",
        _ => "",
    }
}

/// Note la partie qu'on quitte (la boucle du jeu l'appelle à chaque changement d'écran).
pub fn noter_partie(ctx: &Ctx, p: &Play) {
    if let Ok(mut d) = DERNIERE_PARTIE.lock() {
        *d = Some(partie(ctx, p));
    }
}

/// Ce qui part avec l'avis : l'écran, la dernière partie, puis la progression. En français : c'est lu par Guillaume
/// et par les agents qui reçoivent l'avis, pas par le joueur.
fn contexte(ctx: &Ctx) -> String {
    let mut s = String::from("menu · ");
    match DERNIERE_PARTIE.lock().ok().and_then(|d| d.clone()) {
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
fn partie(ctx: &Ctx, p: &Play) -> String {
    let skill = if p.is_defi() { Skill::Hard } else { ctx.skill() };
    let mode = match p.kind {
        PlayKind::Campaign(i) => format!("campagne, chapitre {}, niveau {}", chapter_of(i) + 1, i + 1),
        PlayKind::Endless(n) => format!("infini, niveau {n}"),
        PlayKind::Tutorial(k) => format!("tutoriel, écran {}", k + 1),
        PlayKind::Defi(day) => format!("défi du jour n° {day}"),
    };
    format!("{mode} ({}) · {} · {} échec(s) avant cet essai", skill_names(Lang::Fr)[skill.index()], p.issue_avis(), p.fails)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le libellé du module s'écrit avec la police du jeu, dans chaque langue du jeu.
    #[test]
    fn libelles_dans_la_police() {
        let face = ttf_parser::Face::parse(include_bytes!("../assets/fonts/LilitaOne-Regular.ttf"), 0).expect("police");
        for lang in Lang::ALL {
            for ch in libelle(lang).chars() {
                assert!(ch == ' ' || face.glyph_index(ch).is_some(), "glyphe manquant {ch:?} ({lang:?})");
            }
        }
    }

    /// Les libellés du module sont ceux que Bouchon ! affichait en v1.1 avec le module 1.1.0 : rien ne change à l'écran.
    #[test]
    fn libelles_inchanges() {
        let avant = [
            (Lang::Fr, "Donner mon avis"),
            (Lang::En, "Send feedback"),
            (Lang::It, "Dai il tuo parere"),
            (Lang::Es, "Dar mi opinión"),
            (Lang::Va, "Donar la meua opinió"),
            (Lang::Ga, "Seol aiseolas"),
        ];
        for (lang, texte) in avant {
            assert_eq!(libelle(lang), texte, "{lang:?}");
        }
    }
}
