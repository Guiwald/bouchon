# Sauvegardes témoins

Sauvegardes produites par le code d'une version publiée, pour vérifier qu'une version plus récente les
charge sans rien perdre (critère « Sauvegarde » de `docs/v1.0.md`, §3). Elles ne s'écrivent pas à la main.

Les tests de chargement sont dans `src/save.rs`, un par témoin. Ils tournent avec `cargo test --release`, pas
avec `--lib` : la sauvegarde fait partie de l'application, pas de la bibliothèque.

| Version publiée | Témoin | Remarque |
|---|---|---|
| v0.1.0, v0.1.1 | `save_v0.1.1.json` | même `src/save.rs` (blob `a50cc08`) |
| v0.2.0 | `save_v0.2.0.json` | |
| v0.2.1 | `save_v0.2.1.json` | |
| v0.2.2 | `save_v0.2.2.json` | |
| v0.2.3 | `save_v0.2.3.json` | |
| v0.3.0, v0.3.1, v0.3.2 | `save_v0.3.2.json` | même format, voir ci-dessous |
| v0.4.0 | `save_v0.4.0.json` | |
| v0.4.1, v0.4.2 | `save_v0.4.2.json` | même format, voir ci-dessous |
| v0.5.0 | `save_v0.5.0.json` | |
| v0.6.0 | `save_v0.6.0.json` | |
| v0.7.0 | `save_v0.7.0.json` | |
| v0.9 | — | le format de la 1.0 elle-même (`fresh_save_is_current`) |

**Les versions qui partagent un témoin.**
- **v0.3.0, v0.3.1 et v0.3.2** ont les mêmes `src/save.rs` (blob `ec68132`), `cosmetics.rs`, `shop.rs`,
  `campaign.rs` et fichiers de niveaux. Entre ces tags, le diff de `play.rs` et `main.rs` ne touche aucune ligne
  de sauvegarde (`save.`, `mark_seen`, `seen(`).
- **v0.4.1 et v0.4.2** ont les mêmes `src/save.rs` (blob `a513d52`), `cosmetics.rs`, `shop.rs`, `campaign.rs` et
  fichiers de niveaux. Le diff de `play.rs` et `main.rs` ne change que des durées de `ctx.save.buzz(…)`, les
  vibrations de la v0.4.2.
- Tous les autres passages d'une version à la suivante changent `src/save.rs`.

**Deux exceptions au « sans rien perdre »**, admises par Guillaume le 01/12/2026 (`docs/v1.0.md`, §3) et
vérifiées par les tests :
- **v0.1.x** : les campagnes Normal et Difficile repartent de zéro. Elles ont été régénérées en v0.2.0 : les
  niveaux gagnés n'existent plus. Le reste est gardé, et les victoires sont payées en étoiles.
- **v0.2.2** : Expert y était ouvert à tous ; depuis la v0.2.3, il demande 45 étoiles. Un joueur qui y avait joué
  avec moins garde ses données, mais Expert reste fermé jusque-là.

Toutes les versions publiées compilent encore telles quelles, avec Rust 1.99.1, celui de la CI.

## `save_v0.1.1.json` (aussi pour la v0.1.0)

Produite le 01/12/2026 par le code de la v0.1.1 (tag `v0.1.1`, commit `8e79baf`), avant les campagnes régénérées de la v0.2.0 : un test
temporaire ajouté à la fin de `src/save.rs`, dans un worktree détaché sur le tag, lancé par
`cargo test --bin bouchon temoin -- --nocapture`, puis retiré avec le worktree. Ce test :

```rust
#[cfg(test)]
mod temoin {
    use super::*;

    /// Ce que fait `play.rs` à chaque victoire : un bonus de plus, réserve plafonnée à 5.
    fn gain(s: &mut SaveData, b: usize) {
        if s.boosters[b] < 5 {
            s.boosters[b] += 1;
        }
    }

    #[test]
    fn temoin_v011() {
        let mut s = SaveData::default();
        s.lang = "en".into();
        // Facile : toute la campagne (40 niveaux).
        s.skill = 0;
        for i in 0..40 {
            s.set_done(i);
            gain(&mut s, i % 3);
        }
        for h in ["garage", "locked", "long"] {
            s.mark_seen(h);
        }
        // Normal : 17 niveaux ; Difficile : 6 (deux campagnes régénérées en v0.2.0).
        s.skill = 1;
        for i in 0..17 {
            s.set_done(i);
            gain(&mut s, i % 3);
        }
        s.skill = 2;
        for i in 0..6 {
            s.set_done(i);
            gain(&mut s, 1);
        }
        // Infini : Facile au niveau 9, Normal au niveau 3.
        s.skill = 0;
        for n in 1..9 {
            s.endless_won(n);
            gain(&mut s, 2);
        }
        s.skill = 1;
        for n in 1..3 {
            s.endless_won(n);
        }
        // Bonus utilisés en jeu : deux Annuler, un Aimant.
        s.boosters[0] -= 2;
        s.boosters[2] -= 1;
        // Réglages : Son et formes coupés.
        s.sound = false;
        s.symbols = false;
        println!("TEMOIN={}", s.serialize_json());
    }
}
```

