# Niveaux : générateur, solveur, difficulté

Ce document explique d'où viennent les niveaux de *Bouchon !* : les quatre campagnes (Facile,
Normal, Difficile, Expert) et le mode infini. Le code est dans `src/logic.rs` (règles),
`src/gen.rs` (générateur), `src/solver.rs` (solveur et mesures) et `src/campaign.rs` (chargement des
campagnes).

## Garantie

Chaque niveau livré, dans les quatre campagnes comme en mode infini :

- passe `LevelDef::validate()` ;
- est **prouvé résoluble par `solver::solve()` avec ses seules places ouvertes**. Le solveur
  n'utilise aucun bonus : les places verrouillées ne sont jamais nécessaires, elles restent une
  marge de sécurité que le joueur peut ouvrir avec un bonus ;
- a une solution qui est rejouée dans le vrai moteur (`GameState`) et qui gagne.

Les tests vérifient tout cela à chaque `cargo test --lib`.

## Les mécaniques du chapitre 2

Deux mécaniques s'ajoutent aux règles de base (spécification : `docs/idees/selection.md`, §2).

**Les groupes de voyageurs** (`LevelDef::groups`, tailles des groupes dans l'ordre de la file ; vide :
tout le monde voyage seul).
- Dans un niveau à groupes, une couleur est « groupée » (deux sur les pics) : toutes ses personnes
  vont par 2 ou par 3, les autres couleurs voyagent seules.
