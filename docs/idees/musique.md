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

- **Tout est synthétisé par le code au démarrage**, comme les bruitages : aucun fichier, aucune licence.
  - Onze boucles à 44,1 kHz : les percussions (deux mesures, la seconde avec une petite relance), le tic-tac,
    les quatre accords en majeur et en mineur, et le thème des menus (v0.4.1).
  - Sept notes de clochette (la mélodie en majeur et en mineur n'en demande pas plus).
  - La synthèse est découpée sur plusieurs images, pour que le menu ne fige pas. Les bruitages ne l'attendent pas.
- **Les boucles partent ensemble et ne s'arrêtent jamais.** Seul leur volume change, par petites rampes : le
  fondu des accords, l'alerte, le réglage et l'atténuation pendant l'écran de victoire ou de défaite. Couper la
  musique, c'est descendre son volume à zéro en 0,3 s.
- **Le mixeur de quad-snd (Android et bureau)** :
  - il cale toute boucle sur une horloge commune ;
  - il étale chaque changement de volume sur un tampon ;
  - il saute les voix muettes ;
  - il garde les boucles quand la sortie audio ne s'ouvre pas, pour qu'elles reviennent quand elle s'ouvre.
- **La pause et la reprise** :
  - Android : le son descend à zéro avant la pause et remonte à la reprise, dans le thread audio.
  - Web : quand l'onglet est caché, le son descend puis le contexte audio est suspendu, et l'inverse au retour.
- **Le web** n'utilise pas le mixeur de quad-snd mais le plugin JS de macroquad. `web/index.html` lui ajoute
  ce qui manque : des volumes lissés (15 ms) au lieu de marches, et des boucles calées sur l'horloge du
  contexte audio. Au moindre échec, il retombe sur le comportement d'origine.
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
peut-être avec un asset (musique) choisi dans la session de gestion des assets, licence vérifiée.
