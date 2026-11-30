# Mesures : ce que vaut la méta-progression de la Tournée

Cette note mesure, avec les joueurs simulés du dépôt, ce que des améliorations durables changent à la réussite d'une Tournée. Elle sert à doser une **méta-progression verticale** : des aides qui restent d'une run à l'autre et qui rendent le joueur plus fort.

Les chiffres viennent du code de la **v0.3.2** (commit `13fdef8`), sur un Mac M1 Max (10 cœurs), compilé en `--release`. Le joueur de référence est l'**anticipateur** (`lookahead_win`). Le glouton est donné quand il apporte quelque chose. L'exemple jetable qui a servi aux mesures a été supprimé ; l'annexe permet de le refaire.

Les renvois §4.3, §5 et §7 sont ceux de `plan.md`. Les chiffres de `faisabilite.md` ont été pris sur la v0.3.1.

**Comment lire les points.** Une Tournée à P points de patience permet P − 1 défaites : la P-ième défaite met la patience à zéro et termine la run. Les tableaux donnent toujours les deux.

## En bref

1. **La base donne une run sur deux.** Bande 0,70–0,80, 3 points : l'anticipateur gagne **49,6 % ± 0,4** de ses runs (1 000 runs). Ses niveaux sont à 0,76 en moyenne, mais 27 % seulement tombent dans la bande. Le glouton ne gagne jamais une run.
2. **Un point de patience vaut +17 points de réussite**, le suivant +12 : 66 % à 4 points, 78,5 % à 5 points.
3. **Un joker vaut exactement un point** (écart 0,00, vérifié par une machine à états à part et par simulation). Limité à un par niveau, il perd 0,8 point.
4. **La place de secours vaut +5 à +8 une fois par run** (un tiers de point), et **+34 sur tous les niveaux** (2,7 points). C'est l'amélioration la plus forte.
5. **Une couleur de moins sur un niveau vaut +3**, et seulement parce que la bande est relevée de 0,1. Sans cela, le générateur recale et elle ne vaut que +1.
6. **La méta pleine banalise la run** : 99 % à la bande de base. La méta moyenne (4 points, 1 joker, une place une fois) donne déjà 82 %.
7. **Bandes pour 2/3 de réussite** : 0,83 pour la méta vide, **0,66 pour la méta moyenne**, **0,31 pour la méta pleine**. Cette dernière est au bord de ce que le générateur sait faire : il ne descend pas sous 0,48 de moyenne par niveau, et la méta pleine y gagne encore 60 %.
8. **Une bande fixe ne sert pas toute la méta.** À 0,66, le débutant gagne une run sur trois, la méta pleine 97 %. Pour garder 2/3, la bande doit suivre la méta, ou la place partout doit sortir de l'arbre.
9. **La forme compte autant que la bande.** Avec la rampe 6 + 5i du plan (que des respirations), la même bande donne 68 % au lieu de 48 %.

---

## 1. Méthode

### 1.1 La run simulée

- **8 niveaux.** Le niveau i (de 1 à 8) prend les paramètres de `endless_params(7 + 5(i − 1), Difficile)` : n = 7, 12, 17, 22, 27, 32, 37, 42. Cela donne la grille, les couleurs, les véhicules, les garages, les mécaniques et la `tightness` de la rampe du mode infini Difficile, avec 5 places ouvertes et 2 cadenassées.
- **La bande est celle de la run.** On remplace `GenParams::look` par la bande visée, et `tier` par 0. La même bande vaut pour les 8 niveaux. Il n'y a ni pic, ni heure de pointe.
- **Pourquoi 7 + 5i et pas 6 + 5i.** Le plan (§5.1) propose 6 + 5i. Mais `role(n)` fait de tout n ≡ 1 (mod 5) une **respiration** : une couleur de moins, une densité plus basse de 0,1, une `tightness` plus basse de 0,15. Avec 6 + 5i, les 8 niveaux seraient des respirations. Avec 7 + 5i, ce sont 8 niveaux « normaux ». L'écart est mesuré au §2.4 : il est grand.
- **Ce que contiennent les niveaux.** Les couleurs, les garages et les mécaniques sont ceux que demande `endless_params`. Les garages livrés et les véhicules sont des moyennes mesurées. Les mécaniques livrées n'ont pas été relues.

| Niveau | n | Couleurs | Garages (livrés) | Mécanique demandée | Véhicules, garages compris |
|---|---|---|---|---|---|
| 1 | 7 | 4 | 0 | – | 16,0 |
| 2 | 12 | 5 | 2 (1,98) | – | 27,9 |
| 3 | 17 | 5 | 1 (0,98) | 1 couleur groupée | 25,9 |
| 4 | 22 | 5 | 2 (1,94) | 1 barrière, k = 2 demandé | 28,8 |
| 5 | 27 | 6 | 1 (0,93) | 1 couleur groupée | 33,6 |
| 6 | 32 | 6 | 2 (1,88) | 1 barrière, k = 2 demandé | 36,5 |
| 7 | 37 | 6 | 1 (0,95) | 1 couleur groupée | 33,7 |
| 8 | 42 | 6 | 2 (1,90) | 1 barrière, k = 2 demandé | 36,6 |

Les couleurs demandées sont toujours livrées, dans toutes les variantes : 0 manque sur 99 200 niveaux générés. Entre 2 % et 7 % des garages sont perdus en silence, comme l'a noté `faisabilite.md` (§1).

### 1.2 Ce qu'on mesure sur chaque niveau