Ce qu'elle contient : Normal choisi, en anglais ; Facile, la campagne entière (40 niveaux) ; Normal, 17 niveaux ; Difficile, 6 ;
l'infini Facile au niveau 9 et Normal au 3 ; bonus (3, 5, 4), deux Annuler et un Aimant utilisés ; Son et
formes coupés.

Test : `v011_save_loads`. Facile, l'infini, les bonus et les réglages sont gardés ; Normal et Difficile repartent
de zéro (exception ci-dessus) ; 73 victoires recomptées, payées en étoiles (73 à dépenser, 146 gagnées) ; la
Grue et Mélanger débloqués.

## `save_v0.2.0.json`

Produite le 01/12/2026 par le code de la v0.2.0 (tag `v0.2.0`, commit `32e9c05`), avant le compte des victoires : un test
temporaire ajouté à la fin de `src/save.rs`, dans un worktree détaché sur le tag, lancé par
`cargo test --bin bouchon temoin -- --nocapture`, puis retiré avec le worktree. Ce test :

```rust
#[cfg(test)]
mod temoin {
    use super::*;

    /// Ce que fait `play.rs` à chaque victoire : un bonus de plus, réserve plafonnée à 5.
    fn gain(s: &mut SaveData, b: usize) {
        if s.boosters[b] < 5 {
            s.boosters[b] += 1;
        }
    }

    #[test]
    fn temoin_v020() {
        let mut s = SaveData::default();
        s.lang = "es".into();
        // Normal (campagne de la v0.2.0) : 28 niveaux.
        s.skill = 1;
        for i in 0..28 {
            s.set_done(i);
            gain(&mut s, i % 3);
        }
        for h in ["garage", "locked", "long"] {
            s.mark_seen(h);
        }
        // Difficile : 9 niveaux ; Facile : 5.
        s.skill = 2;
        for i in 0..9 {
            s.set_done(i);
            gain(&mut s, 0);
        }
        s.skill = 0;
        for i in 0..5 {
            s.set_done(i);
            gain(&mut s, 1);
        }
        // Infini : Normal au niveau 6.
        s.skill = 1;
        for n in 1..6 {
            s.endless_won(n);
            gain(&mut s, 2);
        }
        // Bonus utilisés : trois + Place, un Aimant.
        s.boosters[1] -= 3;
        s.boosters[2] -= 1;
        // Difficile choisi.
        s.skill = 2;
        println!("TEMOIN={}", s.serialize_json());
    }
}
```

Ce qu'elle contient : Difficile choisi, en castillan ; Normal, 28 niveaux ; Difficile, 9 ; Facile, 5 ; l'infini Normal au niveau 6 ;
bonus (5, 2, 4), trois + Place et un Aimant utilisés.

Test : `v020_save_loads_without_loss`. Jusqu'à la v0.9, cette sauvegarde retrouvait ses trois bonus sous cadenas
et ne recevait aucune étoile : elle a `campaign_ver` mais pas `wins`, et seule une sauvegarde sans
`campaign_ver` était recomptée. Corrigé en v0.9 : 47 victoires, 47 étoiles à dépenser, 94 gagnées, rien de
perdu.

## `save_v0.2.1.json`

Produite le 01/12/2026 par le code de la v0.2.1 (tag `v0.2.1`, commit `d260b81`), avant le mode Expert : un test
temporaire ajouté à la fin de `src/save.rs`, dans un worktree détaché sur le tag, lancé par
`cargo test --bin bouchon temoin -- --nocapture`, puis retiré avec le worktree. Ce test :

```rust
#[cfg(test)]
mod temoin {
    use super::*;

    const KEYS: [&str; BOOSTERS] = ["bonus_undo", "bonus_slot", "bonus_magnet"];

    /// Une victoire, comme dans `play.rs` : `record_win`, et la carte du bonus débloqué marquée vue.
    fn win(s: &mut SaveData) {
        if let WinGift::Unlocked(b) = s.record_win() {
            s.mark_seen(KEYS[b]);
        }
    }

    #[test]
    fn temoin_v021() {
        let mut s = SaveData::default();
        s.lang = "it".into();
        // Normal : toute la campagne (40 niveaux).
        s.skill = 1;
        for i in 0..40 {
            s.set_done(i);
            win(&mut s);
        }
        for h in ["garage", "locked", "long"] {
            s.mark_seen(h);
        }
        // Facile : 10 niveaux ; Difficile : 3.
        s.skill = 0;
        for i in 0..10 {
            s.set_done(i);
            win(&mut s);
        }
        s.skill = 2;
        for i in 0..3 {
            s.set_done(i);
            win(&mut s);
        }
        // Infini : Normal au niveau 11.
        s.skill = 1;
        for n in 1..11 {
            s.endless_won(n);
            win(&mut s);
        }
        // Bonus utilisés en jeu.
        s.boosters[0] -= 1;
        s.boosters[1] -= 2;
        s.boosters[2] -= 4;
        s.symbols = false;
        assert!((0..BOOSTERS).all(|b| s.booster_unlocked(b)));
        println!("TEMOIN={}", s.serialize_json());
    }
}
```

