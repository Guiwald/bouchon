# Musique et alerte de danger (v0.4)

Spécification courte, écrite avant le code comme le demande `docs/v1.0.md` §2. Elle tranche les trois questions
ouvertes du §2.1. Toutes les valeurs se retouchent en haut de `src/music.rs` : Guillaume juge à l'oreille.

**En bref.**
- **Style** : un petit groove de boîte à jouets, rond et sautillant, en sol majeur, à 100 battements par minute.
- **Par défaut** : la musique est active. Une ancienne sauvegarde prend la valeur de son réglage Son.
- **« Change de couleur »** : le mode passe de sol majeur à sol mineur, la basse martèle, et un tic-tac s'ajoute.
- **« Avance d'un pas »** : chaque départ fait passer l'accord suivant et sonne une note de clochette.

## 1. Le style et le tempo

- **Le groove** : une basse ronde, des accords piqués sur les contretemps (un timbre de marimba), une grosse caisse
  douce sur les temps 1 et 3, un claquement léger sur 2 et 4, un shaker sur les croches.
- **100 battements par minute, en 4/4.** Le jeu n'a pas de chrono : il faut une allure de marche, vivante sans
  presser. Les timbres sont piqués et courts, pour laisser la place aux bruitages.
- **Sol majeur.** Le klaxon joue sol et si, deux notes de l'accord de sol. La fanfare de victoire est un arpège de
  do majeur, le IVe degré de la tonalité. Les bruitages tombent donc juste.
- **Les accords** : sol, mi mineur, do, ré (I–vi–IV–V). Chaque accord est une boucle d'une mesure (2,4 s).

## 2. Coupée ou non par défaut

- **Active par défaut.** La check-list du §4 dit « au démarrage, il y a le son et la musique ».
- **Une sauvegarde d'avant la v0.4** prend la valeur de son réglage Son. Un joueur qui avait coupé le son
  n'entend donc pas la musique arriver d'un coup.
- Le réglage « Musique » est indépendant de « Son » : on peut garder les bruitages sans la musique, et inversement.

## 3. « La musique change de couleur »

On change le **mode**, pas le filtre.
- **Le mode** : sol majeur devient sol mineur. Les accords deviennent sol mineur, mi bémol, do mineur et ré 7.
- **La basse** martèle des croches régulières au lieu de sautiller.
- **Un tic-tac** de bloc de bois s'ajoute sur les croches, entre 1,2 et 1,6 kHz.
- Le passage de l'un à l'autre est un fondu de 0,15 s, dans les deux sens.

Pourquoi pas un filtre (`docs/design_recherche.md` §5 parle de « musique filtrée ») : un haut-parleur de téléphone
ne rend presque rien sous 300 Hz. Un filtre qui coupe les aigus y sonne comme une musique plus faible, pas comme
une alerte. Le passage en mineur et le tic-tac s'entendent dans le médium, là où le téléphone est fort.

## 4. « Elle avance d'un pas à chaque départ »

- **Chaque véhicule qui part plein fait avancer la grille d'accords d'un cran** (sol → mi mineur → do → ré → sol…).
  La musique progresse avec le joueur. Pendant qu'il réfléchit, elle tourne sur l'accord du moment.
- **Une note de clochette sonne en même temps**, 0,3 s après le départ, juste après le klaxon. C'est une note de
  l'accord qui arrive. Au fil des départs, ces notes dessinent une mélodie de 8 notes, qui suit le mode : la même
  mélodie, en mineur pendant l'alerte.
- **Chaque niveau repart sur sol.** Les menus ont leur propre thème (v0.4.1, §7).
- Les accords changent au moment du départ, pas sur un temps fort : le jeu ne sait pas où en est la mesure à
  l'image près. Les accords sont piqués, donc le changement s'entend au coup suivant.

## 5. L'alerte de danger

- **Quand** : il reste au plus une place libre (zéro compris : l'alerte ne s'éteint pas quand la dernière place se
  prend), alors que des véhicules attendent encore d'être garés. L'alerte retombe dès qu'une place se libère, ou à
  la fin de la partie.
- **Ce qu'on voit** : le cadre des places pulse en orange au rythme de la musique (1,7 Hz, sous la limite de 3
  éclairs par seconde). Un panneau triangulaire avec un « ! » s'allume sur le cadre. La dernière place libre garde
  son mot « Dernière ».
