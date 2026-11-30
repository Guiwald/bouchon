# Outils de l'étude « la variété des Tournées » (30/11/2026)

- `etude_variete.rs` : l'exemple Rust des bots. Pour chaque run, il génère les 8 niveaux dans le témoin (la rampe seule) et dans chacun des six quartiers, puis mesure l'anticipateur (200 parties) sur le niveau et sur ses variantes : une place de plus, sans ses barrières, ses groupes séparés, ses groupes de 3 coupés en 2 + 1, et ces levées avec une place de plus. Il note aussi ce que le joueur voit : véhicules, garages, groupes, barrières.
  - Il a tourné sur la **v0.3.2** (code inchangé depuis `13fdef8`). Pour le relancer, le copier dans `examples/_etude_variete.rs` (ne pas le commiter là), puis :
    - `cargo run --release --example _etude_variete -- variete.csv 400` : les quartiers du plan, toutes les variantes (33 min sur 10 fils, machine chargée) ;
    - `cargo run --release --example _etude_variete -- variete_pur.csv 200 0 200 pur base` : les quartiers « purs », niveaux de base seuls (10 min) ;
    - `cargo run --release --example _etude_variete -- variete_gz.csv 160 0 200 gz` : la configuration recommandée, garages réservés à la Zone (10 min).
  - Les graines sont celles de `../../meta/mesures.md` : mêmes niveaux, comparaisons appariées. Les CSV (5,9 Mo, 0,9 Mo et 2,5 Mo) ne sont pas gardés : ils se refont à l'identique.
- `analyse_variete.py` : ce qui est **mesuré** (parties A1 à A7). Sorties : `resultats_mesures.txt`, `resultats_mesures_purs.txt`, `resultats_mesures_gz.txt`.
- `paires.py` : les paires de reliques de ligne qui peuvent se lier sur un même niveau. Sortie : `resultats_paires.txt`.
- `modele_variete.py` : ce qui est **modélisé** (le tirage, les politiques de choix, les tickets).
  - Sans option : la première version de la proposition (`f668d69`). Sortie : `resultats_modele.txt`, avec `sensibilite.py` (`python3 -I sensibilite.py variete.csv .`).
  - `--v2` : la proposition révisée, sur `variete_gz.csv`. Options `--facteur=`, `--point=` et `--commun=` pour la sensibilité. Sortie : `resultats_modele_v2.txt`.
- Lancer Python avec `-I` ; aucune dépendance hors de la bibliothèque standard.
