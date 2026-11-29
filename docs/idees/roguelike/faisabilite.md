# Faisabilité technique d'une direction « roguelike »

Cette étude part du code de la v0.3.1. Elle dit ce que le moteur, le générateur, le solveur, la sauvegarde et l'interface permettent déjà, ce qu'il faudrait construire, et à quel prix. Les idées de design viennent d'ailleurs ; ici, on vérifie qu'elles tiennent dans le code.

Les chiffres sont **mesurés sur un Mac M1 Max**, en natif, compilé en `--release`, sur un seul fil sauf mention contraire. La méthode est en annexe. Les exemples jetables qui ont servi aux mesures ont été supprimés ; l'annexe permet de les refaire.

## En bref

1. **Générer une run ne pose pas de problème technique.** `GenParams` couvre déjà tous les réglages (taille, couleurs, places, garages, groupes, barrières). Sur 3 000 générations de stress, la preuve a tenu à 100 %. Le pire cas mesuré est de 136 ms sur ordinateur ; le pire cas théorique, de l'ordre de 0,5 s. Sur un téléphone d'entrée de gamme, on peut s'attendre (estimation) à 0,5–1,5 s au pire : il faut générer hors du chemin critique.
2. **Le générateur recale la difficulté tout seul.** Une contrainte passée par `GenParams` change la forme du niveau, presque pas sa difficulté. Avec une place ouverte de moins, l'anticipateur ne perd que 0,06 en Difficile et 0,04 en Expert. Pour qu'un modificateur pèse, la run doit fixer **elle-même** la bande visée (`GenParams::look`). Le générateur la suit à peu près : 0,77 obtenu pour une bande de 0,75 à 0,85.
3. **La garantie reste gratuite** pour deux familles : les transformations avant génération (a) et les ressources qui ne font que donner de la marge (b). Une relique « +1 place ouverte » est énorme : l'anticipateur passe de 0,59 à 0,81 en Difficile, et de 0,34 à 0,71 en Expert. Tout nouveau verbe (c) coûte L dès que le solveur doit le jouer.
4. **Avec les taux du mode infini, une run est presque ingagnable.** Une run de 10 niveaux à une seule vie : 0,3 % de réussite pour l'anticipateur en Difficile, 0 % en Expert. Pour viser 50 % de réussite avec 2 à 3 échecs permis, il faut des niveaux à 0,72–0,78 par niveau, la bande du Normal. Les bots règlent cela hors ligne en quelques secondes.
5. **Le gros du travail est dans l'application, pas dans le cœur.** `play.rs` lit 13 fois la réserve globale de bonus. Recommencer, l'indice et « Reprendre là » sont gratuits et contournent tout risque. Il faut aussi un `PlayKind` de plus et trois écrans. La sauvegarde se fait sous une clé à part ; nanoserde a été vérifié pour cet usage.
6. **La plus petite tranche jouable ne touche ni `logic.rs` ni `solver.rs`** (voir §7).

---

## 1. Générer une run à la volée

### Ce que fait déjà le mode infini

- **Paramètres.** `endless_params(n, skill)` (`src/gen.rs:311`) calcule une progression `k` de 0 à 1 (`endless_progress`, `src/gen.rs:353`). L'Expert démarre 20 niveaux plus loin sur la rampe. Il la plafonne à 40 niveaux, puis appelle `shape` (`src/gen.rs:193`), qui interpole la courbe de la difficulté (`curve`, `src/gen.rs:131`) :
  - grille, couleurs et densité ;
  - part de véhicules longs et de bus ;
  - garages, `tightness` ;
  - places : 5 + 2, ou 4 + 3 en Expert (`src/gen.rs:235-236`) ;
  - bande de l'anticipateur (`look_band`, `src/gen.rs:255`).
- **Montée.** Elle suit des dents de scie : `role` (`src/gen.rs:287`) place un pic tous les 5 niveaux et une respiration après. Les garages ont leur propre calendrier (`src/gen.rs:316-330`). Une grille 8×10 moins dense apparaît un niveau sur dix à partir du 45ᵉ (`src/gen.rs:332-336`).
- **Mécaniques.** `endless_mechanics` (`src/gen.rs:395`) choisit les groupes, les barrières et `k` à partir de `(n, skill)` seulement, avec un niveau de présentation pour chacune (`src/gen.rs:383`). Un niveau en a au plus 2, garages compris.
- **Graine.** `endless_seed(n, skill)` (`src/main.rs:81`), puis `generate` en direct, sur le fil principal, au lancement du niveau (`src/main.rs:92-96`).

### Ce qu'il faut pour une suite à paramètres choisis

Presque rien côté générateur : tous les réglages sont des champs publics de `GenParams` (`src/gen.rs:51-80`). `sanitize` (`src/gen.rs:1399`) les borne.

| Réglage | Champ | Borne du modèle (`sanitize`) | Borne de l'écran | Remarque |
|---|---|---|---|---|
| Taille | `w`, `h` | w ≤ 10, h ≤ 12, w·h ≤ 128 | 7×9 lisible, 8×10 toléré | recalculer `vehicles` ensuite (voir plus bas) |
| Couleurs | `colors` | ≤ 8 (`MAX_COLORS`) | palette et formes : 8 (`src/gfx.rs:19`, `src/play.rs:2341`) | |
| Places | `slots`, `locked` | ouvertes 1 à 8, total ≤ 8 (`MAX_SLOTS`, `src/solver.rs:184`) | **7 places au plus** : 8 × 90 px + 7 × 8 px = 776 px > 720 (`src/play.rs:133-137`) | une 8ᵉ place demande des places plus étroites |
| Garages | `garages`, `garage_cars` | ≤ 4 garages, ≤ 6 voitures | | **perdus en silence** quand la grille est pleine (voir les mesures) |
| Groupes | `grouped` | ≤ 2 couleurs | | |
| Barrières | `barriers`, `barrier_k` | ≤ 2, k de 1 à 3 | | k baisse si le témoin ne le permet pas |
| File plus longue | `vehicles`, `long_ratio`, `bus_share` | ≤ 120 véhicules ; file en `u16` | 9 rangées de foule, environ 600 personnes | la file vaut la somme des capacités |
| Difficulté | `tightness`, `look` | 0 à 1 | | **à fixer par la run** (voir §2) |
| Affichage | `tier` | 0 à 2 | bandeau « difficile » | |

