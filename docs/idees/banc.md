# Le banc (v0.5)

Spécification du banc et du chapitre 3, écrite avant le code. La règle vient de l'idée C1 de
`recherche_claude.md` ; le cadre, de `docs/v1.0.md`, §2.2. Les trois questions ouvertes y sont tranchées
(§4).

## 1. La règle

- **Le banc** a une place. Il se trouve à côté de la tête de file.
- **Asseoir** : toucher la personne de tête (ou le banc vide) l'assoit sur le banc, et la file avance d'un
  cran. C'est un coup, comme toucher un véhicule.
- **Monter en priorité** : la personne assise monte dès qu'un véhicule garé de sa couleur a un siège libre,
  avant la tête de file. Elle prend le plus ancien de ces véhicules, comme tout le monde.
- **Le banc reste pris** jusqu'à ce qu'elle monte : pas d'échange, et elle ne revient jamais dans la file.

Les cas limites, tranchés pour que le moteur et le solveur fassent exactement la même chose :

| Cas | Règle |
|---|---|
| La tête a déjà un véhicule (il roule encore vers sa place) | pas d'asseoir : elle va monter |
| Un groupe est en train de monter | la personne assise attend la fin du groupe ; les sièges du groupe lui sont réservés |
| Le véhicule de la personne assise roule encore | la tête de file attend aussi : la priorité est stricte |
| Siège perdu (groupes) | la personne assise compte parmi les voyageurs restants de sa couleur |
| Aimant | il laisse à la personne assise son siège dans le véhicule qu'elle vise |
| Défaite | tant qu'on peut asseoir la tête, la partie n'est pas perdue : c'est un coup possible |
| Étoiles | asseoir est un coup ordinaire. Le par se calcule avec le banc ; le banc n'est pas une place |
| Annuler, « Reprendre là » | asseoir s'annule comme un coup |

Le banc est une propriété du niveau (`LevelDef::bench`, faux par défaut). Les niveaux 1 à 60 n'en ont pas
et ne changent pas.

## 2. Ce que ça touche dans le code

- **Moteur** (`logic.rs`) : `GameState::bench` (la personne assise), `sit()`, la priorité dans
  `board_one`, `lost_seat`, `magnet`, `defeat`.
- **Solveur** (`solver.rs`) : un coup devient `Move::Tap(id)` ou `Move::Sit`. L'état gagne la couleur assise,
  qui entre dans la clé. Après l'embarquement, l'élagage teste deux couleurs au lieu d'une :
  - banc pris par B : il faut garer un véhicule X (tête) ou B ;
  - banc libre et tête seule : asseoir la tête est possible, il faut alors un véhicule X ou de la couleur
    suivante, sauf si un véhicule garé attend déjà la suivante.
- **Joueurs simulés** :
  - le hasard tire aussi « asseoir » parmi ses coups ;
  - le glouton assoit la tête quand aucun véhicule libre n'est de sa couleur ;
  - l'anticipateur essaie « asseoir » comme un coup, avec un banc pris compté comme une demi-place.
- **Générateur** : le plan témoin peut écrire une personne d'une couleur absente des places, qu'il assoit
  sur le banc. Une tentative ne compte que si le banc fait gagner au moins une place sur le par : sans banc,
  le niveau ne se gagne pas avec le par du niveau avec banc. Sinon :
  - en campagne, l'outil écarte le candidat ;
  - en mode infini, si aucune tentative n'y arrive, le niveau sort **sans banc** plutôt qu'avec un banc
    inutile.
- **Interface** : le banc dessiné à droite de la tête, l'animation de la personne qui s'assoit puis qui
  monte, l'indice qui montre « asseoir » (la tête et le banc brillent), le bouton Annuler.

## 3. Lecture sans la couleur

- Le banc a sa propre forme : un banc de jardin, assise et pieds.
- La personne assise porte la bulle de la tête de file : sa couleur et, avec le réglage Formes, sa forme.
- Un banc pris se voit à la personne posée dessus ; un banc libre est vide.
- Quand on touche la tête sans pouvoir l'asseoir, le banc tremble et un message court dit pourquoi :
  - « Le banc est pris. » ;
  - « Un groupe ne tient pas sur le banc. ».

## 4. Les questions ouvertes

