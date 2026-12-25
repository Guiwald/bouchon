//! Cosmétiques de la boutique : motifs de voitures, thèmes de parking, chapeaux de la foule, effets
//! de victoire. Chaque article apparaît après un certain nombre de victoires, puis s'achète avec des
//! étoiles. Aucun ne change les couleurs de jeu.

use bouchon::logic::LevelDef;
use bouchon::skill::Skill;

use crate::gfx::{set_look, Look};
use crate::i18n::{Lang, T};
use crate::save::{SaveData, CHAPTER2_END};

/// Prouesse qui fait apparaître un article de prestige (au lieu d'un nombre de victoires).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feat {
    /// Un niveau Expert à 3 étoiles.
    ExpertPerfect,
    /// Un chapitre 2 fini (niveau 60 d'une campagne).
    Chapter2Done,
    /// 10 niveaux Difficile à 3 étoiles.
    HardPerfect10,
    /// Un niveau « très difficile » à 3 étoiles.
    VeryHardPerfect,
}

impl Feat {
    pub fn text(self) -> T {
        match self {
            Feat::ExpertPerfect => T::FeatExpert,
            Feat::Chapter2Done => T::FeatChapter2,
            Feat::HardPerfect10 => T::FeatHard10,
            Feat::VeryHardPerfect => T::FeatVeryHard,
        }
    }