- **Sans la couleur** (critère d'accessibilité du §3) : la pulsation, le panneau et le mot.
- **Ce qu'on entend** : la couleur mineure du §3, si la musique est active.

## 6. La technique

- **Tout est synthétisé par le code au démarrage**, comme les bruitages, sauf le thème des menus depuis la
  1.1.0 : « Let's Start », un fichier sous licence (§8).
  - Onze boucles à 44,1 kHz : les percussions (deux mesures, la seconde avec une petite relance), le tic-tac,
    les quatre accords en majeur et en mineur, et le thème des menus (v0.4.1).
  - Sept notes de clochette (la mélodie en majeur et en mineur n'en demande pas plus).
  - La synthèse est découpée sur plusieurs images, pour que le menu ne fige pas. Les bruitages ne l'attendent pas.
- **Les boucles partent ensemble et ne s'arrêtent jamais.** Seul leur volume change, par petites rampes : le
  fondu des accords, l'alerte, le réglage et l'atténuation pendant l'écran de victoire ou de défaite. Couper la
  musique, c'est descendre son volume à zéro en 0,3 s.
- **Le mixeur de quad-snd (Android et bureau)** :
  - il cale toute boucle sur une horloge commune, qui part de la première boucle lancée (elle part donc de son
    début) ;
  - il étale chaque changement de volume sur un tampon ;
  - il saute les voix muettes ;
  - il garde les boucles quand la sortie audio ne s'ouvre pas, pour qu'elles reviennent quand elle s'ouvre.
- **La pause et la reprise** :
  - Android : le son descend à zéro avant la pause et remonte à la reprise, dans le thread audio.
  - Web : quand l'onglet est caché, le son descend puis le contexte audio est suspendu, et l'inverse au retour.
- **Le web** n'utilise pas le mixeur de quad-snd mais le plugin JS de macroquad. `web/index.html` lui ajoute
  ce qui manque : des volumes lissés (15 ms) au lieu de marches, et des boucles calées sur l'horloge du
  contexte audio, qui part de même de la première boucle lancée. Au moindre échec, il retombe sur le
  comportement d'origine.
- **Le jeu démarre et se joue même quand l'audio ne s'ouvre pas** : la musique passe par le même chemin que les
  bruitages (v0.3.2).

## 7. Retours sur la v0.4.0 (v0.4.1)

Guillaume, le 30/11 : en jeu avec les effets, la musique rend bien, et le tic-tac de la dernière place plaît.
Mais quand on ne touche plus au jeu, elle tourne sur les mêmes notes ; et le menu pourrait avoir sa musique.
- **La grille avance seule** quand aucun véhicule ne part : au bout de 5 s, puis toutes les deux mesures,
  en fondus lents (0,8 s). Un départ remet le compte à zéro. La note d'un départ est choisie dans l'accord
  où il tombe (deux notes possibles par accord, en alternance), pour rester juste quand la grille a avancé
  seule.
- **Le thème des menus** est une boucle à part, de huit mesures à 90 battements par minute : une nappe
  douce, une basse sur les temps 1 et 3, une mélodie de petit piano électrique, un shaker léger, pas de
  grosse caisse. Accords : sol, mi mineur, do, ré, sol, mi mineur, la mineur et ré, sol. En entrant en jeu,
  il laisse la place à la musique de jeu en 0,8 s, et revient de même.
- Réglages (haut de `src/music.rs`) : `IDLE_SECS`, `IDLE_BARS`, `IDLE_CHORD_FADE`, `MENU_BPM`, `MENU_LEVEL`,
  `MENU_FADE` ; la mélodie et les accords du thème sont `MENU_MELODY` et `MENU_CHORDS`.

**À reprendre (Guillaume, 30/11)** : le thème des menus est « très, très basique » ; il faudra l'améliorer,
peut-être avec un asset (musique) choisi dans la session de gestion des assets, licence vérifiée. Fait : §8.

## 8. Le thème des menus devient « Let's Start » (1.1.0)

Cinq musiques achetées ont été essayées à la place du thème synthétisé (essai du 03/12, branche
`musique-accueil`, `docs/idees/musique_accueil_essai.md` sur cette branche). Le 09/12, Guillaume a choisi
**« Let's Start »** (Daniel Nunez, Game Menu Music Pack, GameDev Market) : une boucle exacte de 80,4 s.
- **Où elle joue** : sur tous les menus (accueil, niveaux, boutique, défi du jour, langues), à la place de la
  boucle synthétisée `LOOP_MENU`. Elle garde sa place dans le mélange : fondus menu ↔ jeu (0,8 s), réglage
  Musique, pause. **La musique des parties ne change pas.**
- **Son volume** : -6,8 dB (`LETS_START_GAIN_DB`, `src/sfx.rs`), pour sonner aussi fort que l'ancien thème
  (-18,3 LUFS, EBU R128), puis `MENU_LEVEL` comme avant. Mesuré par `outils/musique_menus/preparer.sh`.
- **Au lancement, elle part de son début.** Les boucles se calaient sur une horloge commune depuis l'ouverture
  de la sortie audio : un morceau long pouvait partir au milieu. L'horloge des boucles part désormais de la
  première boucle lancée, sur Android et le bureau (mixeur de quad-snd, `vendor/quad-snd/BOUCHON.md`) comme
  sur le web (`web/index.html`). Ensuite, elle tourne sans s'arrêter, muette en partie : en revenant au menu,
  on la retrouve là où elle en est.
- **La licence** (GameDev Market) : usage commercial permis, crédit non exigé, mais le fichier brut ne doit
  jamais être publié. Il n'est donc **pas dans ce dépôt**, qui est public :
  - il vit dans le dépôt privé `Guiwald/assets-jeux` (`bouchon/musique/lets_start.ogg`) ;
  - la CI le récupère avec une clé de déploiement en lecture seule et le copie dans `assets/sous_licence/`, que
    git ignore (`assets/sous_licence/LISEZMOI.md`) ;
  - `build.rs` le vérifie (Ogg Vorbis seul, sans la piste vidéo Theora du fichier d'origine, que le décodeur
    refuse en plantant) et `src/sfx.rs` l'embarque dans le binaire (`include_bytes!`) : dans `libbouchon.so`
    sur Android, dans `bouchon.wasm` sur le web. Aucun fichier audio n'est servi à part ;
  - sans le fichier, la construction locale marche encore, avec un avertissement Cargo, et garde le thème
    synthétisé ; la CI, elle, pose `BOUCHON_MUSIQUE_EXIGEE=1` et échoue : aucune version ne sort sans musique.
- **Le décodage** se fait au démarrage, pendant que l'accueil s'affiche, avant le début de la musique. Sur
  Android et le bureau, il bloque une image : 0,2 s sur le Mac ; **1,0 et 1,4 s** sur l'émulateur Android du Mac
  (09/12, émulateur chargé), de 0,24 à 0,9 s lors de l'essai. Pas encore mesuré sur un vrai téléphone. Le thème
  synthétisé n'est plus calculé : sur le Mac, la synthèse du reste prend 20 ms au lieu de 50 ms. Sur le
  web, si le navigateur ne décode pas le fichier en 10 s, le jeu synthétise l'ancien thème à la place (le
  décodeur du navigateur ne signale pas son échec à macroquad, qui attendrait sans fin).
- **La mémoire** : décodé, le morceau occupe 28 Mo (80,4 s, stéréo, nombres flottants de 32 bits à 44,1 kHz),
  au lieu de 7,5 Mo pour l'ancien thème, soit +20,7 Mo par le calcul. **Mesuré** sur l'émulateur (09/12, accueil
  affiché, PSS de `dumpsys meminfo`, trois lancements chacun) : 147,9 Mo contre 126,4 Mo pour la v1.0.0, soit
  +21,5 Mo (l'essai, qui gardait aussi l'ancien thème, donnait 152 contre 124). Pendant le décodage, le pic est
  plus haut : quad-snd recopie le son décodé dans son mixeur, donc deux copies existent un instant (environ
  56 Mo **par le calcul**, pic non mesuré). Pistes pour
  réduire, sans perte audible, **non faites** :
  - garder les sons du mixeur en entiers de 16 bits au lieu de flottants de 32 bits : moitié moins (14 Mo pour
    ce morceau), sans perte audible (le fichier est déjà en Vorbis), mais un changement de quad-snd pour tous
    les sons ;
  - décoder dans le mixeur sans copie intermédiaire (supprime le pic du décodage) ;
  - décoder au fil de la lecture (quelques centaines de Ko seulement), le plus gros changement.
  Rééchantillonner à 22 kHz ou passer en mono, en revanche, s'entendrait.
- **Vérifié le 09/12** : tests (dont le décodage du fichier par lewton, à la trame près, et le départ de la
  première boucle dans le mixeur) ; builds avec et sans le fichier ; jeu sur le Mac ; APK d'essai sur
  l'émulateur (mémoire ci-dessus, six lancements sans plantage) ; web dans Chromium sans écran (décodé en
  0,13 s, les onze boucles partent à 0 s ; avec un fichier cassé, retour au thème synthétisé au bout de 10 s).
  **Pas vérifié** : le son à l'oreille (raccord, volume, fondus), un vrai téléphone, Safari (décodage Vorbis par
  `decodeAudioData` inconnu : au pire, le thème synthétisé au bout de 10 s).
- **Crédit** : la licence ne l'exige pas, mais Guillaume l'a voulu (09/12) : le README (« Crédits ») et le
  CHANGELOG nomment « Let's Start » et Daniel Nunez, et rappellent que le morceau est hors du code MIT.
- **Version** : il sort en 1.1.0 (choix de Guillaume, 09/12) ; le bouton « Donner mon avis » prendra la 1.2.0.