Ce qu'elle contient : Normal choisi, en italien ; Normal, la campagne entière ; Facile, 10 niveaux ; Difficile, 3 ; l'infini Normal
au niveau 11 ; 63 victoires, les trois bonus débloqués et leurs cartes vues ; bonus (4, 3, 1) ; formes
coupées.

Test : `v021_save_loads_without_loss`.

## `save_v0.2.2.json`

Produite le 01/12/2026 par le code de la v0.2.2 (tag `v0.2.2`, commit `4f99f5e`), avant les étoiles, quand Expert était ouvert à tous : un test
temporaire ajouté à la fin de `src/save.rs`, dans un worktree détaché sur le tag, lancé par
`cargo test --bin bouchon temoin -- --nocapture`, puis retiré avec le worktree. Ce test :

```rust
#[cfg(test)]
mod temoin {
    use super::*;

    const KEYS: [&str; BOOSTERS] = ["bonus_undo", "bonus_slot", "bonus_magnet"];

    fn win(s: &mut SaveData) {
        if let WinGift::Unlocked(b) = s.record_win() {
            s.mark_seen(KEYS[b]);
        }
    }

    /// En v0.2.2, Expert est ouvert à tous : ce joueur y passe vite, avec peu de victoires.
    #[test]
    fn temoin_v022() {
        let mut s = SaveData::default();
        s.lang = "va".into();
        // Facile : 4 niveaux.
        s.skill = 0;
        for i in 0..4 {
            s.set_done(i);
            win(&mut s);
        }
        s.mark_seen("long");
        // Expert : 5 niveaux, puis l'infini jusqu'au niveau 3.
        s.skill = 3;
        for i in 0..5 {
            s.set_done(i);
            win(&mut s);
        }
        s.mark_seen("locked");
        for n in 1..3 {
            s.endless_won(n);
            win(&mut s);
        }
        // Un Annuler utilisé.
        s.boosters[0] -= 1;
        assert_eq!(s.wins, 11);
        println!("TEMOIN={}", s.serialize_json());
    }
}
```

Ce qu'elle contient : Expert choisi, en valencien ; Facile, 4 niveaux ; Expert, 5 niveaux et l'infini au niveau 3 ; 11 victoires,
Annuler et + Place débloqués ; bonus (4, 5, 0).

Test : `v022_save_loads_with_expert_closed`. Tout est gardé, mais ses 11 victoires valent 22 étoiles, moins que
les 45 d'Expert : il reste fermé, et le jeu démarre en Difficile (exception ci-dessus).

## `save_v0.2.3.json`

Produite le 01/12/2026 par le code de la v0.2.3 (tag `v0.2.3`, commit `9d0d4bb`), avant le chapitre 2 : un test
temporaire ajouté à la fin de `src/save.rs`, dans un worktree détaché sur le tag, lancé par
`cargo test --bin bouchon temoin -- --nocapture`, puis retiré avec le worktree. Ce test :

```rust
#[cfg(test)]
mod temoin {
    use super::*;
    use crate::cosmetics;

    const KEYS: [&str; BOOSTERS] = ["bonus_undo", "bonus_slot", "bonus_magnet"];

    fn win(s: &mut SaveData) {
        if let WinGift::Unlocked(b) = s.record_win() {
            s.mark_seen(KEYS[b]);
        }
    }

    fn item(id: &str) -> &'static cosmetics::Item {
        cosmetics::ITEMS.iter().find(|i| i.id == id).unwrap()
    }

    #[test]
    fn temoin_v023() {
        let mut s = SaveData::default();
        s.lang = "ga".into();
        s.mark_seen("stars");
        // Normal : toute la campagne (40 niveaux), surtout à 3 étoiles.
        s.skill = 1;
        for i in 0..40 {
            s.campaign_won(i, [3u8, 3, 2, 3][i % 4]);
            win(&mut s);
        }
        for h in ["garage", "locked", "long"] {
            s.mark_seen(h);
        }
        // Difficile : 15 niveaux.
        s.skill = 2;
        for i in 0..15 {
            s.campaign_won(i, [2u8, 1, 3][i % 3]);
            win(&mut s);
        }
        // Expert ouvert par les étoiles : 4 niveaux, dont un à 3 étoiles.
        assert!(s.skill_open(3));
        s.skill = 3;
        for i in 0..4 {
            s.campaign_won(i, [1u8, 3, 2, 1][i]);
            win(&mut s);
        }
        // Infini : Difficile au niveau 5.
        s.skill = 2;
        for n in 1..5 {
            s.endless_won(n, 2);
            win(&mut s);
        }
        // Boutique : le décor Bonbon (45 victoires, futur article de prestige), les bandes, un + Place.
        assert!(cosmetics::available(&s, item("lot_candy")));
        for id in ["car_stripes", "lot_candy"] {
            cosmetics::buy(&mut s, item(id)).unwrap();
        }
        s.boosters[1] -= 3;
        s.star_wallet -= cosmetics::BOOSTER_PRICE;
        s.boosters[1] += 1;
        s.boosters[0] -= 2;
        s.sound = false;
        println!("TEMOIN={}", s.serialize_json());
        println!("WINS={} WALLET={} EARNED={}", s.wins, s.star_wallet, s.stars_earned);
    }
}
```

