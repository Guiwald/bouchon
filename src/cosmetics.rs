//! Cosmétiques de la boutique : motifs de voitures, thèmes de parking, chapeaux de la foule, effets
//! de victoire. Chaque article apparaît après un certain nombre de victoires, puis s'achète avec des
//! étoiles. Aucun ne change les couleurs de jeu.

use crate::gfx::{set_look, Look};
use crate::i18n::Lang;
use crate::save::SaveData;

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
    /// Noms : français, anglais, italien, castillan, valencien, irlandais.
    names: [&'static str; 6],
}

impl Item {
    pub fn name(&self, lang: Lang) -> &'static str {
        self.names[Lang::ALL.iter().position(|&l| l == lang).unwrap_or(0)]
    }
}

const fn item(id: &'static str, cat: Cat, idx: u8, wins: u32, price: u32, names: [&'static str; 6]) -> Item {
    Item { id, cat, idx, wins, price, names }
}

pub const ITEMS: &[Item] = &[
    item("car_plain", Cat::Car, 0, 0, 0, ["Uni", "Plain", "Tinta unita", "Liso", "Llis", "Aondathach"]),
    item("car_stripes", Cat::Car, 1, 5, 8, ["Bandes", "Stripes", "Strisce", "Rayas", "Ratlles", "Stríocaí"]),
    item("car_dots", Cat::Car, 2, 12, 15, ["Pois", "Polka dots", "Pois", "Lunares", "Pics", "Poncanna"]),
    item("car_checker", Cat::Car, 3, 20, 25, ["Damier", "Checkers", "Scacchi", "Cuadros", "Escacs", "Seiceanna"]),
    item("car_flames", Cat::Car, 4, 35, 40, ["Flammes", "Flames", "Fiamme", "Llamas", "Flames", "Lasracha"]),
    item("car_stars", Cat::Car, 5, 50, 60, ["Étoiles", "Stars", "Stelle", "Estrellas", "Estreles", "Réaltaí"]),
    item("lot_classic", Cat::Lot, 0, 0, 0, ["Classique", "Classic", "Classico", "Clásico", "Clàssic", "Clasaiceach"]),
    item("lot_night", Cat::Lot, 1, 8, 12, ["Nuit", "Night", "Notte", "Noche", "Nit", "Oíche"]),
    item("lot_beach", Cat::Lot, 2, 18, 25, ["Plage", "Beach", "Spiaggia", "Playa", "Platja", "Trá"]),
    item("lot_snow", Cat::Lot, 3, 30, 35, ["Neige", "Snow", "Neve", "Nieve", "Neu", "Sneachta"]),
    item("lot_candy", Cat::Lot, 4, 45, 50, ["Bonbon", "Candy", "Caramella", "Caramelo", "Caramel", "Milseán"]),
    item("crowd_none", Cat::Crowd, 0, 0, 0, ["Tête nue", "Bare heads", "Senza cappello", "Sin sombrero", "Sense barret", "Gan hata"]),
    item("crowd_caps", Cat::Crowd, 1, 6, 10, ["Casquettes", "Caps", "Berretti", "Gorras", "Gorres", "Caipíní"]),
    item("crowd_party", Cat::Crowd, 2, 15, 20, ["Chapeaux de fête", "Party hats", "Cappelli da festa", "Gorros de fiesta", "Barrets de festa", "Hataí cóisire"]),
    item("crowd_bows", Cat::Crowd, 3, 25, 30, ["Nœuds", "Bows", "Fiocchi", "Lazos", "Llaços", "Ribíní"]),
    item("crowd_crowns", Cat::Crowd, 4, 40, 50, ["Couronnes", "Crowns", "Corone", "Coronas", "Corones", "Corónacha"]),
    item("win_confetti", Cat::Win, 0, 0, 0, ["Confettis", "Confetti", "Coriandoli", "Confeti", "Confeti", "Coinfití"]),
    item("win_stars", Cat::Win, 1, 10, 12, ["Pluie d'étoiles", "Star shower", "Pioggia di stelle", "Lluvia de estrellas", "Pluja d'estreles", "Cith réaltaí"]),
    item("win_hearts", Cat::Win, 2, 22, 25, ["Cœurs", "Hearts", "Cuori", "Corazones", "Cors", "Croíthe"]),
    item("win_fireworks", Cat::Win, 3, 38, 40, ["Feu d'artifice", "Fireworks", "Fuochi d'artificio", "Fuegos artificiales", "Focs artificials", "Tinte ealaíne"]),
];

/// Prix d'un bonus (Annuler, + Place, Aimant) dans la boutique.
pub const BOOSTER_PRICE: u32 = 6;

pub fn items(cat: Cat) -> impl Iterator<Item = &'static Item> {
    ITEMS.iter().filter(move |i| i.cat == cat)
}

pub fn owns(save: &SaveData, it: &Item) -> bool {
    it.price == 0 || save.owned.iter().any(|o| o == it.id)
}

/// L'article apparaît-il déjà dans la boutique ?
pub fn available(save: &SaveData, it: &Item) -> bool {
    save.wins >= it.wins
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
                assert!(k == 0 || (it.price > 0 && it.wins > 0), "{}", it.id);
            }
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
