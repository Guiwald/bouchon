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
   - La part des parties gagnées par l'anticipateur doit tomber dans la bande `GenParams::look`
     (voir plus bas). En Facile, c'est l'ancienne règle : au moins 60 % au-delà d'une `tightness` de
     0,3. Trop facile, on serre les réglages ; trop dur, la pénalité suffit à écarter la tentative.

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
assez souvent : il faut réfléchir, et réfléchir paie.

**Leçon de la v0.1.** Les campagnes de la v0.1 visaient un anticipateur gagnant presque toujours
(0,90 à 1,00). Le premier joueur humain a fini la campagne Difficile en la trouvant « assez facile »,
et la Normale « très facile ». Un joueur qui réfléchit joue au moins aussi bien que l'anticipateur :
la note `score` (hasard et glouton) ne suffit pas à régler un niveau dur. Depuis la v0.2, Normal et
Difficile visent une bande sur `lookahead_win` (`gen::look_band`).

Les bandes visées, pour une `tightness` t (avec 5 places ouvertes) :

- note : `0,05 + 0,8 t ± 0,12` ;
- `min_slots` : 1–2 pour t ≈ 0 (marge 3–4), 2–3 pour t ≈ 0,25, 3–4 pour t ≈ 0,5 (pic d'occupation
  de 3 ou 4 sur 5), 4–5 pour t ≥ 0,85 (marge 0–1).

## Les quatre difficultés

`endless_params(n, skill)` et `campaign_params(n, skill)` suivent une rampe sur 40 niveaux, en dents
de scie : un pic tous les 5 niveaux, un gros pic tous les 10 (à partir du 20ᵉ en Difficile, du 30ᵉ en
Normal, jamais en Facile), et une respiration juste après chaque pic, plus lâche et avec une couleur
de moins.

| | Facile | Normal | Difficile | Expert |
|---|---|---|---|---|
| Grille (début → fin) | 4×5 → 6×7 | 4×5 → 7×9 | 4×6 → 7×9 | 5×6 → 7×9 |
| Couleurs | 2 → 4 (5 sur les pics) | 2 → 6 (7 sur les pics) | 3 → 6 (7 sur les pics) | 4 → 7 |
| Cases occupées | 40 → 50 % | 50 → 70 % | 55 → 75 % | 60 → 75 % |
| Véhicules longs | 5 → 20 % | 10 → 30 % | 15 → 35 % | 20 → 40 % |
| Garages | 1 au plus, 2–3 voitures | 2 au plus, 3–4 voitures | 2 au plus, 3–4 voitures | 2 au plus, 3–4 voitures |
| Places (à partir du niveau 8) | 5 ouvertes + 2 cadenassées | idem | idem | **4 ouvertes + 3 cadenassées** |
| `tightness` | 0 → 0,2 (pics +0,12 / +0,2) | 0,45 → 0,85 (pics +0,1 / +0,15) | 0,7 → 0,95 (pics +0,05) | 0,85 → 0,95 |
| Anticipateur visé, niveaux normaux | ≥ 0,6 si `tightness` ≥ 0,3 | 0,9 → 0,72, ± 0,1 | 0,7 → 0,45, ± 0,1 | 0,5 → 0,3, ± 0,08 |
| Écart des pics (difficile / très difficile / respiration) | – | −0,15 / −0,25 / +0,1 | −0,15 / −0,25 / +0,15 | −0,12 / −0,18 / +0,1 |
| Gros pics (tous les 10 niveaux) | jamais | dès le 30ᵉ | dès le 20ᵉ | dès le 10ᵉ |

Mesures moyennes des campagnes livrées (niveaux 4 à 40, 120 parties par joueur). Facile n'a pas
changé depuis la v0.1 ; Normal et Difficile sont ceux de la v0.2 :

| Campagne | Niveaux | Hasard | Glouton | Anticipateur | Places minimales |
|---|---|---|---|---|---|
| Facile | normaux (29) | 0,66 | 1,00 | 1,00 | 1,3 |
| Facile | difficiles (8) | 0,41 | 0,95 | 1,00 | 2,0 |
| Normal | normaux (29) | 0,13 | 0,48 | 0,85 | 3,3 |
| Normal | difficiles (6) | 0,03 | 0,28 | 0,72 | 3,5 |
| Normal | très difficiles (2) | 0,00 | 0,08 | 0,54 | 4,5 |
| Difficile | normaux (29) | 0,04 | 0,18 | 0,60 | 3,7 |
| Difficile | difficiles (5) | 0,01 | 0,10 | 0,47 | 3,8 |
| Difficile | très difficiles (3) | 0,00 | 0,06 | 0,32 | 4,0 |
| Expert | normaux (29) | 0,00 | 0,11 | 0,43 | 3,6 (sur 4) |
| Expert | difficiles (4) | 0,00 | 0,04 | 0,25 | 4,0 (sur 4) |
| Expert | très difficiles (4) | 0,00 | 0,06 | 0,21 | 3,5 (sur 4) |