Ce qu'elle contient : Difficile choisi, en irlandais ; Normal, la campagne entière (110 étoiles) ; Difficile, 15 niveaux ; Expert
ouvert, 4 niveaux dont un à 3 étoiles ; l'infini Difficile au niveau 5 ; 63 victoires, 91 étoiles à dépenser,
155 gagnées ; le décor Bonbon (futur article de prestige) et les bandes achetés et équipés ; un + Place
acheté ; Son coupé.

Test : `v023_save_loads_without_loss`. Le décor Bonbon reste possédé et équipé.

## `save_v0.3.2.json` (aussi pour la v0.3.0 et la v0.3.1)

Produite le 01/12/2026 par le code de la v0.3.2 (tag `v0.3.2`, commit `13fdef8`), avant la musique : un test
temporaire ajouté à la fin de `src/save.rs`, dans un worktree détaché sur le tag, lancé par
`cargo test --bin bouchon temoin -- --nocapture`, puis retiré avec le worktree. Ce test :

```rust
#[cfg(test)]
mod temoin {
    use super::*;
    use crate::cosmetics;

    const KEYS: [&str; BOOSTERS] = ["bonus_undo", "bonus_slot", "bonus_magnet"];

    fn win(s: &mut SaveData) {
        if let WinGift::Unlocked(b) = s.record_win() {
            s.mark_seen(KEYS[b]);
        }
    }

    fn item(id: &str) -> &'static cosmetics::Item {
        cosmetics::ITEMS.iter().find(|i| i.id == id).unwrap()
    }

    #[test]
    fn temoin_v032() {
        let mut s = SaveData::default();
        s.lang = "fr".into();
        s.mark_seen("stars");
        // Difficile : chapitre 1 fini, chapitre 2 jusqu'au niveau 48.
        s.skill = 2;
        for i in 0..48 {
            s.campaign_won(i, [3u8, 2, 3, 3, 1][i % 5]);
            win(&mut s);
        }
        for h in ["garage", "locked", "long", "groups", "barriers"] {
            s.mark_seen(h);
        }
        // Normal : 20 niveaux à 3 étoiles ouvrent le chapitre 2 ; niveaux 41 à 45.
        s.skill = 1;
        for i in 0..20 {
            s.campaign_won(i, 3);
            win(&mut s);
        }
        assert!(s.chapter2_open());
        for i in 40..45 {
            s.campaign_won(i, 2);
            win(&mut s);
        }
        // Expert : 10 niveaux, deux à 3 étoiles ; l'infini Expert au niveau 2.
        assert!(s.skill_open(3));
        s.skill = 3;
        for i in 0..10 {
            s.campaign_won(i, if i == 2 || i == 7 { 3 } else { 1 });
            win(&mut s);
        }
        s.endless_won(1, 1);
        win(&mut s);
        // Boutique : les étoiles (prestige d'Expert), les chapeaux de fête ; tous deux équipés.
        let camps: Vec<_> = bouchon::skill::Skill::ALL.iter().map(|&k| bouchon::campaign::campaign(k)).collect();
        assert!(cosmetics::available(&s, &camps, item("car_stars")));
        for id in ["car_stars", "crowd_party"] {
            cosmetics::buy(&mut s, item(id)).unwrap();
        }
        s.boosters[2] -= 2;
        s.fast = true;
        s.no_vibrate = true;
        s.skill = 2;
        println!("TEMOIN={}", s.serialize_json());
        println!("WINS={} WALLET={} EARNED={}", s.wins, s.star_wallet, s.stars_earned);
    }
}
```

Ce qu'elle contient : Difficile choisi, en français ; Difficile, chapitre 1 fini et chapitre 2 jusqu'au niveau 48 ; Normal, 20
niveaux à 3 étoiles qui ouvrent le chapitre 2, et les niveaux 41 à 45 ; Expert, 10 niveaux dont deux à 3
étoiles, et l'infini au niveau 2 ; 84 victoires, 191 étoiles à dépenser, 201 gagnées ; les étoiles (prestige
d'Expert) et les chapeaux de fête achetés et équipés ; Rapide actif, vibrations coupées.