Pour chaque niveau, on appelle `difficulty(niveau, 200, graine)` : 200 parties de chacun des trois bots, puis le solveur (300 000 nœuds) et la marge de places. On garde les victoires de l'anticipateur et du glouton sur 200.

Chaque niveau existe en plusieurs **variantes** :

| Variante | Ce que c'est | Garantie |
|---|---|---|
| base | le niveau généré avec la bande de la run | prouvé sans rien |
| +1 place | **le même `LevelDef`**, avec `slots + 1` et `locked − 1` (6 ouvertes, 1 cadenassée) | prouvé sans la place, qui ne fait qu'ajouter de la marge |
| −1 couleur, bande + 0,1 | regénéré avec la même graine, `colors − 1`, et la bande relevée de 0,1 (lecture du §5.8 : « bande relevée d'environ 0,1 ») | prouvé sans rien |
| −1 couleur, même bande | regénéré, `colors − 1`, bande inchangée | prouvé sans rien |
| bande + 0,1 seule | regénéré, couleurs inchangées, bande relevée de 0,1 | prouvé sans rien |
| −1 couleur + 1 place | la variante « −1 couleur, bande + 0,1 », avec une place ouverte de plus | – |
| sélection | le niveau de base, remesuré sur **40 autres parties** | sert seulement à choisir « le niveau le plus dur » |

Les deux variantes « −1 couleur, même bande » et « bande + 0,1 seule » ne servent qu'à séparer les deux effets ; elles ne sont mesurées qu'à la bande de base.

### 1.3 De la partie à la run

- **La règle simulée.** Une défaite coûte un point et fait rejouer le même niveau depuis le début. À zéro point, la run est perdue. Un essai du bot est indépendant des précédents.
- **Le calcul.** Sur un niveau, la probabilité de perdre exactement f fois puis de gagner est estimée par **tirage sans remise** parmi ses 200 parties mesurées. C'est un estimateur sans biais de (1 − p)^f · p. Les niveaux étant mesurés sur des parties indépendantes, la réussite de run se calcule alors **exactement, run par run**, par récurrence sur le nombre de défaites. On fait ensuite la moyenne sur les runs. Les « ± » sont des erreurs types sur cette moyenne.
- **Deux contrôles.**
  - L'estimateur naïf, qui remplace p par la part de victoires mesurée, sous-estime la réussite de run de 0,0 à 0,4 point selon les points : le biais est négligeable avec 200 parties.
  - Une simulation directe, essai par essai (2 000 runs simulées pour chacune des 200 premières runs), redonne le calcul à 0,2 point près : 48,2 % contre 48,4 % à 3 points, 77,5 % contre 77,6 % à 5 points.
- **Les jokers** sont calculés par une **machine à états à part** (points, jokers restants), et non par la même récurrence. Elle est aussi vérifiée par la simulation directe (§6).
- **Comparaisons appariées.** Toutes les variantes d'une configuration sont mesurées sur les mêmes runs. Les gains sont donc des différences appariées, avec leur propre erreur type.

### 1.4 Échantillons, graines, temps

- **Base** (bande 0,70–0,80) : **1 000 runs**, soit 8 000 niveaux, chacun en 7 variantes : 56 000 mesures.
- **Balayage des bandes** : 11 bandes, **400 runs** chacune (la bande de base reprend ses 400 premières runs).
- **Contrôle de la forme** (6 + 5i) : 200 runs.
- **Graines.** Le niveau i de la run r utilise la graine `0x7041_0000_0000_0000 ^ (r << 16) ^ i`, la même pour toutes les bandes et toutes les variantes regénérées. Les parties simulées utilisent cette graine, combinée par XOR à une étiquette propre à chaque variante : `0x1111` pour la base, `0x2222` pour la sélection, `0x3333` pour + 1 place, `0x4444` pour −1 couleur et bande + 0,1, `0x5555` pour cette variante avec + 1 place, `0x6666` pour −1 couleur à bande inchangée, `0x7777` pour la bande + 0,1 seule.
- **Temps** (temps écoulé, 10 fils) : pilote de 20 runs, 10 s ; base, 8 min 40 s ; contrôle 6 + 5i, 45 s ; balayage, 20 min 39 s. Soit **30 minutes de calcul** en tout, et 2 h 23 min de temps processeur : les 10 fils n'ont occupé que 43 à 51 % des cœurs en moyenne. La génération, chronométrée sous cette charge, prend 33 ms au p50 et 116 ms au p95. Ce n'est pas une mesure sur un seul fil.

### 1.5 Les deux métas, définies avant le calcul

- **Méta vide** : la base, 3 points.
- **Méta moyenne** : un cran sur chacun des trois arbres principaux. 4 points, 1 joker, et une place de secours **une fois par run**, ouverte à la première défaite pour les essais suivants de ce niveau. Elle équivaut à 5 points et une place unique.
- **Méta pleine** : tout au maximum. 5 points, 2 jokers, une place de secours **sur tous les niveaux**, et une couleur de moins (bande + 0,1) sur un niveau tiré au hasard. Elle équivaut à 7 points, une place de plus partout, et un niveau adouci.

---

## 2. La base de la Tournée

### 2.1 Taux par niveau

Bande visée 0,70–0,80, 1 000 runs.

| Niveau | Anticipateur | + 1 place | Gain | −1 couleur, bande + 0,1 | −1 couleur, même bande | Bande + 0,1 seule | Glouton | Glouton + 1 place |
|---|---|---|---|---|---|---|---|---|
| 1 | 0,893 | 0,971 | +0,078 | 0,973 | 0,966 | 0,925 | 0,353 | 0,575 |
| 2 | 0,775 | 0,927 | +0,152 | 0,885 | 0,832 | 0,842 | 0,200 | 0,380 |
| 3 | 0,746 | 0,811 | +0,065 | 0,810 | 0,741 | 0,825 | 0,096 | 0,148 |
| 4 | 0,779 | 0,927 | +0,148 | 0,884 | 0,844 | 0,852 | 0,197 | 0,388 |
| 5 | 0,706 | 0,809 | +0,103 | 0,788 | 0,715 | 0,789 | 0,055 | 0,104 |
| 6 | 0,729 | 0,902 | +0,173 | 0,831 | 0,767 | 0,804 | 0,131 | 0,313 |
| 7 | 0,704 | 0,812 | +0,108 | 0,783 | 0,702 | 0,786 | 0,052 | 0,102 |
| 8 | 0,742 | 0,906 | +0,164 | 0,838 | 0,769 | 0,808 | 0,136 | 0,316 |
| **Moyenne** | **0,759** | **0,883** | **+0,124** | 0,849 | 0,792 | 0,829 | 0,152 | 0,291 |

Ce qu'on en tire :

- **Le générateur suit la bande en moyenne, pas niveau par niveau.** La moyenne est de 0,759 et la médiane de 0,77. Mais seulement **27 %** des niveaux tombent dans 0,70–0,80, et 51 % dans 0,65–0,85. 14 % sont sous 0,60, et 17 % au-dessus de 0,90. Les quantiles à 5 % et 95 % sont 0,50 et 0,98.
- **Le premier niveau est trop petit** pour être serré : 0,89 ici, et de 0,86 à 0,98 quelle que soit la bande (§8).
- **La preuve tient** : les 56 000 mesures, sur 32 000 niveaux générés, disent toutes « prouvé » (`Some(true)`). Toutes les générations sont à l'étape 0, sans assouplissement ni niveau de secours. Le générateur rate sa cible (pénalité > 0) dans 55 à 69 % des cas selon la variante.
- **Le glouton ne gagne jamais une run** : 0,15 par niveau, 0,0 % de runs gagnées à 3 comme à 5 points, et 0,5 % avec la méta pleine. La méta ne sert qu'à un joueur qui réfléchit.

### 2.2 Réussite de run selon la patience

| Points | Défaites permises | Anticipateur | Même calcul, 8 niveaux à p = 0,759 |
|---|---|---|---|
| 1 | 0 | 10,7 % ± 0,2 | 11,0 % |
| 2 | 1 | 29,6 % ± 0,4 | 32,3 % |
| **3** | **2** | **49,6 % ± 0,4** | 55,3 % |
| 4 | 3 | 66,3 % ± 0,4 | 73,8 % |
| 5 | 4 | 78,5 % ± 0,4 | 86,1 % |
| 6 | 5 | 86,7 % | 93,1 % |
| 7 | 6 | 91,9 % | 96,8 % |

- **La base donne une run sur deux**, comme le prévoyait le plan (§4.3 : 0,74 par niveau pour 50 %).
- **La dispersion coûte 6 à 8 points.** À taux égaux, le même taux moyen donnerait 55 % au lieu de 50 %. Un niveau à 0,50 tue plus de runs qu'un niveau à 0,98 n'en sauve.

### 2.3 Où meurent les runs

À 3 points, la run meurt au niveau 1 dans 0,6 % des cas, puis 2,8 %, 5,7 %, 5,6 %, 9,5 %, 8,7 %, 9,8 % et 7,6 % (total : 50,4 %). 70 % des runs perdues meurent dans la seconde moitié, là où les niveaux sont gros et où les points sont déjà entamés.

### 2.4 La forme compte autant que la bande

Mêmes graines, même bande 0,70–0,80, 200 runs :

| Rampe | Couleurs (moyenne) | Véhicules | Anticipateur | + 1 place | Run, 3 points | Run, + 1 place partout |
|---|---|---|---|---|---|---|
| 7 + 5i (niveaux normaux) | 5,38 | 29,9 | 0,754 | 0,881 | 48,4 % ± 1,0 | 83,7 % ± 0,8 |
| 6 + 5i (respirations, lecture littérale du §5.1) | 4,38 | 26,2 | 0,823 | 0,904 | 67,9 % ± 1,0 | 88,0 % ± 0,7 |

Avec la même bande, les respirations donnent **20 points de réussite de plus**. Le générateur ne sait pas durcir assez un petit niveau : ses deux premiers niveaux sont à 0,97 et 0,91. **La bande seule ne fixe pas la difficulté** ; il faut la choisir avec la rampe. Tous les chiffres qui suivent sont pris avec 7 + 5i.

---

## 3. La patience

| Points | Run | Gain du point |
|---|---|---|
| 3 | 49,6 % | – |
| 4 | 66,3 % | **+16,7 ± 0,1** |
| 5 | 78,5 % | **+12,2 ± 0,1** |
| 6 | 86,7 % | +8,2 |
| 7 | 91,9 % | +5,2 |

- **Un point de patience est l'amélioration la plus lisible.** Il vaut +17 points de réussite, puis +12.
- **Le rendement baisse vite.** Chaque point en vaut environ 0,7 fois le précédent. Au-delà de 5 points, la patience ne compte plus guère.
- Le gain d'un point dépend de la bande (§8.4) : il est le plus fort quand la run se gagne une fois sur deux.

---

## 4. La place de secours

Une place cadenassée s'ouvre sur un niveau déjà généré et prouvé. Le niveau reste « prouvé sans rien » : la place ne fait qu'ajouter de la marge. Le bot ne joue pas de bonus en cours de partie : on lui donne la place dès le premier coup, ce qui est une borne haute si le joueur l'ouvre en cours de partie.

### 4.1 Ce qu'elle change à un niveau

- **+0,124 en moyenne** sur l'anticipateur (0,759 → 0,883). C'est moins que les +0,22 de `faisabilite.md`, parce que les niveaux de base sont déjà plus faciles (0,76 contre 0,59).
- **Plus le niveau est dur, plus elle aide.** Gain moyen selon le taux de base : +0,22 entre 0,40 et 0,50 ; +0,18 entre 0,60 et 0,70 ; +0,14 entre 0,70 et 0,80 ; +0,09 entre 0,80 et 0,90 ; +0,03 au-dessus de 0,90.
- **Elle aide presque deux fois plus sur les niveaux pairs** (2 garages, une barrière ou rien : +0,15 à +0,17) que sur les niveaux à couleur groupée et 1 garage (3, 5 et 7 : +0,07 à +0,11). On ne peut pas dire ici si c'est l'effet des garages ou celui des groupes.
- Après la place, 5 % des niveaux restent sous 0,63.

### 4.2 Ce qu'elle change à la run

Gain apparié sur la base, en points de réussite de run :

| Points | Sans | Sur **tous** les niveaux | **Une fois** : oracle (le plus dur des 8) | Une fois : à vue | Une fois : au dernier point | Une fois : à la 1re défaite | Une fois : au dernier niveau |
|---|---|---|---|---|---|---|---|
| 3 | 49,6 % | 83,9 % (**+34,3** ± 0,3) | 57,6 % (+8,0 ± 0,2) | 56,5 % (+6,9 ± 0,2) | 54,7 % (+5,0 ± 0,1) | 54,9 % (+5,3 ± 0,1) | 54,9 % (+5,2 ± 0,1) |
| 4 | 66,3 % | 92,4 % (+26,0 ± 0,3) | 73,8 % (+7,5 ± 0,2) | 72,7 % (+6,3 ± 0,2) | 70,8 % (+4,5 ± 0,1) | 71,1 % (+4,7 ± 0,1) | 71,0 % (+4,7 ± 0,1) |
| 5 | 78,5 % | 96,3 % (+17,8 ± 0,3) | 84,5 % (+6,0 ± 0,2) | 83,6 % (+5,0 ± 0,1) | 81,9 % (+3,4 ± 0,1) | 82,2 % (+3,7 ± 0,1) | 82,2 % (+3,6 ± 0,1) |

Les politiques « une fois » :
- **oracle** : sur le niveau le plus dur des 8, repéré par une mesure à part de 40 parties. Le joueur ne voit pas les niveaux à venir : c'est une borne haute ;
- **à vue** : le joueur voit chaque niveau à son tour et ouvre la place sur le premier qui lui semble dur (moins de 0,65 sur 40 parties), sinon sur le dernier. Le seuil compte peu : de 0,50 à 0,75, le résultat varie entre 55,8 % et 56,8 % ;
- **au dernier point** : la place s'ouvre quand il ne reste qu'un point, pour les essais restants de ce niveau ;
- **à la 1re défaite** : elle s'ouvre après la première défaite de la run, pour les essais suivants de ce niveau ;
- **au dernier niveau** : toujours sur le niveau 8.

Ce qu'on en tire :

- **Une place une fois par run vaut +5 à +7 points.** +5 si le joueur l'ouvre à la première défaite, au dernier point ou au dernier niveau ; +7 s'il la garde pour un niveau qui lui semble dur ; +8 au mieux. C'est environ **un tiers d'un point de patience**.
- **Une place sur tous les niveaux vaut +34 points**, plus que deux points de patience (+29). À 3 points, elle donne 84 %, entre 5 points (78,5 %) et 6 points (86,7 %). C'est l'amélioration la plus forte de l'étude.

---

## 5. Une couleur de moins

La couleur se retire **avant** la génération : le niveau est regénéré. Sans changer la bande, le générateur recale en partie la difficulté. Le §5.8 du plan relève donc la bande d'environ 0,1 ; on a mesuré les deux effets séparément.

### 5.1 Ce qu'elle change à un niveau

| Variante | Anticipateur (moyenne des 8 niveaux) | Gain |
|---|---|---|
| base | 0,759 | – |
| −1 couleur, même bande | 0,792 | +0,033 ± 0,002 |
| bande + 0,1 seule | 0,829 | +0,070 ± 0,002 |
| −1 couleur, bande + 0,1 | 0,849 | **+0,090 ± 0,002** |

- **Sans bande relevée, une couleur de moins ne vaut que +0,03.** Le générateur vise la même bande et la retrouve en partie. Sur les trois niveaux à couleur groupée (3, 5 et 7), elle ne vaut rien : 0,741 contre 0,746, 0,715 contre 0,706, 0,702 contre 0,704.
- **Ce qui aide, c'est la bande.** La bande relevée seule fait +0,07 ; la couleur n'y ajoute que +0,02.

### 5.2 Ce qu'elle change à la run

À 3 points, appliquée à un seul niveau :

| Variante | Un niveau tiré au hasard | Tous les niveaux (pour comparer) |
|---|---|---|
| −1 couleur, bande + 0,1 | 52,5 % (**+2,9** ± 0,1) | 74,4 % (+24,8 ± 0,7) |
| −1 couleur, même bande | 50,6 % (+1,0 ± 0,1) | 57,3 % (+7,7 ± 0,7) |
| bande + 0,1 seule | 52,0 % (+2,4 ± 0,1) | 70,5 % (+20,9 ± 0,5) |

Selon le niveau choisi, le gain va de +1,9 (niveau 3) à +3,6 (niveau 6). Le joueur ne voit pas le niveau avant de choisir, puisqu'il est regénéré : il n'a pas de moyen de viser le plus dur.

- **Sur un niveau, la carte vaut +3 points de run.** C'est un peu plus de la moitié d'une place unique (+5), et six fois moins qu'un point de patience.
- **Elle n'a de sens que si la bande est relevée.** Sans cela, elle change le genre du niveau, pas sa difficulté.

---

## 6. Les jokers

Un joker est un rejouage gratuit : une défaite prend un joker s'il en reste, sinon un point. Calcul par machine à états (points, jokers) :

| Configuration | Run | Écart |
|---|---|---|
| 4 points | 66,3 % ± 0,4 | référence |
| 3 points + 1 joker | 66,3 % ± 0,4 | +0,00 ± 0,00 |
| 5 points | 78,5 % ± 0,4 | référence |
| 3 points + 2 jokers | 78,5 % ± 0,4 | +0,00 ± 0,00 |
| 3 points + 2 jokers, au plus un par niveau | 77,7 % ± 0,4 | −0,80 ± 0,01 |

La simulation directe, essai par essai, donne 77,6 % pour 3 points + 2 jokers et 77,5 % pour 5 points (200 runs × 2 000 simulations ; le calcul donne 77,6 % pour les deux).

- **Un joker vaut exactement un point**, pour un bot. C'est vrai tant qu'il se consomme à la défaite et sans condition. La run tolère alors (points − 1) + jokers défaites, dans n'importe quel ordre.
- **L'équivalence casse dès qu'on ajoute une condition** :
  - au plus un joker par niveau : −0,8 point ;
  - un joker à déclarer avant l'essai, ou réservé à certains niveaux : moins, puisqu'il peut ne pas servir (non mesuré) ;
  - un joker qui repart de « Reprendre là » au lieu du début : sans doute bien plus, mais ce n'est plus la même amélioration (non mesuré, il faut simuler le bot depuis la frise).
- **La différence est ailleurs que dans les chiffres.** Un joker se voit comme un filet à part. Il ne se perd pas avec les points, et il peut se vendre ou se racheter autrement au kiosque. Pour le bot, c'est la même chose.

---

## 7. Le cumul

### 7.1 La pile, amélioration par amélioration

À la bande de base (0,70–0,80) :

| Pile | Run | Gain sur la ligne d'avant |
|---|---|---|
| Méta vide : 3 points | 49,6 % ± 0,4 | – |
| + 1 point (4) | 66,3 % | +16,7 |
| + 1 joker (≡ 5 points) | 78,5 % | +12,2 |
| + place de secours une fois (1re défaite) = **méta moyenne** | **82,2 % ± 0,3** | +3,7 |
| + 1 point (5) + 1 joker (2) | 93,7 % | +11,5 |
| place de secours sur tous les niveaux | 99,1 % | +5,4 |
| + une couleur de moins sur un niveau = **méta pleine** | **99,0 % ± 0,1** | 0,0 (dans le bruit) |

### 7.2 Chaque amélioration seule, puis en dernier

| Amélioration | Seule, sur la méta vide | Retirée de la méta pleine |
|---|---|---|
| + 1 point | +16,7 | – |
| + 2 points | +28,9 | 5e point : −0,8 |
| 1 joker | +16,7 | – |
| 2 jokers | +28,9 | −2,6 |
| Place une fois (1re défaite) | +5,3 | – |
| Place une fois (oracle) | +8,0 | – |
| Place sur tous les niveaux | **+34,3** | −6,2 (−4,6 si on garde la place unique) |
| Une couleur de moins, un niveau | +2,9 | 0,0 |

- **Les gains ne s'additionnent pas.** Seuls, deux points, la place partout et la couleur font +28,9, +34,3 et +2,9, soit 66 points. Il n'en manque que 50 pour atteindre 100 %. Chacun vaut donc beaucoup moins quand les autres sont déjà là.
- **La méta pleine banalise la run** à la bande de base : 99 % de réussite. L'anticipateur ne perd plus qu'une run sur cent. Avec une seule place au lieu de la place partout, il en gagne encore 94 % ; sans aucune place, 93 %.
- **La méta moyenne donne déjà 82 %**, au-delà des deux runs sur trois visées.

---

## 8. La bande

Onze bandes de 0,10 de large, de 0,20–0,30 à 0,90–1,00. 400 runs chacune, avec les mêmes graines. La bande « −1 couleur » est toujours relevée de 0,1, sans dépasser 0,90–1,00.

### 8.1 Ce que le générateur livre

| Bande visée | p moyen obtenu | p médian | Niveaux sous 0,60 | p avec + 1 place | p −1 couleur, bande + 0,1 |
|---|---|---|---|---|---|
| 0,20–0,30 | 0,480 | 0,425 | 72 % | 0,673 | 0,598 |
| 0,30–0,40 | 0,513 | 0,475 | 69 % | 0,705 | 0,630 |
| 0,40–0,50 | 0,560 | 0,540 | 61 % | 0,747 | 0,683 |
| 0,50–0,60 | 0,629 | 0,625 | 44 % | 0,797 | 0,733 |
| 0,60–0,70 | 0,691 | 0,695 | 28 % | 0,844 | 0,789 |
| 0,65–0,75 | 0,719 | 0,730 | 22 % | 0,861 | 0,823 |
| **0,70–0,80** | **0,757** | 0,770 | 14 % | 0,884 | 0,851 |
| 0,75–0,85 | 0,798 | 0,815 | 8 % | 0,907 | 0,874 |
| 0,80–0,90 | 0,828 | 0,845 | 5 % | 0,923 | 0,897 |
| 0,85–0,95 | 0,856 | 0,880 | 4 % | 0,936 | 0,897 |
| 0,90–1,00 | 0,890 | 0,930 | 4 % | 0,947 | 0,897 |

- **Le générateur suit la bande entre 0,65 et 0,85**, à 0,04 près : 0,69 obtenu pour 0,60–0,70, 0,83 pour 0,80–0,90.
- **En dessous de 0,60, il plafonne.** Les gros niveaux descendent jusqu'à 0,33–0,39. Mais le niveau 1 reste à 0,91 et le niveau 4 à 0,59, même pour la bande 0,20–0,30. On n'obtient pas de moyenne sous 0,48 avec cette rampe.
- **En haut, il sature aussi** : 0,89 pour 0,90–1,00.
- **La preuve tient partout** : 160 000 mesures, toutes à l'étape 0. Seules 6 mesures de la variante « + 1 place » sur 32 000 restent « inconnues » à 300 000 nœuds : la place agrandit l'espace de recherche du solveur. Leur niveau de base est prouvé, donc le niveau avec la place l'est aussi.

### 8.2 Réussite de run selon la bande

| Bande visée | 3 points | 4 points | 5 points | 7 points (5 + 2 jokers) | 3 points + place au dernier point | 3 points + place partout | Méta moyenne | Méta pleine |
|---|---|---|---|---|---|---|---|---|
| 0,20–0,30 | 2,2 % | 4,4 % | 7,5 % | 15,6 % | 3,2 % | 20,3 % | 9,9 % | 59,8 % |
| 0,30–0,40 | 3,9 % | 7,5 % | 12,4 % | 24,6 % | 5,3 % | 27,6 % | 15,8 % | 71,3 % |
| 0,40–0,50 | 8,0 % | 14,6 % | 22,7 % | 40,2 % | 10,5 % | 40,4 % | 27,4 % | 84,1 % |
| 0,50–0,60 | 17,5 % | 29,0 % | 41,0 % | 62,5 % | 21,3 % | 56,6 % | 46,5 % | 92,8 % |
| 0,60–0,70 | 31,1 % | 46,5 % | 60,2 % | 79,8 % | 36,0 % | 72,0 % | 65,2 % | 97,0 % |
| 0,65–0,75 | 38,3 % | 54,7 % | 68,2 % | 85,6 % | 43,4 % | 77,5 % | 72,8 % | 98,2 % |
| **0,70–0,80** | **49,1 %** | 65,9 % | 78,1 % | 91,7 % | 54,2 % | 84,3 % | 81,9 % | 99,0 % |
| 0,75–0,85 | 61,3 % | 76,7 % | 86,6 % | 95,7 % | 66,2 % | 89,7 % | 89,2 % | 99,4 % |
| 0,80–0,90 | 70,4 % | 83,8 % | 91,4 % | 97,6 % | 74,8 % | 92,9 % | 93,4 % | 99,6 % |
| 0,85–0,95 | 77,8 % | 88,7 % | 94,2 % | 98,2 % | 81,5 % | 94,7 % | 95,6 % | 99,6 % |
| 0,90–1,00 | 84,5 % | 92,3 % | 96,0 % | 98,6 % | 87,6 % | 95,5 % | 97,1 % | 99,6 % |

Les erreurs types vont de 0,1 à 1,0 point. La ligne 0,70–0,80 reprend les 400 premières runs de la base : 49,1 % au lieu de 49,6 % sur 1 000.

### 8.3 La bande qui donne une réussite visée

Centre de la bande, puis taux moyen obtenu par niveau entre parenthèses (interpolation linéaire entre deux bandes mesurées) :

| Réussite visée | Méta vide (3 points) | 4 points | 5 points | 3 points + place partout | Méta moyenne | Méta pleine |
|---|---|---|---|---|---|---|
| 1/3 | 0,67 (0,70) | 0,57 (0,64) | 0,51 (0,60) | 0,39 (0,53) | 0,48 (0,58) | **hors d'atteinte** : 60 % au plus bas |
| 1/2 | 0,75 (0,76) | 0,67 (0,70) | 0,60 (0,66) | 0,51 (0,60) | 0,57 (0,64) | **hors d'atteinte** |
| **2/3** | **0,83 (0,82)** | 0,75 (0,76) | 0,69 (0,71) | 0,62 (0,67) | **0,66 (0,70)** | **0,31 (0,50)** |
| 4/5 | 0,92 (0,87) | 0,82 (0,81) | 0,76 (0,77) | 0,72 (0,73) | 0,74 (0,75) | 0,42 (0,54) |

- **Pour la méta vide** : une run sur deux demande la bande 0,70–0,80, deux sur trois la bande 0,78–0,88.
- **La méta pleine ne descend pas sous 60 %.** Avec la rampe Difficile, même la bande la plus basse ne la ramène pas à une run sur deux. Pour 2/3, il faut viser 0,26–0,36 : c'est au bord de ce que le générateur sait livrer, avec 70 % des niveaux sous 0,60.

### 8.4 La valeur d'une amélioration dépend de la bande

Gain apparié sur la méta vide (3 points), en points de réussite de run :

| Bande visée | Méta vide | + 1 point | + 2 points | + 4 points (5 + 2 jokers) | Place une fois (à vue) | Place partout | −1 couleur, un niveau | Méta moyenne | Méta pleine |
|---|---|---|---|---|---|---|---|---|---|
| 0,20–0,30 | 2,2 % | +2,2 | +5,2 | +13,4 | +1,0 | +18,1 | +0,4 | +7,7 | +57,6 |
| 0,40–0,50 | 8,0 % | +6,6 | +14,7 | +32,2 | +2,6 | +32,4 | +1,3 | +19,4 | +76,1 |
| 0,50–0,60 | 17,5 % | +11,5 | +23,5 | +45,0 | +4,3 | +39,1 | +2,0 | +29,0 | +75,3 |
| 0,60–0,70 | 31,1 % | +15,3 | +29,0 | +48,6 | +5,8 | +40,9 | +2,6 | +34,1 | +65,9 |
| 0,70–0,80 | 49,1 % | +16,7 | +29,0 | +42,5 | +7,0 | +35,1 | +3,0 | +32,7 | +49,9 |
| 0,80–0,90 | 70,4 % | +13,5 | +21,1 | +27,2 | +5,9 | +22,5 | +2,0 | +23,0 | +29,2 |
| 0,90–1,00 | 84,5 % | +7,8 | +11,4 | +14,0 | +4,0 | +11,0 | 0,0 | +12,6 | +15,0 |

Les erreurs types appariées sont de 0,1 à 0,7 point (1,0 pour la méta pleine en bas).

- **Un point de patience vaut le plus autour d'une run sur deux** : +15 à +17 entre les bandes 0,60–0,70 et 0,75–0,85. Il ne vaut que +2 quand la run est perdue d'avance, et +8 quand elle est presque gagnée.
- **La place partout vaut le plus quand les niveaux sont durs** : +41 vers 0,65, plus que 2 points de patience (+29). C'est elle qui creuse l'écart entre la méta vide et la méta pleine.
- **L'écart entre la méta vide et la méta pleine** est de 50 points à la bande de base, 66 points vers 0,65, et 76 points vers 0,45.

---

## 9. Pour doser la méta

### 9.1 Le prix de chaque amélioration

À la bande de base (0,70–0,80), où la méta vide gagne une run sur deux. La dernière colonne convertit le gain en points de patience.

| Amélioration | Gain de réussite de run | En points de patience |
|---|---|---|
| 1 point de patience (le 2e : +12,2) | **+16,7** | 1 |
| 1 joker | +16,7 | 1, exactement |
| Place de secours une fois par run | +5 (à la 1re défaite, au dernier point ou au dernier niveau) à +7 (à vue) ; +8 au mieux | 0,3 à 0,4 |
| Place de secours sur tous les niveaux | **+34,3** | 2,7 |
| Une couleur de moins sur un niveau, bande + 0,1 | +2,9 | 0,2 |
| Une couleur de moins, bande inchangée | +1,0 | 0,06 |

La place partout donne 83,9 % : entre 5 points (78,5 %) et 6 points (86,7 %), d'où 2,7 points de plus que la base.

### 9.2 La bande à viser pour deux runs sur trois

| Méta | Contenu | Bande pour 2/3 (centre) | p moyen par niveau |
|---|---|---|---|
| Vide | 3 points | **0,83** | 0,82 |
| Légère | 4 points, place une fois (à vue) | 0,72 | – |
| **Moyenne** | 4 points, 1 joker, place une fois (1re défaite) | **0,66** | 0,70 |
| Pleine sans la place partout | 5 points, 2 jokers, place une fois (à vue), une couleur de moins | 0,53 | – |
| **Pleine** | 5 points, 2 jokers, place partout, une couleur de moins | **0,31** | 0,50 |

Et ce que chaque méta gagne à ces bandes :

| Bande (centre) | Vide | Légère | Moyenne | Pleine sans la place partout | Pleine |
|---|---|---|---|---|---|
| 0,31 (2/3 pour la méta pleine) | 3 % | 9 % | 13 % | 28 % | 67 % |
| 0,66 (2/3 pour la méta moyenne) | 33 % | 55 % | 67 % | 86 % | 97 % |
| 0,83 (2/3 pour la méta vide) | 67 % | 86 % | 92 % | 98 % | 99,5 % |

### 9.3 Ce qu'on en conclut

1. **Une bande fixe ne peut pas servir toute la méta.** Calée sur la méta moyenne (0,66), elle donne une run sur trois au débutant et 97 % à la méta pleine. Calée sur la méta pleine (0,31), elle laisse 3 % au débutant.
2. **Si la réussite doit rester à 2/3, la bande doit suivre la méta.** Pour 2/3, chaque point de patience demande de baisser le centre de la bande de 0,06 à 0,08 (0,83 → 0,75 → 0,69). La place partout demande de le baisser de 0,21 (0,83 → 0,62). Le générateur ne suit plus la bande sous 0,60 et ne livre jamais moins de 0,48 par niveau en moyenne : il peut compenser une méta moyenne, pas une méta pleine. C'est le rôle de l'affluence (§5.15), ou d'une bande liée au rang de méta.
3. **La patience est la bonne monnaie de base.** Elle est lisible et son rendement baisse : +17, +12, +8, +5. Au-delà de 5 points (ou 3 points et 2 jokers), elle ne change plus grand-chose à la bande de base.
4. **Le joker vaut un point.** Le choix entre les deux est une question de lisibilité ou d'économie, pas de puissance. Une limite d'un joker par niveau ne coûte que 0,8 point.
5. **La place partout est trop forte pour une amélioration permanente.** Seule, elle vaut +34, soit 2,7 points de patience. C'est elle qui empêche de ramener la méta pleine sous 60 %. Une fois par run, elle vaut +5 à +7 : un bon palier. Il faudrait mesurer une version « une fois par quartier » avant de la proposer en haut de l'arbre.
6. **La couleur de moins est une petite amélioration sûre.** Elle vaut +3 sur un niveau, et ne vaut que par la bande relevée. C'est en fait « un niveau à + 0,1 de bande », présenté autrement.
7. **Ces prix sont ceux du bot.** Pour un humain, ils peuvent changer dans un sens ou dans l'autre (§10). La bande se règle ensuite sur les parties de Guillaume, à l'étape 1 du plan (§7.3).

---

## 10. Les limites

- **Un bot n'est pas un humain.** L'anticipateur regarde deux coups plus loin et repère les impasses. Il est omniscient sur la file. Avec la v0.1, des niveaux où il gagnait 0,9 à 1,0 ont été jugés « très faciles » (`docs/levels.md`). Les chiffres donnent **un ordre** entre les réglages et des **ordres de grandeur** entre les améliorations. Ils ne prédisent pas la réussite de Guillaume.
- **Un essai du bot ne lui apprend rien.** Ses essais sont indépendants. Ceux d'un humain ne le sont pas : il a vu la frise et connaît le piège, et son second essai réussit plus souvent que le premier. À taux égal au premier essai, les réussites de run mesurées ici sont donc des **bornes basses** pour lui. La valeur d'un point de patience change aussi, mais on ne sait pas dans quel sens : elle dépend de l'endroit où se trouve sa réussite de base (§8.4). À l'inverse, un humain fatigué ou pressé peut rater plusieurs fois le même niveau.
- **La place de secours est une borne haute.** Le bot l'a dès le premier coup. Un joueur qui l'ouvre au milieu d'une partie mal engagée en tire moins.
- **Le glouton ne gagne jamais de run.** Il ne permet pas de mesurer la méta. Le générateur suppose qu'un joueur qui réfléchit joue au moins aussi bien que l'anticipateur (commentaire de `GenParams::look`) ; un joueur pressé peut jouer moins bien. Où se place Guillaume, seule l'étape 1 le dira.
- **La forme de la run compte** (§2.4). Les chiffres valent pour 7 + 5i, sans pic ni heure de pointe, sans règle de quartier, sans banc (v0.3.2). Une autre rampe demande de remesurer.
- **La bande n'est pas suivie niveau par niveau.** Le générateur vise avec 12 parties de l'anticipateur seulement : 27 % des niveaux tombent dans la bande. Un niveau très dur arrive une fois sur sept. Pour un humain, c'est ce niveau qui fait perdre la run, et c'est là qu'une aide pèse le plus.
- **Ce qui n'est pas mesuré** : les bonus de la réserve de run (Annuler, + Place, l'Aimant), que les bots ne savent pas jouer ; « Reprendre là » contre un point ; les cartes tirées entre deux niveaux ; la durée d'une run.