Pour comparer, la v0.1 donnait en Difficile (niveaux normaux) : glouton 0,64, anticipateur 0,99 ; et
en Normal : glouton 0,83, anticipateur 1,00. La nouvelle campagne Normale est donc déjà plus dure que
l'ancienne Difficile.

Le joueur a plus de marge que le solveur : 2 places verrouillées qu'un bonus peut ouvrir, et les
bonus Annuler et Aimant. Un niveau dont la marge mesurée est nulle en garde donc 1 ou 2 en pratique.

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

On peut ne régénérer qu'une partie : `cargo run --release --example genlevels normal hard`.

Pour chaque niveau, l'outil génère des candidats avec des graines fixes, ce qui rend les fichiers
reproductibles : 12 en Facile, 160 en Normal et en Difficile, 240 en Expert, mesurés en parallèle. Il mesure chacun
avec `difficulty()` et garde le plus proche des cibles. En Facile : note au centre de sa bande,
`min_slots` dans sa bande, anticipateur au moins à 70 %. En Normal et en Difficile : anticipateur
dans sa bande (`GenParams::look`) et près de son centre, puis `min_slots` assez haut. Il réécrit
ensuite les fichiers demandés et affiche un tableau par niveau : paramètres,
voitures/camionnettes/bus, garages, places, passagers, densité, mesures avec la bande visée. Il faut
moins d'une minute.

Pour changer la progression, modifier `campaign_params` ou les courbes (`curve`, `look_band`) dans
`src/gen.rs`, relancer l'outil, puis `cargo test --lib`. **Monter ensuite la version de la campagne
régénérée** dans `campaign::CAMPAIGN_VERSION` : la sauvegarde efface alors la progression de cette
campagne-là, dont les étoiles se rapportaient aux anciens niveaux.

`cargo test --release --lib probe_hardness -- --ignored --nocapture` montre ce que la construction
brute donne quand on la pousse au maximum, sans sélection : utile pour savoir si une cible est
atteignable avant de la demander.

## Le mode infini

```rust
let level = gen::generate(&gen::endless_params(n, skill), graine);
```

Pour qu'un même niveau soit reproductible, la graine doit dériver de `n` (et du profil si l'on
veut). Le mode infini démarre plus loin sur la rampe : 5 niveaux d'avance en Normal, 12 en
Difficile, 20 en Expert. Son niveau 1 ressemble ainsi au niveau 9, 16 ou 24 de la campagne.

Mesures du mode infini (graines du jeu, 200 parties par joueur) :

| | Niveaux 1–10 | 11–20 | 21–40 | 41–60 |
|---|---|---|---|---|
| Normal : glouton / anticipateur | 0,61 / 0,95 | 0,59 / 0,94 | 0,23 / 0,74 | 0,19 / 0,73 |
| Difficile : glouton / anticipateur | 0,27 / 0,85 | 0,19 / 0,63 | 0,08 / 0,55 | 0,07 / 0,45 |
| Expert : glouton / anticipateur | 0,08 / 0,44 | 0,04 / 0,34 | 0,02 / 0,38 | 0,02 / 0,32 |

Le générateur ne mesure l'anticipateur que sur 12 parties : la bande est visée de plus loin qu'en
campagne, et environ la moitié des niveaux tombent exactement dedans.

Temps de génération en natif (`timing_sweep` : niveaux 1 à 60, 25 graines chacun, sur un Mac
Apple Silicon) : moyenne 0,2 / 8,6 / 11,1 ms, pire cas 3 / 38 / 48 ms (Facile / Normal /
Difficile). Le module WASM est environ 1,5 fois plus lent : largement sous le budget de 300 ms.

## Le par et les étoiles

Chaque niveau porte un **par** (`LevelDef::par`) : le plus petit nombre de places occupées en même
temps qui suffit pour gagner, d'après le solveur (`gen::compute_par`). En campagne, il est calculé
hors ligne avec un budget de 300 000 nœuds (`cargo run --release --example genlevels -- --par`
le recalcule sans toucher aux niveaux) ; en mode infini, à la génération, avec 6 000 nœuds (c'est
alors une borne haute, toujours atteignable).

En jeu, l'occupation se mesure comme dans le solveur : avant chaque coup, les embarquements possibles
sont faits, puis on compte les places prises après le coup. Un joueur rapide n'est donc pas pénalisé
par les animations. ★★★ demande de ne jamais dépasser le par, sans bonus.

## Tests

```sh
cargo test --lib                     # tout, y compris les trois campagnes
cargo test --release --lib -- --nocapture   # idem, avec les temps du mode infini (vérifiés < 300 ms)
cargo test --release --lib calibrate -- --ignored --nocapture   # rapport de calibrage complet
```
