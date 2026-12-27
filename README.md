# Bouchon !

Un puzzle de parking et de foule colorée, écrit en Rust avec [macroquad](https://github.com/not-fl3/macroquad).
Jouable dans le navigateur (WebAssembly) et sur Android (APK).

- **Jouer dans le navigateur** : https://guiwald.github.io/bouchon/
- **Android** : l'APK est sur la page [Releases](https://github.com/Guiwald/bouchon/releases) (voir `docs/android.md`).
- **Ce qui change d'une version à l'autre** : [`CHANGELOG.md`](CHANGELOG.md).

## Règles

- Touche un véhicule : il file tout droit, dans le sens de sa flèche. Si sa voie est libre jusqu'au bord, il sort,
  fait le tour par le périphérique et se gare sur une place d'attente. Sinon, il cogne et revient (sans pénalité).
- Les passagers attendent en file. Celui de devant monte dans le véhicule garé de sa couleur, le plus ancien
  d'abord. Plein, le véhicule s'en va et libère sa place.
- Toutes les places prises et personne ne peut monter : c'est le **bouchon**, la partie est perdue. Elle l'est
  aussi quand plus aucun coup n'est possible, ou quand un véhicule ne pourra plus jamais se remplir.
- **Groupes de voyageurs** (chapitre 2) : une couleur voyage par 2 ou 3, et un groupe monte d'un bloc dans un
  véhicule qui a assez de places libres pour tous. Un siège qui ne peut plus être rempli fait perdre.
- **Barrières de couleur** (chapitre 2) : une barrière coupe une voie jusqu'à ce que assez de véhicules de sa
  couleur soient partis pleins (le chiffre affiché).
- **Le banc** (chapitre 3) : touche la personne en tête de file (ou le banc) pour l'asseoir à côté. La file
  avance, et elle monte la première dès qu'un véhicule garé de sa couleur a un siège libre. Le banc n'a
  qu'une place et reste pris jusque-là ; un groupe ne s'assoit pas.
- Voiture : 4 passagers. Camionnette (2 cases) : 6. Bus (3 cases) : 10.
- **Garages** : ils font sortir leurs voitures une à une, quand la case devant eux est libre. On voit la couleur
  de la prochaine voiture et le nombre restant.
- **Bonus**, débloqués au fil des victoires et présentés chacun par une carte : *Annuler* le dernier coup (après
  3 victoires), *+ Place* ouvre une place cadenassée (après 7), *Aimant* fait passer devant les passagers qui
  rempliront les véhicules déjà garés (après 12), *Grue* sort un véhicule bloqué et le pose sur une place
  libre (après 18 : on touche le bouton, puis le véhicule), *Mélanger* échange les couleurs des véhicules du
  parking de même taille pour que les couleurs attendues en premier soient faciles à sortir (après 25 : le
  mélange est montré, un second toucher le valide). Deux sont offerts au déblocage, puis chaque victoire
  rapporte celui dont la réserve est la plus basse (5 au plus). Après une défaite, le bouton de secours ne
  propose qu'un bonus qui sauve la partie.
- **Indice du siège perdu** (niveaux à groupes) : l'ampoule, en haut, le fait prendre pour la partie. Un coup
  qui ferait perdre un siège fait alors trembler le véhicule, avec une bulle « 1 siège perdu » ; un second
  toucher le joue quand même. Le niveau ne rapporte plus que ★★ au plus.
- **Étoiles** : ★ niveau gagné, ★★ sans bonus (Annuler permis), ★★★ en plus sans annuler, sans indice et sans
  jamais occuper plus de places que le « par » (le minimum calculé par le solveur, marqué par une barre dorée
  au-dessus des places). Seule l'amélioration d'un niveau rapporte des étoiles ; une réserve de bonus pleine
  en rapporte une.
- **Boutique** : les étoiles s'y dépensent en cosmétiques (motifs de voitures, thèmes de parking, chapeaux de
  la foule, effets de victoire), qui apparaissent au fil des victoires (le dernier de chaque rayon, par une
  prouesse), et en bonus (6 étoiles l'un). Le mode Expert s'ouvre à 45 étoiles gagnées.
- **Tutoriel** : au premier lancement, trois écrans (toucher une voiture, une voiture bloquée, garer en
  attendant son tour), qu'on peut passer (⏭). Le bouton « ? » du menu le relance.
- **Défaite expliquée** : la cause s'éclaire sur le plateau, une frise montre jusqu'où la partie restait
  gagnable, et « Reprendre là » y ramène.
- **Confort** : maintenir un véhicule montre son trajet avant de jouer (le coup part au relâchement) ; appui
  long sur la file pour repérer une couleur ; coup de pouce gradué après quelques échecs (2 en Facile, 5 en
  Expert) ; réglages Rapide (animations accélérées) et Vibrations (Android, et Chrome sur Android). Le bouton
  Retour d'Android (Échap sur ordinateur) ferme d'abord ce qui est ouvert (une carte, la Grue ou le mélange en
  attente), puis revient à l'écran d'avant ; depuis le menu, l'appli passe en arrière-plan.
- **Musique** : une petite boucle synthétisée par le code, en sol majeur à 100 battements par minute. Chaque
  véhicule qui part plein fait avancer la grille d'accords d'un cran et sonne une note de clochette ; si rien
  ne part pendant quelques secondes, les accords avancent seuls. Les menus ont leur propre thème, une musique
  achetée sous licence, qui commence au début du morceau au lancement.
  Elle a son réglage, à côté de Son ; une sauvegarde d'avant la v0.4 le prend sur Son.
- **Alerte de danger** : quand il ne reste qu'une place libre (ou aucune), le cadre des places pulse en orange,
  un panneau « ! » s'allume et la musique passe en mineur, avec un tic-tac. Elle retombe dès qu'une place se
  libère.
- Une forme par couleur (rond, triangle, carré…) aide à distinguer les couleurs ; désactivable dans le menu.
- **Quatre difficultés** (Facile, Normal, Difficile, Expert), chacune avec sa campagne de 80 niveaux en trois
  chapitres et sa progression ; plus un mode infini procédural par difficulté. En Expert, 4 places ouvertes au
  lieu de 5. Le chapitre 2 (niveaux 41 à 60) s'ouvre au niveau 40, ou avec 60 étoiles dans le chapitre 1 ; le
  chapitre 3 (niveaux 61 à 80, le banc) au niveau 60, ou avec 30 étoiles dans le chapitre 2. En mode infini,
  le banc arrive au niveau 31 (36 en Facile, 11 en Expert), un niveau sur trois.
- **Défi du jour** (après 10 victoires) : un niveau par jour, le même pour tout le monde, en Difficile, avec 1
  modificateur en semaine et 2 le week-end, chacun présenté comme un compromis (« Le banc, mais une place de
  moins »). Essais illimités : un essai compte dès son premier coup, et la réussite au premier essai rapporte
  une étoile de plus (jusqu'à 4 par jour, seule l'amélioration paie). Seuls Annuler et l'indice y sont permis.
  Un calendrier garde chaque jour depuis le n° 1 (01/12/2026), rejouable ; « Partager » copie un texte sans
  rien dévoiler du niveau (numéro, date, code du niveau, étoiles, essais). Le défi suit la date locale.
- **Six langues** : français, anglais, italien, castillan, valencien et irlandais (gaeilge). La langue du
  navigateur est choisie au premier lancement (l'anglais si le jeu ne l'a pas) ; on la change depuis le menu.

Chaque niveau est **prouvé résoluble** sans bonus, avec les seules places ouvertes, par un solveur.

## Développement

```bash
cargo run --release            # version bureau
cargo test --release           # tout : règles, solveur, générateur, niveaux, musique, sauvegarde, traductions
cargo test --lib --release     # sans les tests de l'application (sauvegarde, traductions)
cargo test -p quad-snd --release mixer   # le mixeur audio corrigé (vendor/quad-snd) ; la CI lance les deux
./scripts/build_web.sh         # version web dans dist/
python3 -m http.server -d dist 8795
```

Le thème des menus est un fichier sous licence, qui n'est **pas** dans ce dépôt public : sans lui, tout se
construit, avec un avertissement, et les menus gardent un thème synthétisé. Pour l'avoir en local, voir
`assets/sous_licence/LISEZMOI.md` (la CI le prend dans un dépôt privé).

- `src/logic.rs` : les règles, sans rendu (testées).
- `src/solver.rs`, `src/gen.rs`, `src/campaign.rs` : solveur, générateur procédural, campagnes
  (`assets/levels_*.json`, régénérées par `cargo run --release --example genlevels`, voir `docs/levels.md`).
- `src/defi.rs` : le défi du jour (date, graine, modificateurs, niveau, empreinte) ; `src/defi_ui.rs` son écran,
  `src/clock.rs` la date locale et la copie. `./scripts/defi_wasm.sh` vérifie que les défis sont les mêmes en
  WASM qu'en natif. Les choix sont dans `docs/idees/defi_du_jour.md`.
- `testdata/` : sauvegardes témoins, une par version publiée depuis la v0.1.1, produites par le code de chacune
  et chargées par les tests (voir son `README.md`).
- `src/music.rs` : la musique, synthétisée par le code, et son mélange (sans macroquad, testée). Les choix sont
  dans `docs/idees/musique.md` ; le thème des menus sous licence, `build.rs` et `src/sfx.rs` (§8).
- `src/main.rs`, `src/play.rs`, `src/gfx.rs`, `src/sfx.rs`, `src/save.rs`, `src/i18n.rs` : application macroquad
  (menus, jeu, dessin vectoriel, sons synthétisés, sauvegarde, traductions).
- `vendor/quad-snd/` : la bibliothèque audio de macroquad, copiée et corrigée (voir son `BOUCHON.md`).
- `vendor/macroquad/` : la bibliothèque graphique, copiée pour corriger son atlas de lettres (voir son `BOUCHON.md`).
- `.github/workflows/` : la version web part sur GitHub Pages à chaque push sur `main` ; l'APK Android est
  construit par la CI (voir `docs/android.md`).
- `docs/design_recherche.md` : la recherche de game design sur le genre, qui a guidé les choix.
- `docs/v1.0.md` : ce que contient la version 1.0, les étapes pour y arriver et la check-list d'essai ;
  `docs/v0.9_audit.md`, l'état des critères de qualité à la candidate.

Jeu original : il reprend les mécaniques d'un genre de puzzle mobile, avec son propre nom, ses propres graphismes
(tout est dessiné par le code), ses sons (synthétisés, sauf le thème des menus, acheté sous licence) et ses
niveaux (générés).

## Crédits

- Police [Lilita One](https://fonts.google.com/specimen/Lilita+One) (Juan Montoreano), licence SIL OFL 1.1
  (`assets/fonts/OFL.txt`).
- Code sous licence MIT.
- Le thème des menus est « Let's Start », de Daniel Nunez (Game Menu Music Pack), acheté sous licence
  GameDev Market. Il ne fait pas partie du code sous licence MIT et n'est pas dans ce dépôt : seul le jeu
  construit le contient.