Il manque trois choses, toutes de taille S :

1. **Un constructeur public.** `shape` et `set_density` sont privés (`src/gen.rs:193`, `src/gen.rs:279`). Changer `w`, `h` ou `garages` sans recalculer `vehicles` donne une densité fausse. Pour mesurer, il a fallu recopier `set_density` dans l'exemple. Il faut une `pub fn` qui construit les paramètres d'une run, sans toucher à `endless_params`, dont les tests figent la sortie.
2. **Vérifier ce qui a été livré.** `layout` abandonne un garage qui ne trouve pas de case (`src/gen.rs:992` et `src/gen.rs:1025-1027`), sans le signaler. Mesuré sur 200 graines :
   - 4 % des niveaux Expert n = 37 perdent leur unique garage ;
   - 20 % avec 4 garages demandés ;
   - 28 % avec « bus partout ».

   Une relique « un garage de plus » doit relire le `LevelDef`, puis regénérer ou ajuster.
3. **Une graine par niveau de run.** Le mieux est de la tirer de `(graine de run, index)`. `mix` est privée (`src/gen.rs:1466`), mais on la recopie en deux lignes. Si les paramètres dépendent des choix du joueur, une même graine donne des niveaux différents selon les choix (voir §4).

### Temps de génération mesurés

**Référence : le test existant** `timing_sweep` (niveaux 1 à 60 du mode infini, 25 graines, minimum de 3 mesures), relancé pour cette étude :

| Difficulté | Moyenne | Pire | Assouplissements (étape ≥ 1) | Cibles atteintes |
|---|---|---|---|---|
| Facile | 0,7 ms | 8,0 ms | 1 sur 1 500 | 901/1 500 |
| Normal | 11,2 ms | 43,2 ms | 0 | 736/1 500 |
| Difficile | 15,0 ms | 70,5 ms | 0 | 845/1 500 |
| Expert | 8,2 ms | 38,8 ms | 0 | 1 030/1 500 |

**Stress : paramètres de run.** 200 graines par configuration, une seule mesure par graine. Chaque niveau a été re-prouvé ensuite par `solve(niveau, 200 000)`.

| Configuration | p50 | p95 | max | Pénalité > 0 | Garage perdu | Preuve |
|---|---|---|---|---|---|---|
| Réf. Expert n = 37 (1 couleur groupée) | 9,3 ms | 26,7 | 32,2 | 24 % | 4 % | 200/200 |
| Réf. Expert n = 40 (gros pic, 2 barrières k = 3, 2 garages) | 6,6 | 16,9 | 31,7 | 36 % | 8 % | 200/200 |
| Réf. Difficile n = 54 | 17,9 | 34,5 | 44,3 | 36 % | 7 % | 200/200 |
| Expert 37, 3 places ouvertes | 7,1 | 17,6 | 30,3 | 28 % | 6 % | 200/200 |
| Expert 37, 2 places ouvertes | 3,1 | 7,4 | 13,0 | 25 % | 8 % | 200/200 |
| Difficile 37, 6 places ouvertes | 30,4 | 44,4 | 78,7 | 49 % | 5 % | 200/200 |
| Expert 37, 7 places ouvertes | 24,8 | 41,1 | 65,4 | 73 % | 6 % | 200/200 |
| Difficile 8×10, 8 couleurs, 8 places ouvertes | 30,8 | 48,0 | **136,3** | 70 % | 7 % | 200/200 |
| Expert 37, 8 couleurs | 9,4 | 22,7 | 31,8 | 35 % | 4 % | 200/200 |
| Expert 37, une couleur de moins | 11,5 | 30,5 | 49,2 | 24 % | 6 % | 200/200 |
| Expert 37, 2 couleurs groupées + 2 barrières k = 3 | 4,8 | 10,5 | 25,3 | 43 % | – | 200/200 |
| Expert 37, bus partout (file longue) | 8,5 | 24,2 | 40,2 | 34 % | 28 % | 200/200 |
| Expert 8×10, densité 0,7 | 16,9 | 38,4 | 49,1 | 31 % | 3 % | 200/200 |
| Expert 37, 4 garages × 4 voitures | 10,7 | 30,3 | 36,2 | 13 % | 20 % | 200/200 |
| Expert, tout à la fois (8×10, 8 couleurs, 3 places, 2 groupées, 2 barrières k = 3, 3 garages) | 9,5 | 26,6 | 82,3 | 36 % | 12 % | 200/200 |

Ce qu'on en tire :

- **La preuve tient toujours.** Il n'y a eu aucun niveau de secours (étape 3) sur 3 000 générations, et un seul assouplissement. Le plan témoin construit un niveau gagnable par construction ; le solveur le confirme en peu de nœuds.
- **Les places ouvertes coûtent le plus.** Avec 6 à 8 places, l'espace de recherche grandit : p50 de 25 à 31 ms, pire cas de 136 ms. Moins de places, c'est plus rapide.
- **La qualité baisse hors des réglages prévus.** Avec 6 à 8 places, la pénalité dépasse 0 dans 49 à 73 % des niveaux. `slot_band` et les bandes n'ont pas été calibrées pour ce nombre de places. Le niveau reste prouvé, mais il tombe moins souvent dans sa cible de difficulté.
- **Pire cas théorique.** `WORK_BUDGET` ne coupe la boucle que si une tentative a déjà réussi (`src/gen.rs:636`). Si aucune n'est prouvée, on paie 12 tentatives × 20 000 nœuds, sur 3 étapes, soit environ 720 000 nœuds. Le solveur fait 0,53 à 0,75 µs par nœud (mesuré sur 7 recherches qui épuisent un budget de 200 000 nœuds). Cela donne **environ 0,45 s** en natif. Ce cas n'a jamais été observé sur plus de 9 000 générations.

### En WASM et sur téléphone

