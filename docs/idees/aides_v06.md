# Les aides de la v0.6 : Mélanger, Grue et l'indice du siège perdu

Spécification courte, écrite avant le code comme le demande `docs/v1.0.md` §2. Elle tranche les questions
ouvertes des §2.3 et §2.5. Les quatre questions qui changent la façon de jouer ont été posées à Guillaume
le 30/11/2026 (§6) ; chacune se règle par une constante en tête de `src/play.rs`.

**En bref.**
- **Grue** (après 18 victoires) : on touche le bouton, puis un véhicule bloqué ; la grue le pose sur une
  place libre.
- **Mélanger** (après 25 victoires) : le jeu choisit une permutation des couleurs du parking qui aide la file,
  la montre, et on la valide d'un second toucher.
- **L'indice** : un bouton en haut de l'écran, dans les niveaux à groupes. Une fois pris, le niveau ne vaut
  plus que ★★ au plus, et un coup qui ferait perdre un siège fait trembler le véhicule avec une bulle
  « 1 siège perdu » ; un second toucher le joue quand même.
- **Étoiles** : ★ au plus après la Grue ou Mélanger, comme + Place et l'Aimant.

## 1. La Grue

- **Ce qu'elle fait** : elle sort un véhicule bloqué du parking et le pose sur la première place libre, comme
  s'il était sorti par sa voie. Elle passe par-dessus tout : véhicules, garages, barrières.
- **Le geste** :
  1. toucher le bouton Grue : le jeu passe en mode grue. Un crochet s'affiche au-dessus de chaque véhicule
     bloqué, et un conseil dit « Grue : touche un véhicule bloqué. » ;
  2. toucher un véhicule bloqué : la grue le soulève, le porte et le pose. La charge est prise à ce moment-là ;
  3. toucher de nouveau le bouton, ou ailleurs que sur un véhicule, annule sans rien prendre.
- **Un véhicule libre** ne se soulève pas : « Il peut sortir tout seul : garde ta Grue. » Le soulever
  donnerait exactement le même coup qu'un toucher ordinaire.
- **Quand elle est proposée** : il faut une place libre et au moins un véhicule bloqué dans le parking.
- **Garages (question du §2.3)** : la grue ne prend pas une voiture encore dans son garage. Elle prend la
  voiture sortie devant lui, et la suivante sort alors. Raison : l'ordre des voitures d'un garage fait partie
  du niveau, et la voiture cachée n'est pas à l'écran.
- **Annuler et « Reprendre là »** : l'historique est vidé après la Grue, comme après l'Aimant. « Reprendre là »
  cherche le dernier état gagnable par dichotomie, ce qui suppose un historique de coups ordinaires ; un coup
  de grue peut rendre gagnable un état qui ne l'était pas.
- **Banc et groupes** : rien de particulier. La personne assise monte en priorité, comme après tout coup. Un
  coup de grue peut faire perdre un siège ; si l'indice est pris, il prévient (§4).

## 2. Mélanger

- **Ce qu'il fait** : il permute les couleurs des véhicules **du parking** entre véhicules **de même taille**.
  Les véhicules garés, partis ou encore dans un garage ne changent pas. Chaque taille garde ses couleurs :
  le nombre de véhicules et de sièges de chaque couleur ne change pas, donc les groupes et les barrières
  restent cohérents.
- **La permutation choisie** (réponse recommandée, §6) : les couleurs attendues le plus tôt vont aux
  véhicules les plus faciles à sortir. Le calcul est déterministe, sans hasard :
  1. **L'ordre d'accès** : d'abord les véhicules libres, puis ceux qu'il faut le moins dégager (nombre de
     véhicules à sortir avant eux) ; ceux qui ne peuvent pas sortir pour l'instant (barrière, garage) à la fin.
     À égalité, le plus petit numéro.
  2. **La demande** : on fait monter tout le monde à blanc, dans l'ordre (la personne du banc d'abord, puis la
     file, groupe par groupe). Les places des véhicules déjà garés servent d'abord. Quand une personne ou un
     groupe ne trouve plus de place de sa couleur, il demande un véhicule.
  3. **L'attribution** : chaque demande prend le véhicule du parking le plus accessible encore libre qui a
     assez de sièges et dont la taille a encore cette couleur ; à accès égal, celui qui a déjà la couleur, pour
     ne changer que le nécessaire. S'il n'a pas déjà cette couleur, il l'échange avec le véhicule de même
     taille et de cette couleur le moins accessible.