---

## Annexe : refaire les mesures

L'exemple jetable `examples/_etude_meta.rs` a été supprimé. Il tenait en 150 lignes et n'utilisait que l'API publique : `gen::{endless_params, generate_info, GenParams}`, `logic::LevelDef`, `skill::Skill` et `solver::difficulty`. Rien dans `src/` n'a changé.

1. **Paramètres d'un niveau.** `p = endless_params(7 + 5i, Skill::Hard)`, puis `p.look = (c − 0,05, c + 0,05)` bornée à [0, 1], et `p.tier = 0`. Pour « −1 couleur », `p.colors − 1` ; pour « bande + 0,1 », le centre `min(c + 0,1, 0,95)`. `vehicles` ne dépend pas des couleurs : on ne le recalcule pas.
2. **Génération.** `generate_info(&p, graine)` avec la graine du §1.4, la même pour la base et ses variantes regénérées. On note `GenInfo.stage` et `penalty`, les couleurs et les garages livrés.
3. **+ 1 place.** On clone le `LevelDef`, puis `slots += 1` et `locked −= 1`.
4. **Mesure.** `difficulty(&niveau, 200, graine ^ étiquette)`. On note `lookahead_win × 200`, `greedy_win × 200`, `solvable` et `min_slots`. La variante « sélection » refait la mesure de base avec 40 parties et une autre étiquette.
5. **Parallélisme.** Une file de runs (bande, run) partagée par 10 fils (`std::thread::scope`, `AtomicUsize`). Les lignes sont triées avant l'écriture : le fichier ne dépend pas de l'ordre des fils.
6. **Analyse** (un script hors du dépôt), pour chaque run :
   - pour un niveau à W victoires sur N = 200, la probabilité de f défaites puis d'une victoire vaut Π_{j<f} (N − W − j)/(N − j) × W/(N − f) ;
   - la réussite à h défaites permises se calcule par récurrence sur les niveaux, en gardant la loi du nombre de défaites de 0 à h ;
   - la place « au dernier point » ou « à la 1re défaite » change d'urne en cours de niveau : un état (défaites, place utilisée) ;
   - les jokers ont leur propre machine à états (points, jokers, jokers pris sur ce niveau) ;
   - la simulation directe tire les essais un à un, sans remise, dans l'urne de chaque niveau.
7. **Commandes** (sortie hors du dépôt) :
   - `cargo run --release --example _etude_meta -- base.csv 1000 7 0.75 1` (base, avec les variantes de décomposition) ;
   - `… -- map6.csv 200 6 0.75 0` (rampe 6 + 5i) ;
   - `… -- sweep.csv 400 7 0.25,0.35,0.45,0.55,0.65,0.70,0.80,0.85,0.90,0.95 0` (balayage).
