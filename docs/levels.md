# Niveaux : générateur, solveur, difficulté

Ce document explique d'où viennent les niveaux de *Bouchon !* : les trois campagnes (Facile,
Normal, Difficile) et le mode infini. Le code est dans `src/gen.rs` (générateur), `src/solver.rs`
(solveur et mesures) et `src/campaign.rs` (chargement des campagnes).

## Garantie

Chaque niveau livré, dans les trois campagnes comme en mode infini :

- passe `LevelDef::validate()` ;
- est **prouvé résoluble par `solver::solve()` avec ses seules places ouvertes**. Le solveur
  n'utilise aucun bonus : les places verrouillées ne sont jamais nécessaires, elles restent une
  marge de sécurité que le joueur peut ouvrir avec un bonus ;
- a une solution qui est rejouée dans le vrai moteur (`GameState`) et qui gagne.

Les tests vérifient tout cela à chaque `cargo test --lib`.

## Le solveur

`solve(level, node_budget)` renvoie `Solved(coups)`, `Unsolvable` ou `Unknown` (budget épuisé).
`solve_state(&state, budget)` fait la même chose depuis une partie en cours, bonus déjà utilisés
compris : le premier coup de la solution sert d'indice. `replay(level, coups)` rejoue une solution
dans le moteur.

Pour aller vite, le solveur travaille sur un modèle compact du jeu : des masques de 128 bits pour
les cases occupées et les véhicules restants, et la liste des véhicules garés. Un test compare ce
modèle au moteur, coup par coup, sur des centaines de niveaux aléatoires, et un autre compare le
solveur à l'ancien solveur naïf.

C'est une recherche en profondeur, avec trois accélérations :

- **Mémoire des impasses.** Un état déjà perdu n'est pas réexploré. Sa clé décrit les véhicules
  restants, la tête de file, et les places par (couleur, gabarit, passagers montés). L'ordre entre
  couleurs différentes ne compte pas, deux voitures identiques sont interchangeables.
- **Élagage exact.** Après l'embarquement, la couleur X de tête n'a aucun véhicule garé. Personne ne
  montera donc avant qu'un véhicule X se gare, et les places ne font que se remplir. Il faut un
  véhicule X qui tienne, avec tous ses bloqueurs directs et indirects, dans les places libres.
  Sinon, l'état est perdu. Les bloqueurs comprennent les voitures d'un garage dont la sortie barre
  la route.
- **Ordre des coups.** D'abord les véhicules libres de la couleur de tête, puis les bloqueurs du
  véhicule X le moins enfoui, puis les autres, dans l'ordre où leur couleur sera demandée.

Sur les niveaux générés, une solution sort en général en à peine plus de nœuds qu'il n'y a de
véhicules.

## Le générateur

`generate(&params, seed)` est déterministe : le même couple donne le même niveau sur toutes les
plateformes. Le générateur n'utilise ni chronomètre, ni ordre de table de hachage, ni fonction
mathématique variable. L'empreinte des 180 niveaux infinis (3 difficultés × 60) est identique en
natif et en WASM.

Une tentative se déroule ainsi :

1. **Disposition à rebours.** On pose les véhicules du dernier à sortir au premier. Chaque nouveau
   venu doit avoir sa voie de sortie libre de tout ce qui est déjà posé, mais il peut se poser sur
   la voie d'un autre, ce qui crée du blocage. Le graphe « A bloque B » est donc sans cycle : quoi
   que fasse le joueur, il reste toujours un véhicule qui peut sortir. Un garage ne bouge jamais :
   sa case ne doit se trouver sur la voie de personne. Un poids favorise les positions qui bloquent
   (profondeur de blocage).
2. **Couleurs.** Elles sont équilibrées. Les voitures des garages sont distribuées en tournant sur
   les couleurs, pour ne jamais cacher toute une couleur au fond d'un garage.
3. **Plan témoin.** On simule une partie et on écrit la file au fil du plan. Chaque passager écrit
   monte aussitôt dans le plus ancien véhicule garé de sa couleur, si bien que le plan reste
   valable dans le moteur, qui embarque dès que possible. Le plan garde au plus `hold` véhicules
   ouverts à la fois et entrelace leurs couleurs en paquets, comme les blocs de foule du genre.
   Cela oblige le joueur à garder ces couleurs garées ensemble. Parfois, le plan va déterrer une
   couleur absente du haut du parking : il gare ses bloqueurs, puis sert d'abord la couleur
   déterrée.