- **La vérification** : si le solveur prouve que la partie se gagne avant le mélange, et qu'il prouve qu'elle
  est perdue après, le mélange est refusé. Le jeu essaie alors un mélange réduit à la première demande. Si
  rien ne convient, « Mélanger n'a rien de mieux à proposer. », sans rien prendre.
- **Mesuré** sur 120 parties du mode infini (60 niveaux, 4 difficultés, au départ et après un tiers de la
  solution ; test `shuffle_choice_keeps_winnable_games_winnable`) : un mélange est proposé 97 fois ; il change
  8 véhicules sur 22 en moyenne ; la vérification n'a jamais eu à le réduire. Sans la règle « à accès égal,
  celui qui a déjà la couleur », il changeait presque tout le parking et la vérification devait en réduire
  10 sur 113. Le calcul prend au pire 73 ms sur un ordinateur.
- **Le geste** :
  1. toucher le bouton : le jeu montre le mélange. Les véhicules qui changent prennent leur nouvelle couleur,
     avec leur forme et un petit tourbillon. Un conseil dit « Touche encore Mélanger pour valider. » ;
  2. toucher de nouveau le bouton valide, et la charge est prise ;
  3. toucher ailleurs annule.
- **Quand il est proposé** : quand le mélange change au moins une couleur.
- **Annuler** reste possible : l'historique prend les nouvelles couleurs. Les véhicules mélangés n'ont jamais
  été garés, donc l'historique recoloré reste une suite de coups ordinaires. Annuler ne défait pas le mélange.
- **Banc** : la personne assise demande en premier. **Barrières** : la vérification du solveur empêche de
  cacher derrière une barrière les véhicules qui doivent la lever.
- **Si Guillaume choisit le hasard** : une permutation tirée au hasard, mêmes contraintes, appliquée tout de
  suite, sans aperçu.

## 3. Ce qui change pour tous les bonus

- **Seuils de déblocage** : Annuler 3, + Place 7, Aimant 12, **Grue 18, Mélanger 25** victoires. La Grue vient
  d'abord : elle se comprend d'un coup d'œil, alors que Mélanger demande de lire les couleurs de la file.
- **Sauvegarde** : la réserve passe de 3 à 5 bonus. Une sauvegarde de la v0.5 qui a déjà 18 ou 25 victoires
  trouve la Grue ou Mélanger débloqués, avec les 2 offerts. Les cartes de présentation viennent aux niveaux
  suivants, une par niveau. Une sauvegarde de la v0.1 garde ses trois bonus d'origine, et pas plus.
- **Boutique** : deux cartes de plus dans l'onglet Bonus, au même prix (6 étoiles).
- **La barre de bonus** passe de 3 à 5 boutons : l'icône en haut, le nom dessous, la réserve dans la pastille.
- **Le bouton de secours** ne propose qu'un bonus qui sauve la partie. Le jeu joue chaque bonus sur une copie
  et ne le garde que si la partie n'est plus perdue juste après. Ordre : + Place, Aimant, Grue, Annuler. Le
  calcul se fait une fois, au moment de la défaite.
  - **Mélanger n'est jamais proposé** : une défaite vient des véhicules garés, des places ou de la file, que
    Mélanger ne touche pas.
  - **La Grue** sauve surtout la défaite « aucun coup possible » (une barrière coupe les voies et des places
    sont libres). Toucher « Continuer avec la Grue » ferme le panneau et passe en mode grue.
- **Étoiles** : ★ au plus après + Place, l'Aimant, la Grue ou Mélanger ; ★★ au plus après Annuler ou
  l'indice. La règle de la 2e étoile devient « Sans bonus (Annuler permis) ».

## 4. L'indice du siège perdu

- **Le bouton** : en haut de l'écran, à gauche de Recommencer, une ampoule. Il n'apparaît que dans les niveaux
  à groupes : sans groupes, aucun siège ne peut se perdre. Pas dans le tutoriel.