- **WASM (mesuré).** On a fait le même travail en natif et en WASM : 200 niveaux, 4 familles de paramètres de run. Le module est compilé comme la version web (`--release`, `wasm32-unknown-unknown`) et exécuté sous Node 22 (moteur V8, celui de Chrome) :
  - natif : 3 284 ms ;
  - WASM : 6 494 ms (meilleur de 3), soit **un facteur 2,0**.

  `docs/levels.md` annonce 1,5 ; les autres navigateurs n'ont pas été mesurés.
- **Téléphone (estimation, pas une mesure).** Un Android d'entrée de gamme (cœurs Cortex-A53 ou A55) calcule à peu près 4 à 10 fois moins vite qu'un M1 Max sur un cœur ; ce facteur vient d'ordres de grandeur connus, pas d'un essai. Certains de ces téléphones font tourner un système 32 bits (à vérifier sur l'appareil visé). Ils utilisent alors la cible `armv7-linux-androideabi` (`Cargo.toml`, `build_targets`). Sur cette cible, chaque opération sur les masques `u128` du solveur se fait en quatre mots de 32 bits : il faut compter un peu plus. Cela donne :

| | Ordinateur (mesuré) | Téléphone d'entrée de gamme (estimé) |
|---|---|---|
| Niveau courant (p50) | 10–30 ms | 0,05–0,3 s |
| Pire cas observé, réglages du jeu | 70 ms | 0,3–0,7 s |
| Pire cas observé, réglages extrêmes | 136 ms | 0,5–1,4 s |
| Pire cas théorique | ~0,45 s | 2–5 s |
| Même chose dans le navigateur du téléphone | × 2 | × 2 |

- **Repère.** Le jeu livré fait déjà des calculs de cet ordre sur le fil principal ; personne ne les a chronométrés sur un téléphone :
  - l'indice : `solve_state` à 300 000 nœuds (`src/play.rs:592`) ;
  - la frise de défaite : environ 7 recherches à 50 000 nœuds (`src/play.rs:1129-1145`).
- **Conséquence.** Une run doit générer **hors du chemin critique** :
  - après le choix entre deux niveaux, derrière une transition qui affiche d'abord une image ;
  - ou pendant le niveau précédent : un `std::thread` sur Android natif. Macroquad n'a pas de fil en WASM ; il faudrait alors découper le générateur en étapes, ce qui est un gros chantier.

  Il ne faut pas générer trois niveaux candidats pour un écran de choix : on montre les paramètres, puis on génère le niveau choisi. Une brique S, un écran de mesure en debug, remplacerait ces estimations par des chiffres.

---

## 2. Modificateurs de run et garantie de résolubilité

### Les critères qui classent un modificateur

1. **Pouvoir facultatif ou contrainte.** Un pouvoir que le joueur peut ne pas utiliser laisse valable la preuve « sans rien ». Une contrainte doit passer par le générateur (famille a), ou le niveau doit être re-prouvé.
2. **L'état après usage tient-il dans le modèle ?** Si `Model::from_state` (`src/solver.rs:282`) sait le représenter, l'indice, la frise et « Reprendre là » restent justes. C'est le cas de + Place, grâce à `unlocked`, et de l'Aimant, grâce à `queue_order`. Sinon, il faut toucher :
   - la clé (`src/solver.rs:699-714`) : il reste 28 bits libres sur 128 ;
   - `feasible` (`src/solver.rs:639`) : son exactitude suppose que les places ne font que se remplir ;
   - `Solve::Solved(Vec<usize>)` (`src/solver.rs:25`) et `replay` ;
   - les bots ;
   - les deux tests différentiels (`src/solver.rs:1190`, `src/solver.rs:1253`).
3. **Ressource portée d'un niveau à l'autre.** « Prouvé avec ce que tu portes » devient une propriété de la run, pas du niveau. Un niveau généré après les choix dépend de l'inventaire : une graine partagée ou le défi du jour ne donnent plus le même niveau à tous, sauf si l'inventaire est fixé (série « Service de 5 »).

### Ce que le générateur fait d'un modificateur (mesuré)

Il recale la difficulté. On a simulé 40 runs de 10 niveaux et mesuré l'anticipateur sur 40 parties par niveau :

| | Base | Même niveau, +1 place ouverte | Une place de moins, niveau regénéré |
|---|---|---|---|
| Difficile | 0,59 | **0,81** | 0,53 |
| Expert | 0,34 | **0,71** | 0,30 |

On a aussi posé la même place en moins **après coup**, sur 80 niveaux déjà générés, puis re-prouvé chaque niveau avec 200 000 nœuds :

| | Encore gagnables | Perdus | Inconnus | Anticipateur des gagnables | Temps de preuve |
|---|---|---|---|---|---|
| Difficile | 61/80 | 15 | 4 | 0,53 → 0,21 | p50 0,35 ms, max 129 ms |
| Expert | 8/80 | 72 | 0 | 0,38 → 0,10 | p50 1,06 ms, max 44 ms |

Et en imposant la bande de l'anticipateur (80 graines par ligne) :

| Paramètres | Bande imposée | Anticipateur obtenu | Dans la bande ± 0,05 | Génération |
|---|---|---|---|---|
| Difficile n = 21 à 40 | 0,75–0,85 | 0,77 | 45/80 | p50 16,5 ms, max 47 |
| Expert n = 21 à 40 | 0,70–0,80 | 0,70 | 38/80 | p50 12,0 ms, max 35 |
| Difficile n = 21 à 40 | 0,88–0,98 | 0,84 | 50/80 | p50 19,3 ms, max 38 |

Ce qu'on en retient :

- Une contrainte passée **avant** la génération ne fait presque rien à la difficulté. Elle change le *genre* de niveau.
- Une contrainte posée **après** la génération mord fort, mais elle doit être re-prouvée. Elle échoue souvent en Expert, où la marge est déjà nulle.
- C'est la bande `look` qui règle la difficulté, et la run doit la choisir.

### Famille (a) : transformer les paramètres ou le niveau avant de prouver

La garantie reste **« prouvé sans rien »**, avec la règle modifiée.

| Exemple | Où | Coût | Remarque |
|---|---|---|---|
| Une place ouverte de plus ou de moins | `GenParams::slots`, `locked` | S | 7 places au plus à l'écran ; bandes non calibrées au-delà de 5 places ouvertes |
| Une couleur de moins ou de plus | `colors` (≤ 8) | S | |
| Grille plus grande | `w`, `h` | S | recalculer `vehicles` ; lisibilité au-delà de 7×9 |
| Garages en plus | `garages`, `garage_cars` | S | relire le niveau : garages perdus en silence |
| Groupes, barrières, k plus grand | `grouped`, `barriers`, `barrier_k` | S | la règle « au plus 2 mécaniques » est une décision de design, pas une limite du code |
| File plus longue | plus de véhicules longs (`long_ratio`, `bus_share`) | S | |
| Niveau plus dur ou plus doux | `look`, `tightness`, `tier` | S | c'est le vrai levier (voir plus haut) |
| Malédiction posée après coup (une place de moins, re-prouvée) | `LevelDef` puis `solve` | S | regénérer en cas d'échec : 24 % des cas en Difficile, 90 % en Expert |
| Capacité d'un type de véhicule (ex. la voiture à 5) | aujourd'hui codée en dur | M | voir ci-dessous |

La capacité est le seul modificateur (a) qui touche le cœur. `Kind::capacity` est figée (`src/logic.rs:110-116`). Il faudrait un champ `#[nserde(default)]` dans `LevelDef`, lu :

- par `validate` (`src/logic.rs:316-333`) ;
- par `GameState` ;
- par `Model::from_state` (`src/solver.rs:386`) ;
- par `split` (`src/gen.rs:918-930`), qui suppose 4, 6 et 10.

Deux limites existent :

- le siège perdu tient sur 11 bits (`0x7FF`, `src/solver.rs:356` ; `r > 10`, `src/logic.rs:922`) : capacité ≤ 10 ;
- la clé range le remplissage sur 4 bits : capacité ≤ 15.

La preuve reste gratuite, puisque le générateur passe par le modèle.

### Famille (b) : ressources sans effet sur la preuve

La garantie reste **« prouvé sans rien »** ; ce que porte le joueur ne lui donne que de la marge.

| Exemple | Où | Coût | Remarque |
|---|---|---|---|
| Charges d'Annuler, + Place, Aimant propres à la run | `play.rs` lit la réserve et les seuils globaux en direct à 13 endroits (`src/play.rs:581`, `1103`, `1153`, `1164`, `1186-1187`, `1198-1200`, `1243`, `1915-1929`, `2039`) | M | une réserve de run à la place de la réserve globale |
| « +1 place ouverte » pour toute la run | une place cadenassée du `LevelDef` devient ouverte avant `Play::new` | S | mesuré : +0,22 (Difficile) et +0,37 (Expert) d'anticipateur ; à doser |
| Cœurs, patience, score, monnaie de run | état de run | S | |
| Charges de « Reprendre là », d'indice | `find_no_return`, `compute_hint` existent | S | à conditionner (voir §6) |

Ces bonus laissent un état que le modèle représente : `unlock_slot` (`src/logic.rs:981`) et `magnet` (`src/logic.rs:1002`) agissent sur `GameState`, et `solve_state` repart de là (`src/solver.rs:43`). L'indice et la frise restent donc justes après usage.

### Famille (c) : nouveaux coups ou règles en cours de partie

Le coût dépend d'une question : **le solveur doit-il jouer ce coup ?**

| Exemple | Facultatif (le solveur ne le joue pas) | Joué par le solveur (« prouvé avec ce que tu portes ») |
|---|---|---|
| Marche arrière : renvoyer au parking un véhicule garé vide | **M** : nouveau coup dans `GameState`, Annuler, interface. L'état reste représentable (le véhicule redevient `Lot`). Prouvé sans rien. | **L** : coups typés au lieu de `Vec<usize>`, `replay`, charges dans la clé, `feasible` à revoir (une place peut se vider sans départ), bots, tests différentiels. |
| Sortie à l'envers, une fois | **S–M** : un `obstacle` dans l'autre sens. Une fois garé, le véhicule est représentable. Prouvé sans rien. | **L** : la voie et les bloqueurs dépendent du sens ; `closure` (`src/solver.rs:597`) suppose des voies fixes. |
| Le banc (asseoir la tête de file) | **M–L** : une personne assise n'est pas représentable dans `St`. Indice, frise et « Reprendre là » se trompent tant que le modèle ne l'apprend pas. | **L** : 4 à 6 bits de clé, `feasible` sur deux couleurs, `is_stuck` change, bots, bandes à remesurer (déjà noté dans `docs/idees/selection.md`). |
| File partiellement cachée | **M** (interface) : la preuve ne coûte rien, la solvabilité ne dépend pas de ce qu'on voit. | **L pour la calibration** : les bots sont omniscients (`demand`, `feasible` lisent toute la file). La garantie devient « gagnable avec le recul », ce qui laisse entrer la chance. |
| Autre règle d'embarquement (le plus récent d'abord) | – | **M–L** : `board_group` (`src/solver.rs:525`) et `boarding_target` (`src/logic.rs:819`), avec les tests différentiels. |
| Niveaux à outils : + Place nécessaire | – | **S–M** : générer avec `slots + k`, puis prouver « insoluble » avec `slots`. Il faut une preuve exacte, or 4/80 restent inconnus à 200 000 nœuds. Annuler ne peut pas servir d'outil : il ne rend jamais gagnable un niveau perdu. L'Aimant comme outil est un cas L. |