Test : `v032_save_loads_without_loss`, avec le Son actif puis coupé : la musique en prend la valeur. Il remplace
l'ancien test de la v0.3.2, dont la sauvegarde était écrite à la main (avec des cosmétiques qui n'ont jamais
existé).

## `save_v0.4.0.json`

Produite le 01/12/2026 par le code de la v0.4.0 (tag `v0.4.0`, commit `6daf393`), avant le tutoriel à part : un test
temporaire ajouté à la fin de `src/save.rs`, dans un worktree détaché sur le tag, lancé par
`cargo test --bin bouchon temoin -- --nocapture`, puis retiré avec le worktree. Ce test :

```rust
#[cfg(test)]
mod temoin {
    use super::*;
    use crate::cosmetics;

    const KEYS: [&str; BOOSTERS] = ["bonus_undo", "bonus_slot", "bonus_magnet"];

    fn win(s: &mut SaveData) {
        if let WinGift::Unlocked(b) = s.record_win() {
            s.mark_seen(KEYS[b]);
        }
    }

    fn item(id: &str) -> &'static cosmetics::Item {
        cosmetics::ITEMS.iter().find(|i| i.id == id).unwrap()
    }

    /// Joueur de la v0.4.0 : la musique coupée mais le son gardé, et pas de tutoriel marqué (il
    /// n'existe qu'à partir de la v0.4.1).
    #[test]
    fn temoin_v040() {
        let mut s = SaveData::default();
        s.lang = "en".into();
        s.mark_seen("stars");
        // Facile : les deux chapitres finis (niveau 60 compris).
        s.skill = 0;
        for i in 0..60 {
            s.campaign_won(i, [3u8, 3, 2][i % 3]);
            win(&mut s);
        }
        for h in ["garage", "locked", "long", "groups", "barriers"] {
            s.mark_seen(h);
        }
        // Normal : 25 niveaux ; l'infini Normal au niveau 8.
        s.skill = 1;
        for i in 0..25 {
            s.campaign_won(i, 2);
            win(&mut s);
        }
        for n in 1..8 {
            s.endless_won(n, 3);
            win(&mut s);
        }
        // Boutique : la nuit (équipée), puis le gratuit remis pour les voitures. Trois Annuler
        // utilisés, puis un racheté (la boutique refuse une réserve pleine).
        for id in ["lot_night", "car_dots"] {
            cosmetics::buy(&mut s, item(id)).unwrap();
        }
        cosmetics::equip(&mut s, item("car_plain"));
        s.boosters[0] -= 3;
        assert!(s.boosters[0] < MAX_BOOSTER);
        s.star_wallet -= cosmetics::BOOSTER_PRICE;
        s.boosters[0] += 1;
        assert!(s.boosters.iter().all(|&n| n <= MAX_BOOSTER));
        s.music = false;
        s.skill = 1;
        println!("TEMOIN={}", s.serialize_json());
        println!("WINS={} WALLET={} EARNED={}", s.wins, s.star_wallet, s.stars_earned);
    }
}
```

Ce qu'elle contient : Normal choisi, en anglais ; Facile, chapitres 1 et 2 finis (niveau 60 compris) ; Normal, 25 niveaux et
l'infini au niveau 8 ; 92 victoires, 276 étoiles à dépenser, 231 gagnées ; la nuit et les pois achetés, la
voiture unie remise ; un Annuler racheté ; musique coupée, Son actif ; pas de tutoriel marqué (il n'existe
qu'à partir de la v0.4.1).

Test : `v040_save_loads_without_loss`. La musique reste coupée et le Son actif ; le tutoriel est marqué vu ;
en Facile, le chapitre 3 s'ouvre au niveau 61.

## `save_v0.4.2.json` (aussi pour la v0.4.1)

Produite le 30/11/2026 par le code de la v0.4.2 (commit `c9a5146`), avant le banc : un test temporaire
ajouté à `src/save.rs` joue un joueur simulé avec l'API du jeu (`campaign_won`, `record_win`,
`endless_won`, `cosmetics::buy`…), puis imprime `serialize_json()`. Ce test, retiré ensuite :