- Le groupe de tête monte d'un bloc dans le plus ancien véhicule garé de sa couleur qui a assez de
  sièges pour lui. Sinon il attend, même si un véhicule de sa couleur a quelques sièges libres. Le
  moteur fait monter les membres un par un (`board_one`, pour l'animation) : la cible est choisie
  pour le premier, les autres suivent dans le même véhicule.
- **Siège perdu** : si les sièges qui restent à un véhicule garé ne s'obtiennent en additionnant
  aucune des tailles de groupes restants de sa couleur, il ne partira jamais. La partie est perdue
  sur-le-champ (`GameState::lost_seat`, `Defeat::LostSeat`) ; le groupe en cours finit de monter,
  puis plus personne ne monte.
- **Aimant** : il déplace des groupes entiers. Pour chaque véhicule garé, il prend les premiers
  groupes de sa couleur qui tiennent dans ses sièges, en sautant un groupe qui rendrait le remplissage
  exact impossible (s'il n'y en a pas, il prend ceux qui tiennent).

**Les barrières de couleur** (`LevelDef::barriers` : case, couleur C, k de 1 à 3 ; au plus 2).
- Une barrière est un obstacle (`Blocker::Barrier`) tant que k véhicules de couleur C ne sont pas
  partis pleins (les voitures de garage comptent). Le compteur se déduit de l'état, rien n'est stocké.
- Elle est posée sur une case vide, ni un garage ni la case de sortie d'un garage.

**La défaite** (`GameState::defeat`, `is_stuck`) : un siège perdu, ou personne ne peut monter et aucun
coup n'est possible : aucune place libre (`Defeat::SlotsFull`) ou aucun véhicule libre de sortir
(`Defeat::NoMove`, en pratique une barrière fermée). Sans mécanique, rien ne change : avec une
disposition à rebours, il reste toujours un véhicule libre.

Les anciens fichiers de niveaux se lisent toujours : les deux champs sont `#[nserde(default)]`.

## Le banc (chapitre 3, v0.5)

Spécification : `docs/idees/banc.md`. Le banc est une propriété du niveau (`LevelDef::bench`, faux par
défaut, `#[nserde(default)]`) ; les niveaux 1 à 60 n'en ont pas.

- **Asseoir** (`GameState::sit`) : la personne de tête va sur le banc, la file avance. C'est un coup. Il
  faut un banc libre, une tête qui voyage seule (un groupe ne s'assoit pas) et qui n'a pas déjà un véhicule
  (`sit_status` dit pourquoi sinon : `SitRefusal::Taken`, `Group`, `Boarding`).
- **Priorité** : la personne assise monte avant la tête de file, dans le plus ancien véhicule garé de sa
  couleur qui a un siège libre (`bench_target`), mais jamais au milieu d'un groupe qui monte. Tant que ce
  véhicule roule encore vers sa place, la tête attend aussi : la priorité est stricte, comme dans le
  solveur. `Boarding::from_bench` dit d'où vient le passager.
- **Le reste des règles** : la personne assise compte pour le siège perdu (un voyageur seul de plus de sa
  couleur) ; l'aimant lui garde son siège ; tant qu'on peut asseoir la tête, la partie n'est pas perdue.
- **Ce que l'interface lit** : `bench`, `bench_color()`, `bench_target()`, `can_sit()`, `people_left()`.

Le banc ne coûte pas de place : le par et l'occupation se comptent sur les places, banc à part.

Ce que l'interface peut lire dans `GameState` :
- `queue_groups()` : les groupes restants, dans l'ordre, (couleur, taille) ; `head_group_len()`,
  `group_id[p]` et `group_len[g]` pour savoir quels passagers se tiennent la main ;
- `boarding_target()` : le véhicule que vise le groupe de tête (`None` : il attend, « ? ») ;
  `group_vehicle()` : celui où un groupe est en train de monter ;
- `lost_seat()` : le véhicule au siège perdu ; `defeat()` : la cause de la défaite ;
- `barrier_states()` (case, couleur, k, départs qui manquent, levée), `barrier_left(i)`,
  `closed_barrier_at(case)`, et `Blocker::Barrier(i)` dans `TapResult::Blocked`.

## Le solveur

`solve(level, node_budget)` renvoie `Solved(coups)`, `Unsolvable` ou `Unknown` (budget épuisé).
`solve_state(&state, budget)` fait la même chose depuis une partie en cours, bonus déjà utilisés
compris : le premier coup de la solution sert d'indice. `replay(level, coups)` rejoue une solution
dans le moteur.

Pour aller vite, le solveur travaille sur un modèle compact du jeu : des masques de 128 bits pour
les cases occupées et les véhicules restants, la liste des véhicules garés, et la file rangée en
éléments (couleur, taille) : un voyageur seul est un élément de taille 1, un groupe un élément de
taille 2 ou 3. Les barrières fermées sont des cases occupées de plus ; le nombre de départs d'une
couleur se déduit de l'état. Un test compare ce modèle au moteur, coup par coup, sur 1 200 niveaux
aléatoires (la moitié avec des groupes et des barrières), et un autre compare le solveur à l'ancien
solveur naïf sur 3 000 niveaux, qui ne connaît ni le siège perdu ni l'effet des barrières sur
l'élagage : il vérifie que les élagages sont exacts.

C'est une recherche en profondeur, avec trois accélérations :

- **Mémoire des impasses.** Un état déjà perdu n'est pas réexploré. Sa clé décrit les véhicules
  restants, la tête de file, et les places par (couleur, gabarit, passagers montés). L'ordre entre
  couleurs différentes ne compte pas, deux voitures identiques sont interchangeables.
- **Élagages exacts.**
  - Après l'embarquement, l'élément de tête (couleur X, taille g) n'a aucun véhicule garé qui ait g
    sièges. Personne ne montera donc avant qu'un véhicule X se gare (un véhicule encore au parking
    ou au garage est vide, avec 4 sièges ou plus), et les places ne font que se remplir. Il faut un
    véhicule X qui tienne, avec tous ses bloqueurs directs et indirects, dans les places libres.
    Sinon, l'état est perdu. Les bloqueurs comprennent les voitures d'un garage dont la sortie barre
    la route.
  - Personne ne montant, personne ne part, et aucune barrière ne se lève : un véhicule (ou un de
    ses bloqueurs) dont la voie traverse une barrière fermée ne peut pas servir.
  - Siège perdu : on précalcule, pour chaque position de tête et chaque couleur, le masque des
    sommes atteignables avec les éléments restants (`S[i] = S[i+1] | S[i+1] << taille_i`).
- **Ordre des coups.** D'abord les véhicules libres de la couleur de tête, puis les bloqueurs du
  véhicule X le moins enfoui, puis les autres, dans l'ordre où leur couleur sera demandée.

**Le banc.** Un coup est `Move::Tap(id)` ou `Move::Sit`. L'état garde la couleur assise, qui entre dans
la clé (après les places) ; l'embarquement fait monter la personne assise d'abord. L'élagage teste deux
couleurs au lieu d'une : banc pris par B, il faut garer un véhicule de la tête X ou de B ; banc libre et
tête seule, on peut l'asseoir, la suivante (Y) devient la tête, et il faut un véhicule X ou Y, sauf si un
véhicule garé attend déjà Y (asseoir fait alors monter quelqu'un tout de suite). Dans les deux cas, avant la
première montée, le banc est pris et les places ne font que se remplir : l'élagage reste exact. Asseoir
passe en premier dans l'ordre des coups quand le véhicule visé n'est pas de la couleur de tête. Sans banc,
le solveur cherche exactement comme avant (mêmes coups, même ordre, mêmes clés). Les deux tests
différentiels (modèle contre moteur, solveur contre l'oracle naïf, qui sait asseoir) tournent aussi sur des
niveaux à banc.

La clé n'a pas changé : la tête désigne un élément, et l'état des barrières se déduit des véhicules
restants et garés. Sur les niveaux générés, une solution sort en général en à peine plus de nœuds
qu'il n'y a de véhicules. Les trois joueurs simulés jouent avec les nouvelles règles sans
changement ; l'anticipateur reconnaît un siège perdu comme une impasse. Avec le banc : le joueur au hasard
tire aussi « asseoir » ; le glouton assoit la tête quand aucun véhicule libre n'est de sa couleur ;
l'anticipateur essaie « asseoir » comme un coup, un banc pris comptant une demi-place.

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
   Avec des **groupes**, une ou deux couleurs groupées sont choisies parmi celles qui ont au moins
   deux véhicules de capacités différentes (au besoin, deux véhicules du parking échangent leurs
   couleurs). Quand le plan gare un véhicule d'une couleur groupée, il découpe sa capacité en parts
   de 2 et 3 (voiture 2 + 2 ; camionnette 3 + 3, rarement 2 + 2 + 2 ; bus 3 + 3 + 2 + 2 avec un 3 en
   tête, rarement 2 × 5), écrites comme des groupes. Chacun vise le plus ancien véhicule garé de sa
   couleur qui a de la place : il lui reste une somme de parts, donc assez de sièges, et le moteur
   fait le même choix. Sans 3, aucun siège ne se perdrait (toutes les capacités sont paires).
   Avec un **banc**, le plan écrit parfois (probabilité `0,15 + 0,25 t`) une personne d'une couleur qui a
   encore des véhicules mais aucun de garé, de préférence une couleur sans véhicule libre : elle ne peut
   que s'asseoir, et le témoin note « asseoir ». Elle monte la première dans le prochain véhicule de sa
   couleur que le plan gare, comme dans le moteur.
   Les **barrières** se posent après le plan, sans toucher ni la disposition ni la file. On rejoue
   le témoin : t(C, k) est le coup après lequel a lieu le k-ième départ de C. Une case vide reçoit
   une barrière (C, k) si tous les véhicules dont la voie la traverse sortent après t(C, k), si elle
   coupe au moins une voie, si t(C, k) tombe dans les deux premiers tiers du témoin et si ce n'est
   ni un garage ni sa case de sortie : le témoin reste valable. La première barrière doit être un
   **leurre** (elle barre un véhicule libre au départ, d'une couleur demandée avant t(C, k)) ; on
   préfère ensuite une couleur C différente de celles des véhicules barrés. Si k ne se place nulle
   part, on essaie k − 1. Les mécaniques tirent leurs hasards d'un flux à part : un niveau sans
   mécanique est exactement celui d'avant leur arrivée.
4. **Vérification.** Le solveur, avec un budget de 20 000 nœuds, puis la rejouée dans le moteur.
5. **Mesure et réglage, sur deux axes séparés.**
   - La note des joueurs simulés doit tomber dans `target_band(tightness)`. Elle dépend surtout de
     l'enfouissement : déterrages et blocages.
   - Le nombre minimal de places doit tomber dans `slot_band(tightness, places)`. Il dépend surtout
     de l'entrelacement : `hold`, la taille des paquets.
   - La part des parties gagnées par l'anticipateur doit tomber dans la bande `GenParams::look`
     (voir plus bas). En Facile, c'est l'ancienne règle : au moins 60 % au-delà d'une `tightness` de
     0,3. Trop facile, on serre les réglages ; trop dur, la pénalité suffit à écarter la tentative.

   - Les mécaniques doivent compter : au moins 1 **piège de remplissage** (2 sur un pic) le long de
     la solution, c'est-à-dire un état où un véhicule libre d'une couleur groupée, autre que le coup
     joué, mène à un siège perdu dans les embarquements qui suivent (`gen::fill_traps`) ; pour les
     barrières, le leurre (`gen::barred_decoys`) ; pour le banc, **au moins une place de par gagnée** :
     sans banc, le niveau ne se gagne pas avec le par du niveau avec banc (`gen::bench_counts`). Une
     tentative qui ne la gagne pas est lourdement pénalisée ; si le niveau retenu ne la gagne toujours
     pas, il sort **sans banc** (un banc inutile ne sert à rien).

   Hors cible, on corrige les réglages et on recommence : au plus 12 tentatives, dans une limite de
   travail comptée en nœuds de solveur. Si aucune tentative n'est prouvée, on assouplit les
   paramètres (moins de véhicules, moins serré ; au second assouplissement, sans mécanique), puis on
   rend un niveau de secours trivial : une rangée de voitures libres servies dans l'ordre. En
   pratique, sur 6 000 générations de test (`timing_sweep`), une seule a eu besoin d'assouplir.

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

`endless_params(n, skill)` et `campaign_params(n, skill)` suivent une rampe sur 40 niveaux (le
chapitre 2 de la campagne reprend la fin de rampe, de 0,6 à 1,0), en dents de scie : un pic tous les 5 niveaux, un gros pic tous les 10 (à partir du 20ᵉ en Difficile, du 30ᵉ en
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

Mesures moyennes du chapitre 1 des campagnes livrées (niveaux 4 à 40, 120 parties par joueur ; le
chapitre 2 est plus bas, dans « Ce que font les mécaniques »). Facile n'a pas changé depuis la
v0.1 ; Normal et Difficile sont ceux de la v0.2 :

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

Chaque campagne compte 80 niveaux (`campaign::CAMPAIGN_LEN`) en trois chapitres : 1 à 40
(`CHAPTER1_LEN`), 41 à 60 (`CHAPTER2_END`), puis 61 à 80 (v0.5). Elles sont stockées dans `assets/levels_easy.json`,
`levels_normal.json`, `levels_hard.json` et `levels_expert.json`, des tableaux JSON de `LevelDef`
(nanoserde) embarqués avec `include_str!`. `campaign(skill)` les charge.

Les mécaniques arrivent dans le même ordre dans les quatre campagnes :

- niveaux 1 à 3 (`campaign::OPENERS`, v0.4.1) : la grille du niveau 4 en plus petit, propre à chaque
  difficulté (`gen::opener_params` : 55, 70 puis 85 % des véhicules, au plus 2, 3 puis 4 couleurs, plus de
  marge). Ils remplacent les trois tutoriels ; `cargo run --release --example genlevels -- --ouverture` les
  régénère sans toucher aux niveaux 4 à 60 ;
- le tutoriel (`campaign::tutorial_levels()`), joué à part au premier lancement et relancé par le bouton
  « ? » du menu :
  1. deux voitures libres ;
  2. une voiture bloquée doit attendre ;
  3. la couleur de tête est enterrée et il faut garer un bloqueur ;
- niveau 6 : camionnettes ; bus à partir du 13 ;
- niveau 8 : 5 places ouvertes et 2 verrouillées (avant : 4 ouvertes, aucune verrouillée ; Expert :
  4 ouvertes et 3 verrouillées) ;
- niveau 11 : premier garage, avec 2 voitures ; jamais plus de 4 voitures par garage ;
- tous les 5 niveaux : un niveau difficile (`tier` 1), et `tier` 2 aux gros pics ; le niveau suivant
  est une respiration ;
- niveaux 41 à 60 : le chapitre 2, avec les groupes et les barrières ;
- niveaux 61 à 80 : le chapitre 3, avec le banc.

### Le chapitre 2

Les niveaux 1 à 40 n'ont pas changé depuis la v0.2.3 (un test compare leur empreinte), si bien que
`CAMPAIGN_VERSION` n'a pas bougé et que la progression des joueurs reste valable. Les niveaux 41 et
46 sont faits main et identiques dans les quatre campagnes (`campaign::chapter2_intro_levels()`,
avec 5 places ouvertes et 2 verrouillées, Expert compris) ; les autres viennent de
`gen::campaign_params(42..=60)`, sur une progression de 0,6 à 1,0, avec les mêmes dents de scie.
Leurs mécaniques sont données par `gen::chapter2_mechanics` :

| Niveaux | Rôle | Contenu |
|---|---|---|
| 41 | respiration, fait main | groupes : une voiture et une camionnette vertes, libres ; une file 3, 3, puis 2, 2. La camionnette d'abord gagne, la voiture d'abord perd un siège |
| 42–44 | pratique | une couleur groupée, une marge d'au moins 2 places |
| 45 | pic | deux couleurs groupées |
| 46 | respiration, fait main | barrières : une barrière rouge, k = 1, coupe la voie de la seule voiture bleue ; une voiture rouge libre ; 4 rouges, puis 4 bleus |
| 47–49 | pratique | une barrière, k = 1 |
| 50 | gros pic (pic en Facile) | deux couleurs groupées et une barrière |
| 51–59 | jeu libre, pic au 55 | groupes (51, 53, 58), barrière (52, 54 avec k = 2, 56), les deux (55, 57, 59 avec k = 2) |
| 60 | gros pic (pic en Facile) | deux couleurs groupées et une barrière, k = 2 |

- **Expert** (réglage 5 de la sélection) : une seule pratique par mécanique (42 et 47), des groupes
  sans pratique aux 43–44, puis des mélanges dès le 48 (48 : k = 1 ; 49, 50, 52, 58 : k = 2 ;
  54 : k = 3).
- **Au plus 2 mécaniques par niveau**, en comptant les garages : un niveau à groupes et à barrière
  n'a pas de garage.
- **Niveaux de pratique** : taillés comme une respiration (une couleur de moins, moins denses),
  sans garage, avec une `tightness` d'au plus 0,45 (0,2 en Expert, qui n'a que 4 places) pour laisser
  2 places de marge.

Pour chaque niveau généré, l'outil de campagne exige en plus, au choix entre les candidats :
- les mécaniques prévues (nombre de couleurs groupées, de barrières, et leur k) ;
- groupes : au moins 1 piège de remplissage (2 sur un pic), et un anticipateur qui baisse d'au moins
  0,05 par rapport au même niveau dont la file est dégroupée (`gen::without_groups`) ;
- barrières : un leurre, et un anticipateur qui baisse d'au moins 0,05 par rapport au même niveau
  sans barrière (`gen::without_barriers`), ou un nombre minimal de places qui monte ;
- pratique : une marge d'au moins 2 places (vérifiée aussi par les tests) ;
- en Facile, un anticipateur à au moins 0,7.

Ce sont des pénalités, pas des refus, et elles ne sont pas toutes tenues. Recompte sur les campagnes
livrées (400 parties par joueur, une graine ; Facile / Normal / Difficile / Expert) :

| Exigence | Facile | Normal | Difficile | Expert |
|---|---|---|---|---|
| Groupes : assez de pièges | 10/12 | 12/12 | 12/12 | 14/14 |
| Groupes : anticipateur − 0,05 | 11/12 | 11/12 | 11/12 | 12/14 |
| Barrières : anticipateur − 0,05, ou places minimales + 1 | 7/11 | 5/11 | 5/11 | 8/12 |
| Barrières : leurre | 11/11 | 11/11 | 11/11 | 12/12 |
| Pratique : marge d'au moins 2 places | 6/6 | 6/6 | 6/6 | 2/2 |
| Anticipateur dans sa bande (± 0,02), hors pratique | – | 11/12 | 12/12 | 16/16 |

En mode infini, où les pièges ne sont qu'une pénalité, les niveaux à groupes en ont assez sauf en
Facile (6 sur 22), où le plan sert vite chaque véhicule et laisse rarement une voiture de la couleur
groupée libre au mauvais moment.

### Le chapitre 3

Les niveaux 1 à 60 n'ont pas changé (un test compare leur empreinte complète à celle de la v0.4.2), si bien
que `CAMPAIGN_VERSION` n'a pas bougé et que personne ne perd sa progression. Le chapitre 3 s'ouvre au niveau
60 fini, ou avec 30 étoiles dans le chapitre 2 ; il a sa propre progression (`SaveData::unlocked3`).

Le niveau 61 est fait main et identique dans les quatre campagnes (`campaign::bench_intro_level()`) : une
grille 4×5, trois voitures libres, **2 places ouvertes et aucune cadenassée**, et la file rouge, bleu, vert,
puis 3 bleus, 3 verts, 3 rouges. Sans banc, il faut trois places ; avec, deux suffisent. Les niveaux 62 à 80
viennent de `gen::campaign_params(62..=80)`, sur une progression de 0,7 à 1,0, avec les mêmes dents de scie
(pics au 65 et au 75, gros pics au 70 et au 80, simples en Facile). Le banc est partout, avec au plus une autre
mécanique, garages compris (`gen::chapter3_mechanics`) :

| Niveaux | Rôle | Contenu |
|---|---|---|
| 61 | respiration, fait main | le banc seul |
| 62–64 | pratique (Expert : 62 seulement) | le banc seul, une marge d'au moins 2 places |
| 65, 66, 71, 76 | | le banc, garages permis |
| 67, 69, 72, 74, 78 | | banc et une couleur groupée |
| 70, 75 | gros pic, pic | banc et deux couleurs groupées |
| 68, 73, 77 | | banc et une barrière (k = 1 ; Expert, 73 et 77 : k = 2) |
| 79, 80 | | banc et une barrière, k = 2 (Expert, 80 : k = 3) |

L'outil de campagne exige en plus, pour chaque niveau du chapitre 3, que le banc fasse gagner au moins une
place sur le par (exigence ferme ; les tests le prouvent : sans banc, chaque niveau est insoluble avec ce par), et les
exigences des groupes et des barrières du chapitre 2. Places de par gagnées grâce au banc, niveaux 61 à 80 :

| Campagne | Gain moyen | Détail |
|---|---|---|
| Facile | 1,15 | 1 partout, sauf 68 (3) et 75 (2) |
| Normal | 1,1 | 1 partout, sauf 67 (3) |
| Difficile | 1,25 | 1 ou 2, et 3 au 78 |
| Expert | 1,6 | de 1 à 4 (62 : 4) |

Mesures du chapitre 3 par tier (120 parties par joueur ; les niveaux de pratique sont dans le tier 0) :

| Campagne | Niveaux | Hasard | Glouton | Anticipateur | Places minimales |
|---|---|---|---|---|---|
| Facile | normaux (15) | 0,44 | 0,84 | 0,94 | 1,5 |
| Facile | difficiles (4) | 0,05 | 0,56 | 0,90 | 2,0 |
| Normal | normaux (15) | 0,01 | 0,32 | 0,84 | 3,3 |
| Normal | difficiles (2) | 0,00 | 0,05 | 0,59 | 4,0 |
| Normal | très difficiles (2) | 0,00 | 0,01 | 0,40 | 4,5 |
| Difficile | normaux (15) | 0,01 | 0,20 | 0,63 | 3,9 |
| Difficile | difficiles (2) | 0,00 | 0,01 | 0,38 | 4,5 |
| Difficile | très difficiles (2) | 0,00 | 0,01 | 0,26 | 5,0 |
| Expert | normaux (15) | 0,01 | 0,09 | 0,43 | 3,4 (sur 4) |
| Expert | difficiles (2) | 0,00 | 0,00 | 0,21 | 4,0 (sur 4) |
| Expert | très difficiles (2) | 0,00 | 0,00 | 0,10 | 4,0 (sur 4) |

Le chapitre 3 tient les bandes du chapitre 2 aux mêmes rôles (l'anticipateur joue avec le banc). Les places
minimales y sont mesurées avec le banc : la même pression sur les places demande donc un niveau plus serré.

### Régénérer les campagnes

```sh
cargo run --release --example genlevels -- --chapter3
```

`--chapter3` garde tels quels les niveaux 1 à 60 du fichier existant (par compris) et ne génère que
les niveaux 61 à 80. C'est le mode à utiliser. `--chapter2` garde les niveaux 1 à 40 et régénère les
chapitres 2 et 3. Sans option, l'outil régénère tout : les niveaux 1 à
40 sortent identiques tant que le générateur n'a pas changé pour eux (les mécaniques tirent leurs
hasards d'un flux à part), mais il faut alors vérifier le test `chapter1_is_unchanged`, et monter la
version de la campagne s'il échoue. On peut ne régénérer qu'une partie :
`cargo run --release --example genlevels -- normal hard --chapter3`.

Pour chaque niveau, l'outil génère des candidats avec des graines fixes, ce qui rend les fichiers
reproductibles : 12 en Facile (64 au chapitre 2), 160 en Normal et en Difficile, 240 en Expert,
mesurés en parallèle. Il mesure chacun avec `difficulty()` (au chapitre 2, aussi sans ses groupes et
sans ses barrières) et garde le plus proche des cibles. En Facile : note au centre de sa bande,
`min_slots` dans sa bande, anticipateur au moins à 70 %. En Normal, Difficile et Expert :
anticipateur dans sa bande (`GenParams::look`) et près de son centre, puis `min_slots` assez haut.
Il réécrit ensuite les fichiers demandés et affiche un tableau par niveau : paramètres,
voitures/camionnettes/bus, garages, places, passagers, densité, mesures avec la bande visée, puis
couleurs groupées, barrières (k), pièges, leurres, le par avec et sans banc, et l'anticipateur sans
groupes / sans barrières / sans banc. Il faut quelques minutes (le chapitre 3 : environ 5 minutes sur un
Mac chargé).

Pour changer la progression du chapitre 1, modifier `campaign_params` ou les courbes (`curve`,
`look_band`) dans `src/gen.rs`, relancer l'outil, puis `cargo test --lib`. **Monter ensuite la
version de la campagne régénérée** dans `campaign::CAMPAIGN_VERSION` : la sauvegarde efface alors la
progression de cette campagne-là, dont les étoiles se rapportaient aux anciens niveaux.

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

**Mécaniques** (`gen::endless_mechanics`, choisies par `(n, skill)` seulement) :
- groupes à partir du niveau 10 (15 en Facile, 1 en Expert), un niveau sur deux ; une couleur
  groupée, deux sur les pics ;
- barrières à partir du niveau 20 (25 en Facile, 5 en Expert), sur les niveaux sans groupes et sur
  les pics ; une barrière, deux sur les gros pics ; k = 1, puis 2 en fin de rampe (Expert : un de
  plus sur les gros pics, jusqu'à 3 ; Facile : toujours 1) ;
- le premier niveau de chaque mécanique la présente seule et n'est pas un pic : comme les seuils
  tombent sur des pics, c'est le niveau suivant (groupes au 11, 16 ou 1 ; barrières au 21, 26 ou
  6), et l'interface peut y afficher sa bannière (`gen::endless_mechanics_intro`) ;
- au plus 2 mécaniques par niveau, garages compris : un niveau à groupes et à barrière n'a pas de
  garage ;
- en Facile, un niveau à mécanique demande un anticipateur à au moins 0,6 ;
- les niveaux sans mécanique sont exactement ceux de la v0.2.3 ;
- **le banc** (v0.5) à partir du niveau 30 (35 en Facile, 10 en Expert), un niveau sur trois. Comme les seuils
  tombent sur des pics, le premier niveau à banc est le 31, le 36 ou le 11 : il présente le banc seul, sans
  garage. Un niveau à banc garde au plus une autre mécanique (les groupes plutôt que les barrières), sans
  garage. Les niveaux sans banc sont exactement ceux de la v0.4.2 (un test compare l'empreinte des 194
  niveaux sans banc, graines de test, niveaux 1 à 60), et chaque niveau à banc y gagne au moins une place
  de par (46 niveaux sur 240).

Mesures du mode infini en v0.5 (graines du jeu, 200 parties par joueur, `report_endless_bench`), glouton /
anticipateur :

| | Niveaux 1–10 | 11–20 | 21–40 | 41–60 |
|---|---|---|---|---|
| Facile | 1,00 / 1,00 | 0,82 / 1,00 | 0,92 / 1,00 | 0,76 / 0,99 |
| Normal | 0,69 / 0,99 | 0,37 / 0,96 | 0,19 / 0,73 | 0,14 / 0,68 |
| Difficile | 0,36 / 0,80 | 0,10 / 0,59 | 0,08 / 0,50 | 0,04 / 0,49 |
| Expert | 0,06 / 0,43 | 0,03 / 0,37 | 0,02 / 0,39 | 0,01 / 0,22 |

Les niveaux sans banc sont ceux de la v0.4.2 au bit près, et les joueurs simulés y jouent comme avant (la
génération, qui dépend d'eux, sort les mêmes niveaux). L'ancien tableau ci-dessous n'a pourtant pas pu être
reproduit à l'identique sur ces niveaux : on ne connaît pas son protocole exact. Le nouveau tableau sert de
référence à partir de la v0.5. L'ancien, pour mémoire :

| | Niveaux 1–10 | 11–20 | 21–40 | 41–60 |
|---|---|---|---|---|
| Facile | 1,00 / 1,00 | 0,87 / 1,00 | 0,84 / 0,97 | 0,80 / 1,00 |
| Normal | 0,61 / 0,95 | 0,50 / 0,89 | 0,22 / 0,72 | 0,14 / 0,66 |
| Difficile | 0,27 / 0,85 | 0,17 / 0,60 | 0,06 / 0,48 | 0,04 / 0,50 |
| Expert | 0,02 / 0,40 | 0,02 / 0,29 | 0,02 / 0,32 | 0,02 / 0,31 |

Avant les mécaniques, la v0.2.3 donnait en Normal 0,59 / 0,94 (11–20), 0,23 / 0,74 (21–40) et
0,19 / 0,73 (41–60) ; en Difficile 0,19 / 0,63, 0,08 / 0,55 et 0,07 / 0,45.

Le générateur ne mesure l'anticipateur que sur 12 parties : la bande est visée de plus loin qu'en
campagne, et environ la moitié des niveaux tombent exactement dedans.

Temps de génération en natif (`timing_sweep` : niveaux 1 à 60, 25 graines chacun, sur un Mac
Apple Silicon) : moyenne 0,7 / 11,0 / 14,6 / 8,0 ms, pire cas 8 / 63 / 60 / 39 ms (Facile /
Normal / Difficile / Expert). Les mécaniques coûtent peu : un placement de barrières, le compte des
pièges et un élagage de plus dans le solveur. Le module WASM est environ 1,5 fois plus lent :
largement sous le budget de 300 ms.

## Ce que font les mécaniques

L'anticipateur, avec la mécanique et sur le même niveau sans elle (file dégroupée, ou barrières
retirées) :

| | Facile | Normal | Difficile | Expert |
|---|---|---|---|---|
| Chapitre 2, niveaux à groupes (12 ; 14 en Expert) | 0,87 / 1,00 | 0,71 / 0,91 | 0,57 / 0,86 | 0,32 / 0,47 |
| Chapitre 2, niveaux à barrières (11 ; 12 en Expert) | 0,91 / 0,94 | 0,78 / 0,82 | 0,59 / 0,66 | 0,35 / 0,45 |
| Mode infini, niveaux à groupes | 0,98 / 1,00 | 0,69 / 0,85 | 0,51 / 0,73 | 0,33 / 0,43 |
| Mode infini, niveaux à barrières | 0,98 / 0,97 | 0,68 / 0,67 | 0,46 / 0,50 | 0,29 / 0,25 |
| Chapitre 3, niveaux à banc (19, sans le 61) | 0,93 / 0,91 | 0,76 / 0,47 | 0,57 / 0,27 | 0,37 / 0,01 |
| Mode infini, niveaux à banc (9 ; 10 ; 10 ; 17 sur 60) | 1,00 / 0,97 | 0,72 / 0,33 | 0,54 / 0,23 | 0,28 / 0,04 |

- **Le banc compte beaucoup** : sans lui, à places égales, l'anticipateur perd 0,3 en Normal et en
  Difficile, et ne gagne presque plus en Expert. C'est voulu : chaque niveau à banc a été choisi pour y
  gagner au moins une place de par. En Facile, où les niveaux ont de la marge, il ne sert qu'au par.

- **Les groupes comptent vraiment** : ils retirent 0,1 à 0,25 à l'anticipateur. Le glouton, qui prend
  un véhicule libre de la couleur de tête, tombe dans les pièges de remplissage ; l'anticipateur
  voit un siège perdu à deux coups, mais pas un remplissage qui se joue plus loin.
- **Les barrières comptent peu pour l'anticipateur.** En mode infini, l'effet moyen est à peu près
  nul : elles retirent des coups autant qu'elles en piègent, et le générateur n'y vérifie que le
  leurre (une barrière qui barre un véhicule libre au départ), comme le prévoit la sélection. En
  campagne, l'outil choisit les candidats où elles comptent, mais n'en trouve pas toujours. Rendre
  les barrières plus décisives (choisir la case par l'effet mesuré, viser des couleurs C plus
  enfouies) reste à faire.
- Mesures du chapitre 2 par tier (120 parties par joueur ; les niveaux de pratique, plus lâches,
  sont dans le tier 0) :

| Campagne | Niveaux | Hasard | Glouton | Anticipateur | Places minimales |
|---|---|---|---|---|---|
| Facile | normaux (14) | 0,48 | 0,79 | 0,94 | 1,6 |
| Facile | difficiles (4) | 0,15 | 0,28 | 0,80 | 2,0 |
| Normal | normaux (14) | 0,02 | 0,40 | 0,83 | 3,1 |
| Normal | difficiles (2) | 0,00 | 0,04 | 0,58 | 4,0 |
| Normal | très difficiles (2) | 0,00 | 0,06 | 0,52 | 4,5 |
| Difficile | normaux (14) | 0,02 | 0,39 | 0,72 | 3,3 |
| Difficile | difficiles (2) | 0,00 | 0,04 | 0,38 | 4,0 |
| Difficile | très difficiles (2) | 0,00 | 0,01 | 0,25 | 4,0 |
| Expert | normaux (14) | 0,00 | 0,13 | 0,42 | 3,3 (sur 4) |
| Expert | difficiles (2) | 0,00 | 0,01 | 0,17 | 3,5 (sur 4) |
| Expert | très difficiles (2) | 0,00 | 0,00 | 0,12 | 3,5 (sur 4) |

## Le défi du jour (v0.7)

Spécification et mesures : `docs/idees/defi_du_jour.md` (§3, §4 et §12). En bref :

- **Le niveau** a la forme du niveau 22 de l'infini Difficile (grille 6×8, 5 couleurs, `tightness` 0,91), sans
  ses mécaniques. Ses mécaniques viennent seulement de ses 1 ou 2 modificateurs (`defi::modifiers`), au plus deux
  par niveau, garages compris.
- **La graine** dérive du numéro du jour (`defi::seed`). Le générateur ne doit rien assouplir, et le niveau doit
  porter ce que ses modificateurs annoncent ; sinon, on prend la graine suivante, au plus 8 fois.
- **La difficulté** (`defi::calibrate`, l'anticipateur sur 40 parties par niveau, 396 jours) : 0,60 en moyenne,
  comme le vrai niveau 22 de l'infini Difficile. Selon le modificateur, de 0,49 (les groupes) à 0,66 (le petit
  parking). Les barrières, les bus et le petit parking visent une bande plus basse de 0,1 (`LOOK_SHIFT`), parce
  qu'ils sortaient plus faciles.
- **La preuve** : les défis du 01/12/2026 au 31/12/2027 sont prouvés et rejoués, et leur empreinte est figée
  (`defis_of_the_period_are_solvable_and_frozen`, `DEFIS_2027`). Un générateur qui changerait un défi déjà publié
  fait échouer ce test.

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
cargo test --lib                     # tout, y compris les quatre campagnes
cargo test --release --lib -- --nocapture   # idem, avec les temps du mode infini (vérifiés < 300 ms)
cargo test --release --lib calibrate -- --ignored --nocapture   # rapport de calibrage complet
cargo test --release --lib timing_sweep -- --ignored --nocapture   # temps sur 25 graines par niveau
```

Les tests des mécaniques : règles du moteur (groupes, siège perdu, barrière, défaite sans coup,
aimant par groupes entiers, banc et sa priorité, lecture des anciens JSON) ; modèle compact contre moteur et
solveur contre l'oracle naïf, sur des niveaux avec groupes, barrières et banc ; témoin avec mécaniques et
banc ; calendrier du mode infini ; niveaux 41, 46 et 61 (la leçon de chacun) ; chapitre 1 et niveaux 1 à 60
inchangés (empreintes) ; niveaux infinis sans banc inchangés (empreinte) ; mécaniques, leurres, marges et
gain du banc des chapitres 2 et 3.

Les niveaux que le joueur reçoit (v0.9) :
- les quatre campagnes, le tutoriel et les niveaux faits main : prouvés et rejoués gagnants
  (`campaigns_are_valid_solvable_and_well_formed`, `tutorials_are_valid_and_solvable`) ;
- le mode infini, **avec les graines du jeu** (`endless_seed`, comme `main.rs`), niveaux 1 à 100 de chaque
  difficulté : jamais le niveau de secours, prouvés et rejoués (`game_endless_levels_are_proven_and_replayed`).
  Les autres tests de l'infini utilisent des graines de test ;
- les défis du jour jusqu'au 31/12/2027 (voir plus haut).

Au-delà, la garantie tient à la construction : `generate` n'accepte un niveau que si le solveur le résout et si
sa solution gagne dans le moteur ; sinon, il sort un niveau de secours, trivial (`fallback_is_solvable`).

`cargo test --release --lib report_endless_bench -- --ignored --nocapture` mesure le mode infini avec le
banc ; `probe_bench` sonde le générateur sur des paramètres du chapitre 3.