### Ce que devient la garantie

- **(a), (b) et (c) facultatif représentable : « prouvé sans rien ».** Rien ne change dans `solver.rs` ni dans `logic.rs`, sauf la capacité (M) et un coup facultatif.
- **(c) joué par le solveur, et les niveaux à outils : « prouvé avec ce que tu portes ».** Chaque niveau dépend de l'inventaire. C'est un chantier L pour tout ce qui n'est pas + Place.

---

## 3. Mesurer une run avec les bots

### Ce qui existe

- **Les trois joueurs simulés.** Ils sont dans le modèle compact : `playouts` et `lookahead_playouts` (`src/solver.rs:749-756`). Depuis l'extérieur du crate, seule `difficulty()` (`src/solver.rs:113`) y donne accès. Elle fait aussi un `solve` à 300 000 nœuds et les preuves de `min_slots` à 100 000 nœuds par cran (`src/solver.rs:105-107`).
- **L'outil de campagne.** `examples/genlevels.rs` génère des candidats en parallèle (`std::thread::scope`), les mesure avec `difficulty()` et garde le meilleur. C'est le bon gabarit pour un outil `genruns`.
- **Les tests de mesure ignorés.** `report_endless`, `probe_hardness` et `timing_sweep` (`src/gen.rs:1670-1782`) se lancent avec `--ignored`.