```rust
fn temoin_v042() {
    use crate::cosmetics;
    let mut s = SaveData::default();
    s.lang = "fr".into();
    s.mark_seen(TUTORIAL);
    // Normal : les deux chapitres finis (niveau 60 compris), étoiles variées.
    s.skill = 1;
    for i in 0..60 {
        s.campaign_won(i, [3u8, 2, 3, 1, 3][i % 5]);
        s.record_win();
    }
    for h in ["stars", "garage", "locked", "long", "groups", "barriers", "bonus_undo", "bonus_slot", "bonus_magnet"] {
        s.mark_seen(h);
    }
    // Facile : 20 niveaux à 3 étoiles ouvrent le chapitre 2 ; 12 niveaux du chapitre 2 (31 étoiles).
    s.skill = 0;
    for i in 0..20 {
        s.campaign_won(i, 3);
        s.record_win();
    }
    for i in 40..52 {
        s.campaign_won(i, [3u8, 2, 3][i % 3]);
        s.record_win();
    }
    // Difficile : 13 niveaux, un niveau rejoué pour une meilleure note.
    s.skill = 2;
    for i in 0..13 {
        s.campaign_won(i, 2);
        s.record_win();
    }
    s.campaign_won(4, 3);
    // Infini : Normal au 33, Difficile au 4.
    s.skill = 1;
    for n in 1..33 {
        s.endless_won(n, 2);
        s.record_win();
    }
    s.skill = 2;
    for n in 1..4 {
        s.endless_won(n, 3);
        s.record_win();
    }
    // Expert ouvert (assez d'étoiles) : 3 niveaux.
    assert!(s.skill_open(3));
    s.skill = 3;
    for i in 0..3 {
        s.campaign_won(i, 1);
        s.record_win();
    }
    // Boutique : deux cosmétiques (pas le prestige du chapitre 2, gagné mais pas acheté), un bonus.
    for id in ["car_stripes", "crowd_caps"] {
        let it = cosmetics::ITEMS.iter().find(|i| i.id == id).unwrap();
        cosmetics::buy(&mut s, it).unwrap();
    }
    s.boosters[2] = s.boosters[2].saturating_sub(1);
    let camps: Vec<_> = bouchon::skill::Skill::ALL.iter().map(|&k| bouchon::campaign::campaign(k)).collect();
    let candy = cosmetics::ITEMS.iter().find(|i| i.id == "lot_candy").unwrap();
    assert!(cosmetics::available(&s, &camps, candy));
    // Réglages.
    s.skill = 1;
    s.fast = true;
    s.symbols = false;
    s.music = false;
    println!("TEMOIN={}", s.serialize_json());
    println!("NEXT={:?}", s.next_level(60));
}
```

Ce qu'elle contient : Normal, chapitres 1 et 2 finis (niveau 60 compris, prestige du chapitre 2 gagné mais
pas acheté) ; Facile, chapitre 2 ouvert par les étoiles et 32 étoiles dans le chapitre 2, sans le niveau
60 ; Difficile, 13 niveaux ; Expert ouvert, 3 niveaux ; mode infini Normal au niveau 33 ; deux cosmétiques,
des bonus, des réglages changés.

## `save_v0.5.0.json`

Produite le 30/11/2026 par le code de la v0.5.0 (tag `v0.5.0`, commit `d1b9aef`), avant Mélanger et la Grue,
de la même façon : un test temporaire, dans une copie de travail jetable du tag, puis retiré. Ce test :

```rust
fn temoin_v050() {
    use crate::cosmetics;
    let mut s = SaveData::default();
    s.lang = "fr".into();
    s.mark_seen(TUTORIAL);
    // Normal : chapitres 1 et 2 finis, chapitre 3 jusqu'au niveau 66, étoiles variées.
    s.skill = 1;
    for i in 0..66 {
        s.campaign_won(i, [3u8, 2, 3, 1, 3][i % 5]);
        s.record_win();
    }
    for h in ["stars", "garage", "locked", "long", "groups", "barriers", "bench", "bonus_undo", "bonus_slot", "bonus_magnet"] {
        s.mark_seen(h);
    }
    // Facile : 20 niveaux à 3 étoiles ouvrent le chapitre 2 ; 12 niveaux du chapitre 2 (32 étoiles)
    // ouvrent le chapitre 3 ; 2 niveaux du chapitre 3.
    s.skill = 0;
    for i in 0..20 {
        s.campaign_won(i, 3);
        s.record_win();
    }
    for i in 40..52 {
        s.campaign_won(i, [3u8, 2, 3][i % 3]);
        s.record_win();
    }
    assert!(s.chapter3_open());
    for i in 60..62 {
        s.campaign_won(i, 2);
        s.record_win();
    }
    // Difficile : 13 niveaux, un niveau rejoué pour une meilleure note.
    s.skill = 2;
    for i in 0..13 {
        s.campaign_won(i, 2);
        s.record_win();
    }
    s.campaign_won(4, 3);
    // Infini : Normal au 33 (le banc depuis le 31), Difficile au 4.
    s.skill = 1;
    for n in 1..33 {
        s.endless_won(n, 2);
        s.record_win();
    }
    s.skill = 2;
    for n in 1..4 {
        s.endless_won(n, 3);
        s.record_win();
    }
    // Expert ouvert : 3 niveaux de campagne et l'Infini 1.
    assert!(s.skill_open(3));
    s.skill = 3;
    for i in 0..3 {
        s.campaign_won(i, 1);
        s.record_win();
    }
    s.endless_won(1, 2);
    s.record_win();
    // Boutique : deux cosmétiques, un bonus acheté ; des bonus utilisés en jeu.
    for id in ["car_stripes", "crowd_caps"] {
        let it = cosmetics::ITEMS.iter().find(|i| i.id == id).unwrap();
        cosmetics::buy(&mut s, it).unwrap();
        cosmetics::equip(&mut s, it);
    }
    s.boosters[0] -= 2;
    s.boosters[2] -= 1;
    s.star_wallet -= 6;
    s.boosters[2] += 1;
    s.boosters[1] -= 3;
    // Réglages.
    s.fast = true;
    s.symbols = false;
    s.music = false;
    s.no_vibrate = true;
    println!("TEMOIN={}", s.serialize_json());
}
```