4. **Vérification.** Le solveur, avec un budget de 20 000 nœuds, puis la rejouée dans le moteur.
5. **Mesure et réglage, sur deux axes séparés.**
   - La note des joueurs simulés doit tomber dans `target_band(tightness)`. Elle dépend surtout de
     l'enfouissement : déterrages et blocages.
   - Le nombre minimal de places doit tomber dans `slot_band(tightness, places)`. Il dépend surtout
     de l'entrelacement : `hold`, la taille des paquets.
   - Pour les niveaux normaux et plus durs, l'anticipateur doit gagner au moins 60 % de ses
     parties.

   Hors cible, on corrige les réglages et on recommence : au plus 12 tentatives, dans une limite de
   travail comptée en nœuds de solveur. Si aucune tentative n'est prouvée, on assouplit les
   paramètres (moins de véhicules, moins serré), puis on rend un niveau de secours trivial : une
   rangée de voitures libres servies dans l'ordre. En pratique, sur 4 500 générations de test,
   aucune n'a eu besoin d'assouplir.

Les paramètres hors bornes sont ramenés dans les limites : grille d'au plus 128 cases, au plus
120 véhicules, de 1 à 8 places, au plus 8 couleurs. Les grilles restent lisibles sur un téléphone,
au plus 7×9. Une grille 8×10, moins dense, n'apparaît qu'en mode infini, un niveau sur dix à partir
du 45ᵉ.

## Les mesures de difficulté

`solver::difficulty(level, parties, graine)` renvoie un `Difficulty` :

| Champ | Sens |
|---|---|
| `random_win` | part des parties gagnées en touchant au hasard un véhicule libre |
| `greedy_win` | joueur glouton : un véhicule libre de la couleur de tête, sinon celui dont la couleur sera demandée le plus tôt ; 10 % de coups au hasard |
| `lookahead_win` | anticipateur : essaie chaque coup, regarde 2 coups plus loin en reconnaissant les impasses, joue le meilleur |
| `solver_nodes` | nœuds explorés par le solveur |
| `peak_slots`, `mean_slots` | occupation des places (pic et moyenne) le long de la solution trouvée |
| `min_slots` | plus petit nombre de places ouvertes qui suffit encore, c'est-à-dire le pic minimal possible ; la marge du niveau vaut `slots - min_slots` |
| `score` | `1 - (0,3 × random_win + 0,7 × greedy_win)`, de 0 (trivial) à 1 |

Un niveau **intéressant** est un niveau où le glouton échoue souvent alors que l'anticipateur gagne
presque toujours : il faut réfléchir, mais un peu de réflexion suffit.

Les bandes visées, pour une `tightness` t (avec 5 places ouvertes) :

- note : `0,05 + 0,8 t ± 0,12` ;
- `min_slots` : 1–2 pour t ≈ 0 (marge 3–4), 2–3 pour t ≈ 0,25, 3–4 pour t ≈ 0,5 (pic d'occupation
  de 3 ou 4 sur 5), 4–5 pour t ≥ 0,85 (marge 0–1).

## Les trois difficultés

`endless_params(n, skill)` et `campaign_params(n, skill)` suivent une rampe sur 40 niveaux, en dents
de scie : un pic tous les 5 niveaux, un gros pic tous les 10 (à partir du 20ᵉ en Difficile, du 30ᵉ en
Normal, jamais en Facile), et une respiration juste après chaque pic, plus lâche et avec une couleur
de moins.

| | Facile | Normal | Difficile |
|---|---|---|---|
| Grille (début → fin) | 4×5 → 6×7 | 4×5 → 7×9 | 4×6 → 7×9 |
| Couleurs | 2 → 4 (5 sur les pics) | 2 → 6 (7 sur les pics) | 3 → 6 (7 sur les pics) |
| Cases occupées | 40 → 50 % | 50 → 70 % | 55 → 75 % |
| Véhicules longs | 5 → 20 % | 10 → 30 % | 15 → 35 % |
| Garages | 1 au plus, 2–3 voitures | 2 au plus, 3–4 voitures | 2 au plus, 3–4 voitures |
| `tightness` | 0 → 0,2 (pics +0,12 / +0,2) | 0,25 → 0,6 (pics +0,2 / +0,3) | 0,5 → 0,75 (pics +0,12 / +0,18) |