### Coût mesuré

- **Une partie de chaque bot** (hasard + glouton + anticipateur), sur 32 niveaux Difficile et Expert (23 à 37 véhicules) : p50 0,07 ms, max 0,19 ms. Les parties perdues s'arrêtent tôt.
- **`difficulty(niveau, 0 partie)`**, c'est-à-dire solveur et marge seuls : p50 2,2 ms, max 64 ms. Cette part domine.
- **La mesure d'une run** de 10 niveaux, en 3 variantes (base, +1 place, une place de moins regénérée), avec 40 parties par mesure : 1,2 s en Difficile et 0,5 s en Expert, sur un fil. 40 runs prennent 5 s sur les 10 fils. Une fonction publique légère, sans `min_slots`, diviserait ce coût par 2 à 5 : brique S.

### Résultats

Anticipateur, runs de 10 niveaux tirés de la rampe du mode infini (n = 6, 10, …, 42). 40 runs par difficulté, 40 parties par niveau. Les essais sont supposés indépendants : un échec fait rejouer le même niveau.

| Échecs permis | Difficile, base | Difficile, +1 place partout | Expert, base | Expert, +1 place partout |
|---|---|---|---|---|
| 0 | 0,003 | 0,118 | 0,000 | 0,032 |
| 1 | 0,015 | 0,298 | 0,000 | 0,109 |
| 2 | 0,039 | 0,477 | 0,000 | 0,220 |
| 3 | 0,076 | 0,624 | 0,001 | 0,343 |
| 5 | 0,182 | 0,814 | 0,004 | 0,572 |

Taux par niveau qu'il faut pour une réussite de run donnée (calcul exact, niveaux de même taux) :

| Niveaux | Réussite visée | 0 échec | 1 | 2 | 3 | 5 |
|---|---|---|---|---|---|---|
| 8 | 50 % | 0,92 | 0,82 | 0,74 | 0,68 | 0,57 |
| 10 | 30 % | 0,89 | 0,79 | 0,72 | 0,66 | 0,56 |
| 10 | 50 % | 0,93 | 0,85 | 0,78 | 0,72 | 0,63 |
| 12 | 50 % | 0,94 | 0,87 | 0,81 | 0,76 | 0,67 |

### Ce que cela permet, et ses limites

- **Régler une run, c'est faisable et peu coûteux.** On choisit la longueur, les échecs permis et la réussite visée. On en déduit un taux par niveau, puis la bande `look` à imposer au générateur. On vérifie enfin par simulation : 1 000 runs prennent environ 2 minutes sur 10 fils avec `difficulty()`, moins avec une fonction légère.
- **Choisir les reliques au hasard ou en glouton** se simule par-dessus. Le hasard coûte une mesure par niveau. Le glouton en coûte k pour k options, s'il évalue chaque option en la jouant.
- **Bruit.** 40 parties donnent une erreur type d'environ 0,08 par niveau. La moyenne des produits sur 40 runs reste sans biais.
- **Les bots ne jouent aucun bonus.** + Place se simule en clonant le `LevelDef` avec une place ouverte de plus ; c'est une borne haute, comme si on l'ouvrait au premier coup. Annuler et l'Aimant demandent un bot qui sait s'en servir : brique M.
- **L'anticipateur n'est pas le joueur.** Avec la v0.1, des niveaux où il gagnait 0,9 à 1,0 ont été jugés « très faciles » (`docs/levels.md`). Les taux de run donnent donc un ordre entre les réglages, pas une prédiction pour le joueur.

---

## 4. État de run et sauvegarde

### Ce qu'il faut sauvegarder

| Donnée | Pourquoi |
|---|---|
| Version du format, graine de run, difficulté, index du niveau | reprendre |
| Cœurs, score, monnaie, reliques (identifiants `String`, comme `owned`) | état de run |
| Réserve de bonus de la run | si les bonus sont propres à la run |
| **Le `LevelDef` du niveau en cours** (environ 1,3 Ko en JSON, mesuré) | une mise à jour du générateur en cours de run changerait le niveau tiré de la même graine |
| **Les choix proposés** à l'écran de choix | sinon, fermer l'appli retire le tirage |
| Journal des actions du niveau en cours | reprendre en cours de niveau (voir plus bas) |
| Méta (meilleure run, reliques débloquées) | entre les runs |

### Où le sauvegarder

Sous **une clé à part**, par exemple `bouchon_run_v1`, avec les mêmes `backend::read` et `backend::write` (`src/save.rs:340-415`) :

- sur le web, une entrée `localStorage` de plus ;
- ailleurs, un fichier de plus, écrit via un fichier temporaire puis renommé (`src/save.rs:399-406`).

On évite ainsi tout risque pour `bouchon_save_v2` (`src/save.rs:125`), qu'on peut alors réécrire souvent. Et une ancienne version de l'appli ne la touche pas : elle ne peut pas l'effacer.

Comportement de nanoserde 0.2.1, vérifié en exécutant un exemple :