Ce qu'elle contient : la difficulté choisie est Expert ; Normal, chapitres 1 et 2 finis et chapitre 3
jusqu'au niveau 66 ; Facile, chapitre 3 ouvert par les étoiles du chapitre 2, niveaux 61 et 62 gagnés ;
Difficile, 13 niveaux ; Expert, 3 niveaux et l'Infini 1 ; 152 victoires, donc la Grue (18) et Mélanger (25)
déjà mérités ; trois bonus en réserve (3, 2, 5) ; deux cosmétiques équipés ; des réglages changés.

## `save_v0.6.0.json`

Produite le 01/12/2026 par le code de la v0.6.0 (tag `v0.6.0`, commit `b24f6d2`), avant le défi du jour, de la
même façon : un test temporaire ajouté à `src/save.rs` dans le worktree de la v0.7 (dont le code était encore
celui du tag), lancé par `cargo test --release --bin bouchon temoin_v060 -- --nocapture`, puis retiré. Ce test :

```rust
fn temoin_v060() {
    use crate::cosmetics;
    let mut s = SaveData::default();
    s.lang = "fr".into();
    s.mark_seen(TUTORIAL);
    // Normal : chapitres 1 et 2 finis, chapitre 3 jusqu'au niveau 70, étoiles variées.
    s.skill = 1;
    for i in 0..70 {
        s.campaign_won(i, [3u8, 2, 3, 1, 3][i % 5]);
        s.record_win();
    }
    for h in ["stars", "garage", "locked", "long", "groups", "barriers", "bench", "hint", "bonus_undo", "bonus_slot", "bonus_magnet", "bonus_crane", "bonus_shuffle"] {
        s.mark_seen(h);
    }
    // Facile : 20 niveaux à 3 étoiles ouvrent le chapitre 2 ; 12 niveaux du chapitre 2 ouvrent le chapitre 3 ;
    // 3 niveaux du chapitre 3.
    s.skill = 0;
    for i in 0..20 {
        s.campaign_won(i, 3);
        s.record_win();
    }
    for i in 40..52 {
        s.campaign_won(i, [3u8, 2, 3][i % 3]);
        s.record_win();
    }
    assert!(s.chapter3_open());
    for i in 60..63 {
        s.campaign_won(i, 2);
        s.record_win();
    }
    // Difficile : 13 niveaux, un niveau rejoué pour une meilleure note ; Infini au 6.
    s.skill = 2;
    for i in 0..13 {
        s.campaign_won(i, 2);
        s.record_win();
    }
    s.campaign_won(4, 3);
    for n in 1..6 {
        s.endless_won(n, 3);
        s.record_win();
    }
    // Infini Normal au 33.
    s.skill = 1;
    for n in 1..33 {
        s.endless_won(n, 2);
        s.record_win();
    }
    // Expert ouvert : 3 niveaux de campagne et l'Infini 1 et 2.
    assert!(s.skill_open(3));
    s.skill = 3;
    for i in 0..3 {
        s.campaign_won(i, 1);
        s.record_win();
    }
    for n in 1..3 {
        s.endless_won(n, 2);
        s.record_win();
    }
    // Boutique : deux cosmétiques équipés ; des bonus utilisés en jeu, la Grue et Mélanger compris.
    for id in ["car_stripes", "crowd_caps"] {
        let it = cosmetics::ITEMS.iter().find(|i| i.id == id).unwrap();
        cosmetics::buy(&mut s, it).unwrap();
        cosmetics::equip(&mut s, it);
    }
    s.boosters[0] -= 2;
    s.boosters[1] -= 3;
    s.boosters[3] -= 1;
    s.boosters[4] -= 2;
    s.star_wallet -= 6;
    s.boosters[3] += 1;
    // Réglages.
    s.fast = true;
    s.symbols = false;
    s.music = false;
    s.no_vibrate = true;
    println!("TEMOIN={}", s.serialize_json());
}
```