1. **Comment s'ouvre le chapitre 3 : par le niveau 60 fini, ou par 30 étoiles dans le chapitre 2.**
   - C'est la règle du chapitre 2 (niveau 40, ou 60 étoiles sur les 120 du chapitre 1), à la même échelle :
     30 étoiles, c'est la moitié des 60 du chapitre 2.
   - Elle ne laisse pas un joueur bloqué derrière un niveau 60 très difficile.
   - Le chapitre 3 a sa propre progression, comme le chapitre 2 : y gagner un niveau n'ouvre pas les niveaux
     sautés des chapitres d'avant.
   - Une sauvegarde de la v0.4.2 qui a fini le niveau 60 trouve le chapitre 3 ouvert.
2. **Le banc en mode infini : oui, à partir du niveau 30 (35 en Facile, 10 en Expert), un niveau sur trois.**
   - Comme les groupes et les barrières, il arrive après la campagne qui l'enseigne. L'Expert démarre plus
     loin sur la rampe et a déjà ses autres mécaniques au niveau 5.
   - Le premier niveau à banc le présente seul et n'est pas un pic (31, 36 ou 11, puisque 30, 35 et 10
     sont des pics). Le message de présentation s'affiche au premier niveau à banc qu'on rencontre.
   - Un niveau à banc garde au plus une autre mécanique, garages compris (la règle des 2 mécaniques).
   - Un niveau sur trois : le banc reste une variation, et les niveaux sans banc sont exactement ceux de la
     v0.4.2.
3. **Avec les groupes : non, un groupe ne s'assoit pas.**
   - Le banc a une place. Un groupe de 2 ou 3 monte d'un bloc ; le couper casserait sa règle et le siège
     perdu.
   - Dans un niveau à groupes, seules une ou deux couleurs voyagent groupées : les autres voyageurs
     s'assoient.
   - Toucher un groupe en tête fait trembler le banc, avec le message « Un groupe ne tient pas sur le banc. ».

## 5. Le chapitre 3 (niveaux 61 à 80)

- **Ouverture** : le niveau 61, fait main, commun aux quatre campagnes, présente le banc avec un texte en six
  langues (§6).
- **Progression** : de 0,7 à 1,0 sur la rampe, avec les mêmes dents de scie.
  - Pics : 65 et 75.
  - Gros pics : 70 et 80 (pics simples en Facile).
  - Respirations : 66, 71, 76.
- **Le banc** est dans tous les niveaux, avec au plus une autre mécanique (garages compris) :

| Niveaux | Rôle | Contenu |
|---|---|---|
| 61 | respiration, fait main | le banc seul (§6) |
| 62–64 | pratique | le banc seul, une marge d'au moins 2 places (Expert : 62 seulement) |
| 65 | pic | le banc, garages permis |
| 66 | respiration | le banc, garages permis |
| 67, 69 | | banc et groupes |
| 68 | | banc et une barrière, k = 1 |
| 70 | gros pic | banc et deux couleurs groupées |
| 71, 76 | respirations | banc et garages |
| 72, 74, 78 | | banc et groupes |
| 73, 77 | | banc et une barrière (k = 1, Expert 2) |
| 75 | pic | banc et deux couleurs groupées |
| 79 | | banc et une barrière, k = 2 |
| 80 | gros pic | banc et une barrière, k = 2 (Expert 3) |

- **Exigence** : chaque niveau généré gagne au moins une place de par grâce au banc, en plus des exigences
  de ses autres mécaniques (pièges, leurres) et de sa bande de difficulté.
- **Progression des joueurs** :
  - les niveaux 1 à 60 ne bougent pas : même empreinte, `CAMPAIGN_VERSION` inchangée ;
  - personne ne perd rien ;
  - l'écran des niveaux passe à une page par chapitre (40, 20 et 20 niveaux).

## 6. Le niveau 61

Une grille 4×5, trois voitures libres (rouge, bleue, verte), **2 places ouvertes et aucune cadenassée**.

- **La file** : rouge, bleu, vert, puis 3 bleus, 3 verts, 3 rouges.
- **Sans banc**, il faudrait trois places : la rouge, la bleue et la verte attendent chacune un passager.
- **Avec le banc**, deux suffisent. Le jeu le plus naturel le montre : on gare la rouge, puis la bleue ; le
  vert arrive et les places sont pleines. On l'assoit, les bleus montent, la bleue part, et on gare la verte.
- **Le texte** : « Nouveau : le banc ! Touche la personne en tête de file pour l'asseoir. La file avance,
  et elle montera la première dès qu'un véhicule de sa couleur sera garé. »