- un champ absent marqué `#[nserde(default)]` prend sa valeur par défaut, même dans une struct imbriquée (`"meta":{}` → `best: 0`) ;
- un `Option<T>` absent ou `null` vaut `None`, sans attribut, et `None` n'est pas écrit ;
- **un champ inconnu est ignoré** (la macro saute les clés qu'elle ne connaît pas). Une ancienne version lit donc une sauvegarde plus récente, mais elle perd les champs inconnus quand elle réécrit. C'est une raison de plus pour une clé à part ;
- un `u64` (graine `0xDEADBEEFCAFEF00D`) fait l'aller-retour sans perte ;
- un `Option<LevelDef>` fait l'aller-retour à l'identique.

Si la méta va plutôt dans `SaveData`, il suffit d'ajouter des champs `#[nserde(default)]` (`src/save.rs:9-65`), comme pour les étoiles. Le test `old_save_keeps_settings_and_resets_changed_campaigns` (`src/save.rs:424`) montre le modèle à suivre.

### Entre deux niveaux, ou en cours de partie

- **Entre deux niveaux** : c'est simple (S), et cela suffit pour une première tranche. Mais fermer l'appli juste avant le coup perdant permet de rejouer le niveau gratuitement.
- **En cours de partie : un journal d'actions rejoué.** `GameState` n'est pas sérialisable, mais il est déterministe.
  - En jeu, l'embarquement suit l'animation : `GameState` a souvent des passagers en retard sur les coups (`board_one`, `src/logic.rs:838`). Le journal doit donc noter, pour chaque action, **la tête de file à cet instant** (`head`, 2 octets), puis l'action : un toucher (id de véhicule, < 128) ou un bonus (un code chacun).
  - On rejoue à partir de `GameState::new(&level)` : on fait monter un passager à la fois jusqu'à la tête notée, puis on applique l'action. On refait ainsi les mêmes appels au moteur, dans le même ordre. C'est indispensable pour l'Aimant, qui lit les sièges restants au moment de l'appui : rejouer avec `board_all()` avant chaque action donnerait une autre file.
  - Annuler retire la dernière action de type toucher. + Place reste. L'Aimant vide l'historique d'Annuler (`src/play.rs:1233`), comme aujourd'hui.
  - Le seul écart attendu est visuel : `Play::tap` change de place un véhicule quand sa place est encore occupée à l'écran (`src/play.rs:1015-1023`). Aucune règle ne semble dépendre de l'index de la place : `free_slot` prend la première libre, et l'embarquement suit `parked_seq`. **C'est un raisonnement, à confirmer par le test de B8.**

  Taille M, avec un test qui joue des parties au hasard, Aimant compris, rejoue leur journal et compare l'état au moteur.
- **Cycle de vie Android (non vérifié).** Miniquad transmet la pause d'Android (`Message::Pause`, `miniquad-0.4.11/src/native/android.rs:234`). Macroquad la range dans les évènements des abonnés (`macroquad-0.4.16/src/lib.rs:842-860`), lus à la frame suivante. Rien ne garantit qu'une frame tourne après la pause, avant que le système tue l'appli. Il vaut donc mieux **écrire après chaque action**, ce qui coûte quelques kilo-octets, que compter sur la pause.
- **La pénalité d'une défaite** (un cœur) s'écrit au moment où la défaite est constatée (`src/play.rs:743-748`), pas quand on touche « Recommencer ». Sinon, tuer l'appli sur la feuille de défaite l'annule.

### Déterminisme des graines, natif et WASM

- **Mesuré.** On a généré 200 niveaux en natif et en WASM, avec des paramètres de run :
  - Difficile n = 54 ;
  - Expert n = 37 ;
  - 7 places ouvertes ;
  - 8×10 à 8 couleurs, avec 2 couleurs groupées, 2 barrières k = 3 et 3 garages.

  L'empreinte FNV de leurs JSON est la même des deux côtés : `0x3e3fc2ec6cbe247b`.
- **Pourquoi c'est solide.**
  - `Rng` (SplitMix64, `src/rng.rs:11-17`) ne fait que des opérations entières. `f32()` convertit 24 bits exactement (`src/rng.rs:34-36`).
  - Le générateur n'utilise que des opérations `f32` de base, sans fonction transcendante (`src/gen.rs:41-43`).
  - Les budgets se comptent en nœuds, jamais en temps (`src/gen.rs:547`).
  - La table des impasses du solveur hache `usize` différemment en 32 bits (`src/solver.rs:912`). Mais on n'y fait que des tests d'appartenance exacts : les résultats et le nombre de nœuds ne changent pas.
- **Pièges à éviter dans le code de run.**
  - Ne jamais utiliser `macroquad::rand` pour un tirage qui compte : il est semé par l'horloge (`src/main.rs:147`) et ne sert qu'aux confettis.
  - Ne pas itérer un `HashMap`.
  - Ne pas mettre de `sin` ni de `powf` dans le calcul des paramètres.
  - Pour une graine partagée ou le défi du jour, tirer les paramètres de `(graine, index)` et des choix enregistrés. Sinon, deux joueurs qui choisissent différemment n'ont pas les mêmes niveaux.

---

## 5. Interface

### Où brancher

- **`Screen`** (`src/main.rs:47-53`) : ajouter les écrans de run (accueil, carte ou suite de niveaux, choix, bilan). La boucle principale les route comme `Shop` (`src/main.rs:176-180`).
- **`PlayKind`** (`src/play.rs:354-357`) : ajouter `Run(index)`. Il apparaît à 17 endroits, à revoir :
  - dans `main.rs` : `Retry` et `Next` (`src/main.rs:191-213`), la démo (`src/main.rs:407`) ;
  - dans `play.rs` : les conseils (`513`, `548`, `575`), l'enregistrement de la victoire (`727-742`) et le titre (`1880-1883`).

  Dans une run, `Next` mène à l'écran de choix, `Retry` coûte un cœur, et `Home` garde la run en cours.
- **Menu** (`src/main.rs:321-330`) : la colonne est pleine. On peut couper la ligne « Mode infini » en deux boutons de 205 px, comme « Niveaux » et « Boutique ».

### Ce qui se réutilise

| Élément existant | Usage dans une run |
|---|---|
| Carte de bonus (`draw_booster_card`, `src/play.rs:1937-1960` ; `card_rect`, `src/play.rs:2152`) | carte de relique, carte de choix |
| Boutique (`src/shop.rs` : grille de cartes à 2 colonnes, `price_tag`, `buy`) | boutique de run ; elle lit `ctx.save.star_wallet` en direct (`src/shop.rs:60`, `155-166`, `219`, `355`), à paramétrer |
| Carte de victoire (`draw_outcome`, `src/play.rs:2046-2123`) | victoire d'un niveau de run, gains, « Choisir » au lieu de « Suivant » |
| Feuille de défaite et frise (`draw_lose`, `src/play.rs:1964-2044` ; frise `2002-2020`) | défaite en run ; la frise sert aussi au bilan, un point par niveau |
| Grille des niveaux (`levels`, `src/main.rs:523-623`) | suite de niveaux ou carte simple : boutons, cadenas, étoiles |
| Bandeau (`banner`) et conseils « vus » (`SaveData::hints`) | présenter un modificateur, un tutoriel de run |
| Boutons (`big_button`, `src/main.rs:236` ; `button_face`) | partout |
| i18n (`T`, `src/i18n.rs:64` ; `tr`, `src/i18n.rs:256`) | chaque clé demande 6 traductions ; le test `every_key_is_translated_and_fits_the_font` (`src/i18n.rs:855`) vérifie les glyphes de la police et le nombre de `{}` |

Une run demandera environ 30 à 60 clés : écrans, noms et descriptions des reliques, bilan. Cela fait 180 à 360 lignes de traductions, en irlandais et en valencien compris.

---

## 6. Coexistence

| Système | Ce qui casserait | Ce qu'il faut faire |
|---|---|---|
| Campagne | rien, si la run n'appelle jamais `campaign_won` ni `set_done` | un `PlayKind` à part |
| Étoiles | `endless_won` en crédite à chaque victoire (`src/save.rs:246-251`) | ne rien créditer par niveau. Créditer en fin de run par une nouvelle `pub fn` (`add_stars` est privée, `src/save.rs:277`) |
| Bonus et victoires | `record_win` donne un bonus global et avance les seuils de déblocage (`src/play.rs:738`, `src/save.rs:294-315`). La run puiserait aussi dans la réserve globale | réserve de run (§2b). Décider si une run compte comme une victoire pour les seuils |
| Aides gratuites | Recommencer est gratuit (`src/play.rs:788-791`, `818-822`). L'indice arrive après 2 à 5 échecs (`src/play.rs:495-509`). « Reprendre là » est gratuit en Facile et en Normal (`src/play.rs:1148-1155`). Le secours puise dans la réserve (`src/play.rs:1102`) | dans une run, Recommencer coûte un cœur ; l'indice et « Reprendre là » deviennent des ressources de run ou disparaissent ; le compteur `fails` ne passe pas d'un essai à l'autre |
| Boutique | rien : les cosmétiques sont globaux (`cosmetics::apply`) | une prouesse de run (`Feat`, `src/cosmetics.rs:14`) peut ouvrir un article |
| Expert | rien | une run Expert s'ouvre avec la même règle (`skill_open`, `src/save.rs:284`) |
| Mode infini | rien, si `endless_params` ne change pas (ses tests figent la sortie) | une fonction de paramètres de run à part, et des graines dérivées autrement que `endless_seed` |
| Sauvegarde | rien, avec une clé à part | `SaveData` ne change pas, sauf la méta éventuelle en `#[nserde(default)]` |
| `CAMPAIGN_VERSION` | rien | – |

---

## 7. Briques et estimation

| # | Brique | Taille | Dépend de | Touche |
|---|---|---|---|---|
| B1 | Module `run` dans la bibliothèque : `RunState`, graines par niveau, paramètres d'un niveau, tirage des choix (déterministe), fin de run, tests | S–M | B2 | `src/run.rs` (nouveau) |
| B2 | Constructeur public de paramètres (densité recalculée, bande `look` imposée), et contrôle de ce qui a été livré (garages) | S | – | `src/gen.rs`, sans changer `endless_params` |
| B3 | `PlayKind::Run` et routage dans `main.rs` : Suivant → choix, Recommencer → cœur, Accueil → run gardée ; enregistrement isolé (pas d'étoile par niveau) | S–M | B1 | `play.rs`, `main.rs` |
| B4 | Aides conditionnées (Recommencer, indice, « Reprendre là », secours) ; bonus masqués en run | S | B3 | `play.rs` |
| B5 | Réserve de bonus de run (abstraction des 13 lectures de `ctx.save.boosters`) | M | B3 | `play.rs`, `shop.rs` |
| B6 | Écrans : choix entre niveaux (cartes), bilan de fin (frise des niveaux), accueil ou suite | M | B3 | `main.rs`, nouveau fichier d'écran |
| B7 | Sauvegarde de run entre deux niveaux (clé à part, niveau et choix proposés enregistrés) | S | B1 | `save.rs` |
| B8 | Reprise en cours de niveau (journal d'actions, écriture à chaque coup, test de rejeu) | M | B7 | `play.rs`, `save.rs` |
| B9 | Textes (30 à 60 clés × 6 langues) | S–M | B6 | `i18n.rs` |
| B10 | Outil `genruns` (simulation de runs, politiques au hasard et gloutonne) et fonction publique légère de mesure (anticipateur seul) | S–M | B1, B2 | `examples/`, `src/solver.rs` (ajout d'une `pub fn`, sans changer la recherche) |
| B11 | Génération hors du chemin critique (transition avant de générer ; fil sur Android) et écran de mesure sur téléphone | S–M | B1 | `main.rs` |
| B12 | Reliques (a) et (b) du catalogue ; une relique (a) qui se veut une aide doit aussi déplacer la bande `look` | S chacune | B1, B2 (B5 pour celles qui donnent des bonus) | `src/run.rs` |
| B13 | Méta-progression (records, déblocages de reliques, prouesses) | S–M | B7 | `save.rs`, `cosmetics.rs` |
| B14 | Défi du jour sur la même base (graine de la date, choix figés) | S | B1, B7 | |
| B15 | Capacité de véhicule variable | M | – | `logic.rs`, `solver.rs`, `gen.rs` |
| B16 | Pouvoirs (c) facultatifs : marche arrière (M), sortie à l'envers (S–M) ; joués par le solveur : L chacun ; banc : L ; file cachée : M + L | M à L | B5 | `logic.rs`, `solver.rs`, bots |

### La plus petite tranche jouable

**Une run courte, sans règle nouvelle**, avec B1, B2, B3, B4, B6 (choix et bilan seulement), B7, une partie de B9 et 3 ou 4 reliques de B12 :

- **8 niveaux et 3 cœurs.** Une défaite coûte un cœur et fait rejouer le même niveau. La 3ᵉ défaite termine la run : il y a donc 2 échecs permis. Vient ensuite le bilan.
- **La difficulté est fixée par la run.** On impose la bande `look` autour de 0,70 à 0,80 par niveau. D'après le tableau du §3 (8 niveaux, 2 échecs permis : 0,74), cela donne environ une run sur deux gagnée par l'anticipateur, **sans les cartes**. Une carte « Place de secours » ajoute 0,22 à 0,37 par niveau : il faut remesurer avec elles. On vérifie depuis un exemple, avec `difficulty()` tel quel ; la fonction légère de B10 peut attendre.
- **Entre deux niveaux, on choisit une carte parmi 3**, appliquée au niveau suivant avant `Play::new` :
  - « Place de secours » : une place cadenassée devient ouverte (b). C'est la seule vraie aide de la liste ;
  - « Une couleur de moins » (a), avec une bande relevée d'environ 0,1. Sans cela, le générateur recale la difficulté et la carte ne change que le genre du niveau. Il en va de même pour toute carte (a) de B12 qui se veut une aide ;
  - « Un cœur de plus » (b) ;
  - « Défi » : un niveau plus dur, avec une bande plus basse et le bandeau « difficile », contre des points (a). Ici, c'est la bande qui fait l'effet.
- **Pendant la run, les bonus sont masqués**, ce qui évite B5. Recommencer coûte un cœur, il n'y a pas d'indice, et « Reprendre là » est retiré.
- **La run est sauvegardée entre deux niveaux** sous sa propre clé.
- **Ce que la tranche ne touche pas.** Aucune ligne de `src/logic.rs` ni de `src/solver.rs` ne change ; la `pub fn` de B10 vient après. Dans `src/gen.rs`, il n'y a qu'un ajout public (B2). Le niveau suivant est généré après le choix, derrière la transition : 10 à 30 ms sur ordinateur, quelques dixièmes de seconde estimés sur téléphone.

Taille d'ensemble : **M**. Viennent ensuite B5 et B8, pour rendre les bonus décisifs et reprendre en cours de niveau, puis B10 pour régler les runs sur les bots, puis B14 (défi du jour). Les verbes nouveaux (B16) passent en dernier.

---

## Annexe : méthode des mesures

Toutes les mesures sont faites sur un Mac M1 Max (10 cœurs), avec `cargo … --release` et les réglages du `Cargo.toml` (`lto`, `codegen-units = 1`). Les exemples jetables (`examples/_etude_run.rs`, `examples/_etude_wasm.rs`) ont été supprimés ; voici comment les refaire.

1. **Référence** : `cargo test --release --lib timing_sweep -- --ignored --nocapture`, test existant, environ 3 minutes.
2. **Stress de génération.** Pour chaque configuration du §1, 200 graines (`0x5EED0000 + s × 7919`), une mesure de `generate_info` par graine, chronométrée avec `Instant`, sur un fil. On relève :
   - `GenInfo.stage` et `penalty` ;
   - ce qui manque au niveau livré par rapport à la demande (couleurs, couleurs groupées, barrières, k, garages, places) ;
   - le résultat de `solve(niveau, 200 000)`.

   Les configurations partent de `endless_params(37, Expert)`, `endless_params(40, Expert)`, `endless_params(54, Hard)` et `endless_params(37, Hard)`. On les modifie champ par champ, et `vehicles` est recalculé par la formule de `set_density` quand la grille ou les garages changent.
3. **Débit du solveur.** On prend une file renversée (groupes renversés avec elle) et 4 à 8 places ouvertes. On garde les recherches qui épuisent un budget de 200 000 nœuds (`Solve::Unknown`), et on divise leur temps par 200 000.
4. **Coût des bots.** On compare `difficulty(l, 0, 1)` et `difficulty(l, 40, 1)` sur 32 niveaux : Difficile et Expert, n = 21, 27, 33 et 44, 4 graines chacun. La différence divisée par 40 donne le coût d'une partie de chacun des trois bots.
5. **Runs.** 40 runs par difficulté, en parallèle sur 10 fils. Le niveau i utilise `endless_params(6 + 4i, skill)` et la graine `0xC0FFEE ^ (run << 16) ^ i`. Pour chaque niveau, on mesure `lookahead_win` sur 40 parties, en trois variantes :
   - le niveau tel quel ;
   - le même `LevelDef` avec `slots + 1` et `locked − 1` ;
   - un niveau regénéré avec `slots − 1` et `locked + 1`.

   La réussite de run avec h échecs permis se calcule par récurrence sur le nombre d'échecs, chaque essai réussissant avec la probabilité du niveau, et on fait la moyenne sur les runs.
6. **Malédiction après coup et bande imposée.** 80 niveaux par ligne, `endless_params(21 + s mod 20, skill)`. Ensuite :
   - soit `slots − 1` sur le niveau généré, puis `solve` à 200 000 nœuds ;
   - soit `GenParams::look` remplacée avant `generate_info`.

   L'anticipateur est mesuré sur 40 parties.
7. **WASM.** On a écrit un exemple qui exporte `#[no_mangle] extern "C" fn bench(count) -> u64` : il génère `count` niveaux de 4 familles et rend une empreinte FNV des JSON. On l'a compilé avec `cargo build --release --example … --target wasm32-unknown-unknown`, puis lancé sous Node 22 (`WebAssembly.instantiate`, meilleur de 3, `performance.now()`), et comparé au même appel en natif (3 mesures).
8. **nanoserde.** Des structs de test, une v1 et une v2 avec `#[nserde(default)]`, `Option<LevelDef>`, une struct imbriquée et un `u64` élevé, lues et écrites dans les deux sens.
9. **Calcul des taux requis.** Une recherche par dichotomie sur le taux par niveau, avec la même récurrence qu'au point 5.