Mesures moyennes des campagnes livrées (niveaux 4 à 40, 120 parties par joueur) :

| Campagne | Niveaux | Hasard | Glouton | Anticipateur | Places minimales |
|---|---|---|---|---|---|
| Facile | normaux (29) | 0,66 | 1,00 | 1,00 | 1,3 |
| Facile | difficiles (8) | 0,41 | 0,95 | 1,00 | 2,0 |
| Normal | normaux (29) | 0,23 | 0,83 | 1,00 | 2,4 |
| Normal | difficiles (6) | 0,16 | 0,65 | 0,99 | 3,0 |
| Normal | très difficiles (2) | 0,00 | 0,36 | 0,94 | 3,5 |
| Difficile | normaux (29) | 0,10 | 0,64 | 0,99 | 3,1 |
| Difficile | difficiles (5) | 0,03 | 0,49 | 0,96 | 3,6 |
| Difficile | très difficiles (3) | 0,00 | 0,41 | 0,90 | 4,0 |

En Facile, le jeu au hasard gagne souvent et les places restent peu occupées. En Difficile, le
glouton échoue nettement, l'anticipateur gagne presque toujours, et l'occupation des places
approche la limite.

Note : la densité de 60 à 80 % des cases (Normal et Difficile) suit la demande du projet ; la note
de recherche sur le genre conseillait plutôt 25 à 50 %. Facile reste entre 30 et 55 %.

## Les campagnes

Chaque campagne compte 40 niveaux (`campaign::CAMPAIGN_LEN`). Elles sont stockées dans
`assets/levels_easy.json`, `assets/levels_normal.json` et `assets/levels_hard.json`, des tableaux
JSON de `LevelDef` (nanoserde) embarqués avec `include_str!`. `campaign(skill)` les charge.

Les mécaniques arrivent dans le même ordre dans les trois campagnes :

- niveaux 1 à 3 : tutoriels faits main, identiques partout (`campaign::tutorial_levels()`) :
  1. deux voitures libres ;
  2. une voiture bloquée doit attendre ;
  3. la couleur de tête est enterrée et il faut garer un bloqueur ;
- niveau 6 : camionnettes ; bus à partir du 13 ;
- niveau 8 : 5 places ouvertes et 2 verrouillées (avant : 4 ouvertes, aucune verrouillée) ;
- niveau 11 : premier garage, avec 2 voitures ; jamais plus de 4 voitures par garage ;
- tous les 5 niveaux : un niveau difficile (`tier` 1), et `tier` 2 aux niveaux 30 et 40 (et 20 en
  Difficile) ; le niveau suivant est une respiration.

### Régénérer les campagnes

```sh
cargo run --release --example genlevels
```

Pour chaque niveau, l'outil génère 12 candidats avec des graines fixes, ce qui rend les fichiers
reproductibles. Il mesure chacun avec `difficulty()` et garde le plus proche des cibles : note au
centre de sa bande, `min_slots` dans sa bande, anticipateur au moins à 70 %. Il réécrit ensuite
les trois fichiers et affiche un tableau par niveau : paramètres, voitures/camionnettes/bus,
garages, places, passagers, densité, mesures. Il faut environ 20 secondes.

Pour changer la progression, modifier `campaign_params` ou les courbes (`curve`) dans `src/gen.rs`,
relancer l'outil, puis `cargo test --lib`.

## Le mode infini

```rust
let level = gen::generate(&gen::endless_params(n, skill), graine);
```

Pour qu'un même niveau soit reproductible, la graine doit dériver de `n` (et du profil si l'on
veut). Temps mesurés sur 900 générations par difficulté (niveaux 1 à 60, 15 graines chacun), dans
le module WASM en `--release` sous Node : moyenne 0,4 / 8,8 / 7,6 ms, pire cas 5 / 70 / 55 ms
(Facile / Normal / Difficile). C'est largement sous le budget de 300 ms. En natif, c'est environ
1,5 fois plus rapide.

## Tests

```sh
cargo test --lib                     # tout, y compris les trois campagnes
cargo test --release --lib -- --nocapture   # idem, avec les temps du mode infini (vérifiés < 300 ms)
cargo test --release --lib calibrate -- --ignored --nocapture   # rapport de calibrage complet
```
