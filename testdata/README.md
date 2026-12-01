# Sauvegardes témoins

Sauvegardes produites par le code d'une version publiée, pour vérifier qu'une version plus récente les
charge sans rien perdre (critère « Sauvegarde » de `docs/v1.0.md`, §3). Elles ne s'écrivent pas à la main.

## `save_v0.4.2.json`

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