    pub fn done(self, save: &SaveData, campaigns: &[Vec<LevelDef>]) -> bool {
        let perfect = |sk: usize| save.stars.get(sk).map_or(0, |v| v.iter().filter(|&&s| s >= 3).count());
        match self {
            Feat::ExpertPerfect => perfect(Skill::Expert.index()) > 0,
            Feat::HardPerfect10 => perfect(Skill::Hard.index()) >= 10,
            Feat::Chapter2Done => campaigns.iter().enumerate().any(|(sk, c)| c.len() >= CHAPTER2_END && save.done.get(sk).and_then(|d| d.get(CHAPTER2_END - 1)).copied().unwrap_or(false)),
            Feat::VeryHardPerfect => campaigns.iter().enumerate().any(|(sk, c)| {
                save.stars.get(sk).is_some_and(|st| st.iter().enumerate().any(|(i, &s)| s >= 3 && c.get(i).is_some_and(|l| l.tier >= 2)))
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cat {
    Car,
    Lot,
    Crowd,
    Win,
}

pub const CATS: [Cat; 4] = [Cat::Car, Cat::Lot, Cat::Crowd, Cat::Win];

pub struct Item {
    pub id: &'static str,
    pub cat: Cat,
    /// Indice du style dans sa catégorie (voir `gfx::Look`).
    pub idx: u8,
    /// Victoires nécessaires pour que l'article apparaisse.
    pub wins: u32,
    /// Prix en étoiles (0 : offert).
    pub price: u32,
    /// Article de prestige : la prouesse qui le fait apparaître.
    pub feat: Option<Feat>,
    /// Noms : français, anglais, italien, castillan, valencien, irlandais.
    names: [&'static str; 6],
}

impl Item {
    pub fn name(&self, lang: Lang) -> &'static str {
        self.names[Lang::ALL.iter().position(|&l| l == lang).unwrap_or(0)]
    }
}

const fn item(id: &'static str, cat: Cat, idx: u8, wins: u32, price: u32, names: [&'static str; 6]) -> Item {
    Item { id, cat, idx, wins, price, feat: None, names }
}

const fn prestige(id: &'static str, cat: Cat, idx: u8, feat: Feat, price: u32, names: [&'static str; 6]) -> Item {
    Item { id, cat, idx, wins: 0, price, feat: Some(feat), names }
}

pub const ITEMS: &[Item] = &[
    item("car_plain", Cat::Car, 0, 0, 0, ["Uni", "Plain", "Tinta unita", "Liso", "Llis", "Aondathach"]),
    item("car_stripes", Cat::Car, 1, 5, 8, ["Bandes", "Stripes", "Strisce", "Rayas", "Ratlles", "Stríocaí"]),
    item("car_dots", Cat::Car, 2, 12, 15, ["Pois", "Polka dots", "Pois", "Lunares", "Pics", "Poncanna"]),
    item("car_checker", Cat::Car, 3, 20, 25, ["Damier", "Checkers", "Scacchi", "Cuadros", "Escacs", "Seiceanna"]),
    item("car_flames", Cat::Car, 4, 35, 40, ["Flammes", "Flames", "Fiamme", "Llamas", "Flames", "Lasracha"]),
    prestige("car_stars", Cat::Car, 5, Feat::ExpertPerfect, 60, ["Étoiles", "Stars", "Stelle", "Estrellas", "Estreles", "Réaltaí"]),
    item("lot_classic", Cat::Lot, 0, 0, 0, ["Classique", "Classic", "Classico", "Clásico", "Clàssic", "Clasaiceach"]),
    item("lot_night", Cat::Lot, 1, 8, 12, ["Nuit", "Night", "Notte", "Noche", "Nit", "Oíche"]),
    item("lot_beach", Cat::Lot, 2, 18, 25, ["Plage", "Beach", "Spiaggia", "Playa", "Platja", "Trá"]),
    item("lot_snow", Cat::Lot, 3, 30, 35, ["Neige", "Snow", "Neve", "Nieve", "Neu", "Sneachta"]),
    prestige("lot_candy", Cat::Lot, 4, Feat::Chapter2Done, 50, ["Bonbon", "Candy", "Caramella", "Caramelo", "Caramel", "Milseán"]),
    item("crowd_none", Cat::Crowd, 0, 0, 0, ["Tête nue", "Bare heads", "Senza cappello", "Sin sombrero", "Sense barret", "Gan hata"]),
    item("crowd_caps", Cat::Crowd, 1, 6, 10, ["Casquettes", "Caps", "Berretti", "Gorras", "Gorres", "Caipíní"]),
    item("crowd_party", Cat::Crowd, 2, 15, 20, ["Chapeaux de fête", "Party hats", "Cappelli da festa", "Gorros de fiesta", "Barrets de festa", "Hataí cóisire"]),
    item("crowd_bows", Cat::Crowd, 3, 25, 30, ["Nœuds", "Bows", "Fiocchi", "Lazos", "Llaços", "Cuachóga"]),
    prestige("crowd_crowns", Cat::Crowd, 4, Feat::HardPerfect10, 50, ["Couronnes", "Crowns", "Corone", "Coronas", "Corones", "Corónacha"]),
    item("win_confetti", Cat::Win, 0, 0, 0, ["Confettis", "Confetti", "Coriandoli", "Confeti", "Confeti", "Coinfití"]),
    item("win_stars", Cat::Win, 1, 10, 12, ["Pluie d'étoiles", "Star shower", "Pioggia di stelle", "Lluvia de estrellas", "Pluja d'estreles", "Cith réaltaí"]),
    item("win_hearts", Cat::Win, 2, 22, 25, ["Cœurs", "Hearts", "Cuori", "Corazones", "Cors", "Croíthe"]),
    prestige("win_fireworks", Cat::Win, 3, Feat::VeryHardPerfect, 40, ["Feu d'artifice", "Fireworks", "Fuochi d'artificio", "Fuegos artificiales", "Focs artificials", "Tinte ealaíne"]),
];

/// Prix d'un bonus (Annuler, + Place, Aimant) dans la boutique.
pub const BOOSTER_PRICE: u32 = 6;

pub fn items(cat: Cat) -> impl Iterator<Item = &'static Item> {
    ITEMS.iter().filter(move |i| i.cat == cat)
}

pub fn owns(save: &SaveData, it: &Item) -> bool {
    it.price == 0 || save.owned.iter().any(|o| o == it.id)
}

/// L'article apparaît-il déjà dans la boutique ? (Un article acheté reste acquis.)
pub fn available(save: &SaveData, campaigns: &[Vec<LevelDef>], it: &Item) -> bool {
    owns(save, it) || (save.wins >= it.wins && it.feat.is_none_or(|f| f.done(save, campaigns)))
}

/// Article choisi dans une catégorie (le gratuit par défaut).
pub fn equipped(save: &SaveData, cat: Cat) -> &'static Item {
    save.equipped
        .iter()
        .filter_map(|id| ITEMS.iter().find(|i| i.id == id && i.cat == cat))
        .find(|i| owns(save, i))
        .unwrap_or_else(|| items(cat).next().expect("catégorie vide"))
}

pub fn equip(save: &mut SaveData, it: &Item) {
    save.equipped.retain(|id| ITEMS.iter().find(|i| i.id == id).is_none_or(|i| i.cat != it.cat));
    save.equipped.push(it.id.to_string());
    apply(save);
}

/// Achète un article : `Err(n)` s'il manque `n` étoiles.
pub fn buy(save: &mut SaveData, it: &Item) -> Result<(), u32> {
    if owns(save, it) {
        return Ok(());
    }
    if save.star_wallet < it.price {
        return Err(it.price - save.star_wallet);
    }
    save.star_wallet -= it.price;
    save.owned.push(it.id.to_string());
    equip(save, it);
    Ok(())
}

/// Applique l'apparence choisie au dessin.
pub fn apply(save: &SaveData) {
    set_look(Look {
        car: equipped(save, Cat::Car).idx,
        lot: equipped(save, Cat::Lot).idx,
        crowd: equipped(save, Cat::Crowd).idx,
        win: equipped(save, Cat::Win).idx,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_is_consistent() {
        for cat in CATS {
            let list: Vec<&Item> = items(cat).collect();
            assert_eq!((list[0].idx, list[0].wins, list[0].price), (0, 0, 0), "{cat:?} : le premier est offert");
            for (k, it) in list.iter().enumerate() {
                assert_eq!(it.idx as usize, k, "{}", it.id);
                assert!(k == 0 || (it.price > 0 && (it.wins > 0 || it.feat.is_some())), "{}", it.id);
            }
            // Le dernier de chaque rayon est un article de prestige.
            assert!(list.last().unwrap().feat.is_some(), "{cat:?}");
        }
        let font = include_bytes!("../assets/fonts/LilitaOne-Regular.ttf");
        let face = ttf_parser::Face::parse(font, 0).expect("police");
        for it in ITEMS {
            for lang in Lang::ALL {
                for ch in it.name(lang).chars() {
                    assert!(ch == ' ' || face.glyph_index(ch).is_some(), "glyphe {ch:?} ({})", it.id);
                }
            }
        }
    }

    /// Le prestige du chapitre 2 se gagne toujours au niveau 60, même avec le chapitre 3 (v0.5) : une
    /// sauvegarde de la v0.4.2 qui l'avait gagné sans l'acheter le garde.
    #[test]
    fn chapter2_prestige_survives_chapter3() {
        use nanoserde::DeJson;
        let s = SaveData::deserialize_json(include_str!("../testdata/save_v0.4.2.json")).unwrap();
        let camps: Vec<_> = bouchon::skill::Skill::ALL.iter().map(|&k| bouchon::campaign::campaign(k)).collect();
        assert!(camps.iter().all(|c| c.len() == bouchon::campaign::CAMPAIGN_LEN));
        let candy = ITEMS.iter().find(|i| i.id == "lot_candy").unwrap();
        assert!(!owns(&s, candy) && available(&s, &camps, candy));
        assert!(!available(&SaveData::default(), &camps, candy));
    }

    #[test]
    fn buy_and_equip() {
        let mut s = SaveData::default();
        let dots = ITEMS.iter().find(|i| i.id == "car_dots").unwrap();
        assert_eq!(equipped(&s, Cat::Car).id, "car_plain");
        s.star_wallet = 10;
        assert_eq!(buy(&mut s, dots), Err(5));
        s.star_wallet = 20;
        assert_eq!(buy(&mut s, dots), Ok(()));
        assert_eq!((s.star_wallet, equipped(&s, Cat::Car).id), (5, "car_dots"));
        let night = ITEMS.iter().find(|i| i.id == "lot_night").unwrap();
        assert_eq!(buy(&mut s, night), Err(7));
        equip(&mut s, &ITEMS[0]);
        assert_eq!(equipped(&s, Cat::Car).id, "car_plain");
        assert!(owns(&s, dots));
    }
}