- **Le prendre** : toucher l'ampoule ouvre une carte, qui sert aussi de présentation :
  « Indice : siège perdu. Avant un coup qui ferait perdre un siège, le véhicule tremble et le jeu te prévient.
  Ce niveau ne rapportera plus que 2 étoiles au plus. » Deux boutons : « Prendre l'indice » et
  « Pas maintenant ». Une fois pris, l'ampoule reste allumée.
- **La pénalité** : ★★ au plus pour cette partie, comme Annuler. Les étoiles déjà gagnées sur le niveau ne se
  perdent pas. L'indice tient jusqu'à la fin de la partie, Annuler et « Reprendre là » compris ;
  Recommencer repart sans indice.
- **Le calcul** (réponse recommandée, §6) : le moteur joue le coup sur une copie, fait monter tout le monde,
  puis regarde `GameState::lost_seat`. C'est immédiat. Le nombre affiché est le nombre de sièges qui ne se
  rempliront jamais : les sièges libres du véhicule, moins le plus grand remplissage exact que les groupes
  restants de sa couleur permettent encore.
- **L'avertissement** :
  - le véhicule touché ne part pas ; il tremble ;
  - une bulle s'affiche sur le véhicule qui perdrait ses sièges : une icône de siège barré et « 1 siège
    perdu » (ou « 2 sièges perdus »). C'est souvent le véhicule touché, mais pas toujours : un coup peut
    faire monter un groupe dans un véhicule déjà garé. Celui-là est alors cerclé de rouge ;
  - toucher le même véhicule une seconde fois joue le coup. Tout autre geste efface l'avertissement.
- **Tous les coups** sont vérifiés : toucher un véhicule, asseoir la tête de file sur le banc, la Grue.
- **La limite** (écrite au §2.5) : si un véhicule est garé avant que ses groupes arrivent en tête, le siège se
  perd plus tard, sur un autre coup, et l'indice prévient trop tard. Il dit « ce coup fait perdre un siège »,
  pas « ce coup fait perdre la partie ».
- **Le cas du 30/11** est un test (`logic.rs`) : en Infini 1, Expert, une fois la voiture rouge et une
  camionnette rouge parties pleines, garer l'autre camionnette quand un groupe rouge de 3 est en tête
  annonce 1 siège perdu ; garer le bus rouge n'annonce rien. Le test passe par les deux ordres des
  camionnettes.

## 5. Lecture sans la couleur

- La Grue : un crochet au-dessus des véhicules qu'elle peut prendre, et un câble pendant le transport.
- Mélanger : chaque véhicule qui change garde sa forme (réglage Formes) et porte un tourbillon.
- L'indice : la bulle porte une icône et un chiffre ; le véhicule visé est cerclé.
- Les boutons de bonus : chaque bonus a son icône.

## 6. Les questions posées à Guillaume

| Question | Recommandation | Constante |
|---|---|---|
| Mélanger : tiré au hasard, ou choisi et montré avant de valider ? | choisi et montré | `SHUFFLE_CHOSEN` |
| La pénalité de l'indice : ★★ au plus, ★ au plus, ou un prix en pièces ? | ★★, comme Annuler | `HINT_MAX_STARS` |
| Ce que voit l'indice : le coup joué sur une copie puis `lost_seat`, ou le solveur ? | la copie (§4) | — |
| L'indice en Expert ? | oui : il est payant, et le cas du 30/11 était en Expert | `HINT_IN_EXPERT` |

**À la sortie de la v0.6 (01/12/2026), Guillaume n'avait pas répondu** : les quatre recommandations s'appliquent.
Trois réponses se changent par une constante en tête de `src/play.rs` ; l'indice par le solveur serait du code
nouveau.

## 7. Ce qui reste à voir

- Le secours par la Grue sur une défaite « aucun coup possible » (barrière) n'a été joué que par les tests du
  moteur (`crane_lifts_blocked_vehicles`), pas à l'écran.
- L'avertissement sur un coup « asseoir sur le banc » est branché comme les autres, mais n'a pas été vu à l'écran.
- Les textes nouveaux en italien, castillan, valencien et irlandais ont été relus par Gemini, et corrigés.