Ce qu'elle contient : la difficulté choisie est Expert ; Normal, chapitres 1 et 2 finis et chapitre 3 jusqu'au
niveau 70 ; Facile, chapitre 3 ouvert par les étoiles du chapitre 2, niveaux 61 à 63 gagnés ; Difficile, 13
niveaux et l'Infini au 6 ; Expert, 3 niveaux et l'Infini au 3 ; 160 victoires ; les cinq bonus en réserve (3, 2,
5, 5, 3), la Grue et Mélanger déjà utilisés ; les conseils de la v0.6 vus (`hint`, `bonus_crane`,
`bonus_shuffle`) ; deux cosmétiques équipés ; des réglages changés.

## `save_v0.7.0.json`

Produite le 01/12/2026 par le code de la v0.7.0 (tag `v0.7.0`, commit `4c0d819`), avec le défi du jour : un test
temporaire ajouté à la fin de `src/save.rs`, dans un worktree détaché sur le tag, lancé par
`cargo test --bin bouchon temoin -- --nocapture`, puis retiré avec le worktree. Ce test :

```rust
#[cfg(test)]
mod temoin {
    use super::*;
    use crate::cosmetics;

    fn item(id: &str) -> &'static cosmetics::Item {
        cosmetics::ITEMS.iter().find(|i| i.id == id).unwrap()
    }

    #[test]
    fn temoin_v070() {
        let mut s = SaveData::default();
        s.lang = "it".into();
        s.mark_seen(TUTORIAL);
        // Normal : les trois chapitres finis (niveau 80 compris).
        s.skill = 1;
        for i in 0..80 {
            s.campaign_won(i, [3u8, 3, 2, 3][i % 4]);
            s.record_win();
        }
        for h in ["stars", "garage", "locked", "long", "groups", "barriers", "bench", "hint", "bonus_undo", "bonus_slot", "bonus_magnet", "bonus_crane", "bonus_shuffle"] {
            s.mark_seen(h);
        }
        // Difficile : chapitre 1 fini, chapitre 2 jusqu'au niveau 45 ; l'infini au 12.
        s.skill = 2;
        for i in 0..45 {
            s.campaign_won(i, [2u8, 3, 1][i % 3]);
            s.record_win();
        }
        for n in 1..12 {
            s.endless_won(n, 2);
            s.record_win();
        }
        // Expert ouvert : 6 niveaux.
        assert!(s.skill_open(3));
        s.skill = 3;
        for i in 0..6 {
            s.campaign_won(i, 2);
            s.record_win();
        }
        // Défi n° 1 (01/12/2026) : deux essais perdus, gagné au troisième avec Annuler (2 étoiles), puis
        // rejoué à l'entraînement pour 3 étoiles. Chaque victoire compte comme dans `play.rs`.
        assert!(s.defi_open());
        s.mark_seen("defi");
        let code = bouchon::defi::code(&bouchon::defi::level(1));
        for _ in 0..3 {
            s.defi_attempt(1);
        }
        assert_eq!(s.defi_won(1, 2, AID_UNDO, &code), (2, true));
        s.record_win();
        s.defi_attempt(1);
        assert_eq!(s.defi_won(1, 3, 0, &code), (1, false));
        s.record_win();
        // Boutique : les pois et les cœurs, équipés ; une Grue achetée. Bonus utilisés, Grue et Mélanger compris.
        for id in ["car_dots", "win_hearts"] {
            cosmetics::buy(&mut s, item(id)).unwrap();
        }
        s.boosters[3] -= 3;
        s.boosters[4] -= 4;
        s.boosters[0] -= 1;
        assert!(s.boosters[3] < MAX_BOOSTER);
        s.star_wallet -= cosmetics::BOOSTER_PRICE;
        s.boosters[3] += 1;
        assert!(s.boosters.iter().all(|&n| n <= MAX_BOOSTER));
        // Réglages : la musique coupée, les vibrations coupées.
        s.music = false;
        s.no_vibrate = true;
        s.skill = 2;
        println!("TEMOIN={}", s.serialize_json());
        println!("WINS={} WALLET={} EARNED={} CODE={code}", s.wins, s.star_wallet, s.stars_earned);
    }
}
```

Ce qu'elle contient : Difficile choisi, en italien ; Normal, les trois chapitres finis ; Difficile, chapitre 1 fini et chapitre 2
jusqu'au niveau 45, l'infini au niveau 12 ; Expert, 6 niveaux ; le défi n° 1 (01/12/2026) : trois essais,
gagné au troisième avec Annuler (2 étoiles), puis 3 étoiles à l'entraînement (code `c243`) ; 144 victoires,
423 étoiles à dépenser, 347 gagnées ; les pois et les cœurs équipés ; une Grue rachetée ; musique et
vibrations coupées.

Test : `v070_save_loads_without_loss`. Déjà à jour, elle se relit à l'identique.
