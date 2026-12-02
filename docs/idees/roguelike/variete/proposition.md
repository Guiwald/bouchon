# La variété des Tournées : la proposition

Le 30/11/2026, Guillaume a accepté une méta-progression resserrée, d'environ 15 runs (question 14 du plan), **à une condition** : « si c'est court, il faut que ce soit rejouable, et donc que chaque partie ait l'air différente (grâce aux différents objets combinés différemment) ». Ce document dit comment le tenir. Il pose d'abord une mesure de la variété, puis propose un catalogue d'objets, et dit ce qui doit avancer dans les étapes du plan.

**Révisé le 30/11/2026 après la critique de Gemini** (§10.2). La première version (commit `f668d69`) avait trois défauts que la critique a montrés : ses reliques de ligne comptaient le plateau livré sans demander aucun coup particulier ; deux de ses exemples de synergie étaient impossibles ; sa mesure principale récompensait surtout le tirage du décor. Les reliques paient maintenant sous une condition de jeu, la Zone d'activités garde les groupes et la barrière de la rampe, et deux mesures s'ajoutent. Une troisième mesure des bots porte sur la configuration recommandée.

**Remesuré le 01/12/2026 sur la v0.9.0, le code de la 1.0** (`../etape0/rapport.md`, §6) : avec le banc au 7ᵉ niveau, les conclusions tiennent, mesurées comme modélisées (distance de main 0,62, 0,47 à décor égal, pour la politique mixte) ; les écarts de difficulté entre décors grandissent un peu (écart type 4,1 points au lieu de 3,5). Le 02/12/2026, Guillaume a décidé de retirer ce banc de la Tournée tant que le quartier Arrêt de car n'existe pas (`../plan.md`, §5.17) : sans lui, ces écarts devraient revenir à ceux de la v0.3.2 [à vérifier].

**Décidé par Guillaume le 30/11/2026 : les cinq questions 21 à 25, comme recommandé (a).** Les quartiers viennent à l'étape 2, avec la méta ; les reliques en lignes et la liaison, à l'étape 3 ; une seule marge à la fois, et un Deuxième souffle limité à un quartier ; la Mascotte donne le choix entre deux reliques de ligne tirées.

**Ce qui est fixé, et ne se rouvre pas ici** : deux runs sur trois au front d'affluence (Q13) ; le Dépôt de 8 pièces et les places du car (`../meta/proposition.md`) ; la Tournée du jour nue ; pas de 4ᵉ klaxon ; les profils de départ à l'étape 4b (Q18, décidée ; voir la question 25).

**Comment lire les renvois.**
- **§5.12, §7…** sans autre précision renvoient à `../plan.md`. **T1 à T23** sont les éléments de la méta (`../meta/proposition.md`). **B1 à B16** sont les briques de `../faisabilite.md`.
- **C, G** : les idées de `../recherche_claude.md` et `../recherche_gemini.md`. **MB** : `../meta/recherche_ludique.md`. **M2-x** : `../meta/gemini/m2_elements_ludiques.md`. **K…** : la critique de Gemini sur la méta. **J1 à J18** : la critique de Gemini sur ce document (§10.2).
- `gemini/v1_propositions.md` : les propositions d'objets de Gemini. `gemini/v2_critique.md` : sa critique de la première version.
- `outils/` : l'exemple des bots, les scripts et leurs sorties (`outils/README.md`).

**Comment lire les chiffres.**
- **(mesuré)** : les bots, sur la **v0.3.2** (code inchangé depuis le commit `13fdef8`), Mac M1 Max, 200 parties de l'anticipateur par niveau et par variante. Trois mesures :
  - **les quartiers du plan** : 400 runs × 7 décors × 8 niveaux, **76 800 mesures** (`outils/resultats_mesures.txt`) ;
  - **les quartiers « purs »**, niveaux de base seuls : 200 runs (`outils/resultats_mesures_purs.txt`) ;
  - **la configuration recommandée**, garages réservés à la Zone : 160 runs, **32 618 mesures** (`outils/resultats_mesures_gz.txt`).
- **(mesuré + calcul)** : une réussite de run recomposée niveau par niveau sur ces mesures, comme dans `../meta/mesures.md` (une défaite coûte un klaxon et fait rejouer le même niveau ; les essais du bot sont indépendants).
- **(calcul)** : un calcul exact, sans simulation.
- **(modèle)** : le modèle du tirage (`outils/modele_variete.py`). Il joue des choix de reliques sur les niveaux mesurés. Les tickets, les conditions de jeu et la valeur des outils pour un humain y sont des **estimations**.
- **[estimation]** : personne ne l'a mesuré.

Tous les chiffres « bot » sont ceux de l'**anticipateur**, qui regarde deux coups plus loin. Pour Guillaume, ce sont des repères, pas des prédictions (§4.3 du plan).

---

## 1. En bref

- **La mesure.** « Aucune option prise plus de 75 % du temps » repère un choix évident, pas deux runs qui se ressemblent. Je mesure surtout **la distance de main** entre deux Tournées qui se suivent, et la même **à décor égal**, entre deux runs qui ont tiré les mêmes quartiers : celle-là ne compte que les choix du joueur (§2).
- **Le diagnostic.** Avec le catalogue du plan, on finit presque chaque run avec la même main. Pour la politique mixte : distance de main **0,12**, **0,12** à décor égal, et le même ensemble de reliques dans **100 %** des runs gagnées (modèle). Ce qu'on combine ne change que ce qui rapporte, et vaut la même chose dans chaque run.
- **La proposition : une ligne par quartier** (§5).
  - Chaque quartier a deux reliques : une **relique de gain**, qui paie un geste propre au quartier, sous **une condition de jeu** (un bus en cascade, une barrière levée avant la mi-file…), et un **outil**, qui change ce qu'on y fait (un bonus offert, une levée partielle, une information).
  - **Le sac d'une run suit son décor** : 5 reliques communes et les lignes de ses trois quartiers, soit 11 reliques. Une relique de ligne n'est proposée que pendant son quartier ou celui d'avant.
  - **La liaison**, une règle unique, paie un départ qui fait payer deux reliques de ligne.
  - **Les garages sont réservés à la Zone d'activités**, qui garde les groupes et la barrière de la rampe.
- **Ce que le modèle en dit** (§6). Politique mixte : distance de main **0,63**, **0,48** à décor égal (0,12 et 0,12 avec le plan) ; même ensemble de lignes dans **5 %** des runs gagnées (100 %). Ces conclusions tiennent quand on change les estimations du modèle. **Le choix évident (V6) n'est pas tenu** : la relique la plus forte du moment est prise à environ 90 %, dans le plan comme dans la proposition ; c'est un réglage de prix à faire sur des tickets mesurés.
- **Ce que les bots ont mesuré** (§4) :
  - les quartiers changent ce qu'on voit (7,8 bus par niveau aux Écoles contre 2,7 ; 11 groupes en Gare contre 4,2) ; ils changent aussi un peu la difficulté (de 45,7 % à 59,7 % pour une run d'un seul quartier), d'où **un décalage de bande par quartier** ;
  - **compté sur le plateau livré, une relique de ligne rapporte 2,2 à 3,3 fois plus dans son quartier** qu'ailleurs, ou ne paie que là ; avec les conditions de jeu, c'est une borne haute ;
  - **7 paires de reliques de ligne sur 10** peuvent payer un même départ, donc se lier ;
  - **une place de plus vaut deux fois plus selon le quartier** : +7,8 points de réussite de run sur un quartier de Gare, +16,0 au Stade ;
  - **couper les groupes de 3 en 2 + 1** sur un niveau déjà prouvé le laisse gagnable dans **3 669 cas sur 3 669**, et aide (+0,07 à +0,12 par niveau) ; **lever les barrières** n'aide pas le bot (−0,015 à 0,000) ;
  - **une vraie synergie** : sur un quartier de Gare, la coupe des groupes et une place de plus valent ensemble **+21,6 points**, contre +18,1 pour la somme. D'où **une seule marge à la fois** ;
  - le **Deuxième souffle** du plan vaut un klaxon entier (+16,0 points). Limité à un quartier, il vaut +9 à +11.
- **Ce qui avance** (§7), décidé le 30/11/2026 : les quartiers à l'étape 2, avec la méta (question 21) ; les lignes et la liaison à l'étape 3 (questions 22 et 23). Les profils restent à l'étape 4b ; la Mascotte donne le choix entre deux reliques de ligne tirées (question 25).
- **Le coût** : 11 reliques nouvelles et une règle, environ 25 clés de texte, à la place des 4 ou 5 reliques de gain prévues. Rien dans le solveur ni le moteur.

---

## 2. La mesure de la variété, posée avant le catalogue

### 2.1 Ce que « avoir l'air différente » veut dire

Une Tournée montre trois choses au joueur :
- **le décor**, que le tirage impose : les trois quartiers, la règle de l'heure de pointe, les véhicules et les mécaniques des niveaux ;
- **la main**, qu'il compose : les reliques qu'il tient, la réserve, les pièces du car ;
- **le jeu**, ce qu'il fait de l'un et de l'autre : les rues prises, les paris, les bonus dépensés, les coups qu'il cherche.

Le décor change tout seul, par le tirage. La main ne change que si le catalogue le permet. C'est elle que vise la condition de Guillaume : « grâce aux différents objets combinés différemment ».

### 2.2 Pourquoi le critère du plan ne suffit pas

Le plan demande qu'aucune option ne soit prise plus de 75 % du temps où elle est proposée (§7.5). Ce critère repère un choix évident. Il ne dit pas que deux runs diffèrent :
- sept reliques prises chacune 60 % du temps passent le critère ;
- mais avec neuf récompenses par run, on finit chaque run avec presque les mêmes cinq.

### 2.3 Les mesures retenues

| # | Mesure | Ce qu'elle compte | Seuil | Ce qu'elle ne voit pas |
|---|---|---|---|---|
| **V1** | **La distance de main** | Entre deux runs qui se suivent, la distance de Jaccard entre les reliques tenues en fin de run : 0 pour la même main, 1 pour deux mains sans relique commune. | moyenne **≥ 0,5** ; moins de **10 %** des paires sous 0,25 | Ce qui vient du tirage et ce qui vient des choix. |
| **V1d** | **La distance de main à décor égal** | La même, entre deux runs qui ont tiré les mêmes trois quartiers. Elle ne compte que les choix (J1). | **≥ 0,35** | Les runs à décor différent. |
| **V1j** | **La distance de jeu** | La même, sur les seuls objets qui changent les coups : outils et marges (J2). | **≥ 0,45** | Les reliques de gain, même à condition de jeu. |
| **V2** | **Le même ensemble de lignes** | Parmi les runs gagnées, la part de l'ensemble de lignes le plus fréquent. Une ligne, c'est une famille de reliques (§5). | **≤ 25 %** | L'ordre des choix. |
| **V3** | **Les lignes effectives** | Le nombre de lignes « comme si elles étaient jouées à parts égales » : l'inverse de la somme des carrés des parts de la ligne principale. | **≥ 3** | Il grimpe tout seul quand la main est petite (J3). |
| **V4** | **La valeur qui dépend du décor** | Pour chaque relique de ligne, ce qu'elle rapporte dans son quartier, divisé par ce qu'elle rapporte en moyenne dans les autres. Compté sur les niveaux livrés. | **≥ 2** | La condition de jeu : c'est une borne haute. |
| **V5** | **La synergie réelle** | Pour une paire d'objets, le gain des deux ensemble moins la somme des gains seuls, en tickets ou en réussite de run. | **> 0** pour au moins une paire de chaque ligne ; aucune paire qui achète la run | Le plaisir d'un gros coup. |
| **V6** | **Le choix évident** (le critère du plan, gardé) | La part du temps où une relique est prise quand elle est proposée. | **≤ 75 %** pour la politique gloutonne et la mixte | La variété : c'est un garde-fou. |

**D'où viennent les seuils.**
- **0,5 pour V1** vient du calcul du §2.4 : deux mains de 5 reliques tirées au hasard dans un sac de 12 sont à 0,74 l'une de l'autre ; je demande les deux tiers de ce hasard pur. Je l'ai fixé après un premier essai du modèle sur 10 runs : c'est un choix, pas une loi.
- **0,35 pour V1d et 0,45 pour V1j** sont ceux que propose la critique de Gemini (J1, J2), sans que je les ajuste.
- **V6** ne vaut que pour le glouton et le mixte : le prudent prend toujours une marge quand il en voit une. Je l'ai restreint après un premier essai, où le prudent l'échouait.

**Plusieurs politiques, pas une.** Une seule politique de choix mesure la politique, pas le catalogue. Le modèle (§6) en fait tourner cinq :
- le **glouton** : les tickets seuls (c'est la politique du plan, §7.5) ;
- le **prudent** : la réussite de run seule ;
- le **mixte** : un point de réussite vaut deux tickets [estimation] ;
- le **joueur de ligne** : le mixte, qui préfère compléter une ligne ;
- le **hasard**, comme repère.

Les seuils V1 à V3 valent pour le mixte et le prudent.

### 2.4 Ce que le calcul dit de la taille du catalogue

- **Combien de reliques passent dans une run.** 7 récompenses de 2 reliques et une option sûre, plus 2 kiosques qui en montrent 2 : **18 cartes de relique** au plus. Le joueur en garde 3 à 6 selon sa politique (modèle, §6).
- **Le piège du petit catalogue.** Si le sac compte à peine plus de reliques qu'on n'en prend, chaque run finit avec presque tout. Avec les 7 reliques du plan et une seule marge active, on tient au plus 5 reliques sur les 5 possibles.
- **La règle de pouce** (calcul). Deux mains de k reliques tirées au hasard parmi N en ont en moyenne k²/N en commun, tant que k reste loin de N. Pour k = 5 :

  | N | Reliques communes | Distance de main |
  |---|---|---|
  | 7 (le plan) | presque 5 : on tient tout | proche de 0 |
  | 12 | 2,1 | 0,74 |
  | 16 | 1,6 | 0,82 |
  | 24 | 1,0 | 0,89 |

  Il faut donc **au moins deux fois plus de reliques dans le sac d'une run que de reliques tenues**.
- **Ce que je n'en tire pas.** Gemini propose 30 à 34 objets (`gemini/v1_propositions.md`, §5) : 60 à 70 clés de texte de plus, en six langues. Je cherche la variété dans la valeur qui dépend du décor (V4) : 17 reliques en tout, 11 au sac d'une run.

### 2.5 Ce qui est mesuré, ce qui est modélisé

- **Mesuré** (bots) : la réussite de l'anticipateur sur chaque niveau, avec ou sans une place de plus, avec ou sans ses groupes, avec ses groupes de 3 coupés, avec ou sans ses barrières ; les véhicules et les mécaniques livrés ; la preuve des niveaux allégés (§4).
- **Mesuré + calcul** : les réussites de run, recomposées sur ces niveaux ; les paires de mécaniques présentes sur un même niveau.
- **Modélisé** : tout ce qui suppose un choix, soit V1, V1d, V1j, V2, V3, V6 et la part de V5 comptée en tickets. Les bots ne choisissent pas de relique, ne comptent pas de tickets et ne jouent aucun bonus.
- **[estimation]** : la part des événements qui remplissent une condition de jeu, les tickets des reliques communes, la valeur pour un humain des objets que les bots ne jouent pas.

---

## 3. Les deux groupes d'objets

### 3.1 Le critère

- **Change la façon de jouer** : l'objet change ce qu'on voit sur le plateau ou ce qu'on a en main, donc les coups qu'on cherche. Deux runs qui diffèrent par ces objets diffèrent à l'œil.
- **Ne change que ce qui rapporte** : l'objet paie des tickets ou des kilomètres pour une chose que le joueur faisait déjà. Le plateau et la main restent les mêmes.
- **Le cas mixte.** Une relique de gain change ce que l'on cherche à bien faire, et la rue qu'on choisit (C8 : « avec Gros porteurs, on choisit la rue riche en bus »). Elle ne change les coups que si elle demande un geste que la victoire seule ne donne pas : à la victoire, tous les bus partent, toutes les barrières se lèvent (J17). D'où les conditions de jeu du §5.

La famille vient de `../faisabilite.md`, §2 : (a) avant la génération, (a′) morsure jusqu'au par, (b) marge, (c) verbe nouveau.

### 3.2 Le classement

| Objet | Où | Famille | Groupe | Pourquoi |
|---|---|---|---|---|
| Les quartiers | §5.12 | (a) | **jeu** | Ils changent les véhicules et les mécaniques (mesuré, §4.1). |
| L'heure de pointe | §5.9 | (a) | **jeu** | Une règle annoncée, préparée toute la run. |
| Les allures, la Rue chargée | §5.8, §5.10 | (a) | jeu, peu visible | Elles changent la difficulté, presque pas l'aspect. |
| Une couleur de moins | §5.8 | (a) | jeu, peu visible | Le générateur recale : elle change le genre, pas la force (`../meta/mesures.md`, §5). |
| Le panneau Embouteillage, le panneau Correspondances | §5.15 | (a) | jeu | Des allures plus chargées ; deux couleurs groupées de plus. |
| Le pari, Travaux | §5.11, §5.15 | (a′) | **jeu** | Moins de places : on garde la marge autrement. |
| Les contrats (tenir le par, sans bonus) | §5.11 | – | **jeu** | Une contrainte choisie. |
| La réserve et son 3ᵉ bonus tiré | §5.4 | (b) | **jeu** | La boîte à outils change : une Grue n'est pas un Aimant. |
| La sonde, le ticket de reprise | §5.3, §5.7 | (b) | jeu | Une information, une seconde chance au coup près. |
| Place de secours, Place de dépannage | §5.8, §5.14 | (b) | **jeu** | Six places au lieu de cinq : d'autres coups deviennent possibles. |
| Annulation offerte | §5.14 | (b) | jeu | Elle change le prix d'un essai. |
| Deuxième souffle, point de patience | §5.14, §5.8 | (b) | ne se voit pas | Un pardon : rien ne change tant qu'on ne perd pas. |
| Les filets du Dépôt (Dépanneuse, Sursis) | T1, T6 à T8 | (b) | ne se voit pas | Idem. |
| Le rodage des bonus | T9 | (b) | **jeu** | Le bonus fait autre chose (Annuler sur deux coups…). |
| La Feuille de route, le Klaxon d'or | T3, T4 | (b) | mixte | Ils paient le beau jeu en charges de bonus. |
| Le Détour | T2 | – | choix | Il change ce qu'on tire, pas ce qu'on joue. |
| La Mascotte | T5 | – | selon la relique | Une relique de départ. |
| Les profils de départ | T19 | (b) et (a) | **jeu** | Une autre réserve, un quartier favori. |
| Les tickets et leurs primes, la prime de convoi | §5.5, §5.13 | – | **rapporte** | |
| Sobriété, Rotation, Covoiturage, Gros porteurs (première version) | §5.13 | – | **rapporte** ; mixte avec un décor | Gros porteurs paie chaque bus, et tous partent à la victoire. |
| Les kilomètres, le multiplicateur, la prime de record, les galons | T10, T15, T16 | – | rapporte (méta) | |

### 3.3 Ce que le classement montre

- **Le plan a beaucoup d'objets de jeu, presque tous dans le décor.** Les quartiers, l'heure de pointe, le pari et les panneaux changent la façon de jouer. Mais ce sont des tirages ou des réglages, pas des objets qu'on combine.
- **Dans la main, ce qui change la façon de jouer est rare** : la réserve, les marges, le rodage. Et les marges ne se combinent pas : une seule est active.
- **Ce qu'on combine ne change que ce qui rapporte.** Les quatre reliques de gain du plan paient en tickets ; la même relique vaut à peu près la même chose dans chaque run.
- **La conséquence.** Pour que des objets combinés différemment fassent des runs différentes, il faut **attacher les objets de la main au décor**, et **leur faire demander des coups**. Le décor change alors la main, et la main change le jeu.

---

## 4. Ce que mesurent les bots

**La méthode** (annexe). Chaque run de 8 niveaux est générée dans le témoin (la rampe du plan, §5.1, bande 0,70–0,80) et dans chacun des six quartiers, avec la même graine de niveau. Un quartier, ce sont les paramètres du §5.12 posés sur la rampe, au plus deux mécaniques par niveau. Une run à trois quartiers se recompose ensuite à partir des niveaux mesurés : niveaux 1 à 3, 4 à 6, puis 7 et 8. Aucun niveau de secours sur les 42 560 niveaux de base générés.

Trois configurations ont été mesurées :
- **les quartiers du plan**, posés sur la rampe, qui garde ses garages partout (§4.1 à §4.6) ;
- **les quartiers « purs »**, chacun avec sa seule mécanique (§4.7) ;
- **la configuration recommandée** : les garages réservés à la Zone d'activités, qui garde les groupes et la barrière de la rampe ; ailleurs, la rampe sans garages (§4.8). C'est sur elle que tourne le modèle du §6.

### 4.1 Les quartiers changent ce qu'on voit

| Quartier | Ce qui change, par niveau (mesuré, quartiers du plan) |
|---|---|
| Témoin (la rampe) | 2,5 bus, 17 voitures ; 1,3 garage ; 4,6 groupes ; 0,4 barrière ; 54 cases ; 5,4 couleurs |
| **Écoles** | **7,2 bus**, 9,7 voitures |
| **Vieille ville** | **40 cases** au lieu de 54 ; 11,8 voitures |
| **Zone d'activités** | **1,9 garage** (3,5 % des garages perdus en silence), 7,5 voitures de garage |
| **Gare** | **12,3 groupes** ; pas de barrière |
| **Marché** | **7 couleurs**, **24,2 voitures**, 1,4 bus |
| **Stade** | **une barrière** à chaque niveau ; pas de groupe |

Le par, lui, ne bouge presque pas : de 4,1 à 4,3 places selon le quartier (mesuré). Le décor change le plateau, pas la marge.

### 4.2 Le décor change aussi un peu la difficulté

| Quartier | Anticipateur moyen | 1ᵉʳ et 9ᵉ déciles, par niveau | Dans la bande ± 0,05 | Réussite de run, 8 niveaux de ce quartier |
|---|---|---|---|---|
| Témoin | 0,757 | 0,57 – 0,94 | 51 % | 48,9 % ± 0,7 |
| Écoles | 0,768 | 0,57 – 0,96 | 49 % | 51,6 % ± 0,7 |
| Vieille ville | 0,779 | 0,57 – 0,99 | 46 % | 54,1 % ± 0,7 |
| Zone d'activités | 0,764 | 0,59 – 0,92 | 56 % | 52,0 % ± 0,7 |
| Gare | 0,727 | 0,53 – 0,91 | 49 % | **40,8 %** ± 0,8 |
| Marché | 0,721 | 0,53 – 0,90 | 52 % | **39,7 %** ± 0,7 |
| Stade | 0,775 | 0,59 – 0,95 | 51 % | **54,4 %** ± 0,7 |

(mesuré, quartiers du plan ; la run se recompose avec 3 klaxons, mesuré + calcul)

- **Le générateur recale, mais pas tout.** L'anticipateur moyen reste à ± 0,04 du témoin. Sur 8 niveaux, ces écarts s'accumulent : 15 points entre le Marché et le Stade.
- **Les niveaux sont dispersés.** La moitié seulement tombe dans la bande ± 0,05 : c'était déjà le cas sans quartier (`../faisabilite.md`, §2). 8,6 % des niveaux sont sous 0,55 (J11).
- **Sur une vraie Tournée, trois quartiers se compensent.** Sur les 120 décors possibles (trois quartiers parmi six, dans l'ordre), la réussite va de **40,8 %** (Marché, Gare, Zone) à **54,5 %** (Vieille ville, Zone, Stade), avec un écart type de **3,2 points** entre décors (mesuré + calcul).
- **La parade : un décalage de bande par quartier.** Relever la bande des quartiers durs d'environ 0,03, baisser celle des quartiers doux d'environ 0,02 : ce sont les écarts mesurés de l'anticipateur moyen [estimation : à vérifier par une seconde mesure]. Le critère : chaque quartier à ± 5 points du témoin.

### 4.3 Une place de plus vaut deux fois plus selon le quartier

| Quartier | +1 place, par niveau | Sur un quartier entier (le 2ᵉ), à la run |
|---|---|---|
| Gare | +0,082 | **+9,4 pts** |
| Vieille ville | +0,113 | +13,1 |
| Écoles | +0,122 | +14,0 |
| Marché | +0,139 | +14,1 |
| Témoin | +0,127 | +14,8 |
| Zone d'activités | +0,158 | +16,7 |
| Stade | +0,146 | **+16,8** |

(mesuré, quartiers du plan ; puis mesuré + calcul)

La Place de dépannage du plan est donc déjà un objet dont la valeur dépend du décor : elle vaut 1,8 fois plus au Stade qu'en Gare. En Gare, les groupes bloquent autrement qu'une place pleine.

### 4.4 Lever une mécanique : les groupes oui, les barrières non

On prend le niveau généré et prouvé, puis on retire ses barrières, ou on fait voyager seuls les passagers de ses groupes, ou on coupe ses groupes de 3 en 2 + 1. On le prouve à nouveau (300 000 nœuds) et on le mesure.

| Levée | Niveaux | Prouvés gagnables | Perdus | Inconnus | Gain par niveau | Avec une place de plus | Interaction |
|---|---|---|---|---|---|---|---|
| **Sans barrières** | 8 000 | 7 999 | 0 | 1 | **−0,015 à 0,000** | +0,15 à +0,16 | +0,004 à +0,017 |
| **Groupes séparés** | 8 000 | **8 000** | 0 | 0 | **+0,074 à +0,112** | +0,20 à +0,22 | **+0,024 à +0,035** |
| **Groupes de 3 en 2 + 1** (§4.8) | 3 669 | **3 669** | 0 | 0 | **+0,066 à +0,116** | +0,19 à +0,22 | **+0,027 à +0,043** |

(mesuré ; les fourchettes vont d'un quartier à l'autre)

- **Les barrières ne gênent pas le bot.** Les lever ne l'aide pas : une barrière ferme des coups, mais elle protège aussi des leurres (`gen::barred_decoys`). Je ne propose pas de relique qui lève les barrières. Un humain qui choisirait *quand* lever une barrière n'est pas mesuré (J11).
- **Séparer ou couper les groupes aide**, et la preuve a tenu partout. Gemini craignait qu'un groupe séparé après coup ne casse la preuve, un passager montant plus tôt dans un véhicule entamé (`gemini/v1_propositions.md`, §3). Ce n'est arrivé sur aucun des 11 669 niveaux. C'est un constat, pas une preuve : le code de run doit garder la re-preuve, et regénérer en cas d'échec (B2).
- **La synergie mesurée.** Sur un quartier de Gare entier, couper les groupes de 3 vaut +10,3 points de réussite de run, une place de plus +7,8, et **les deux ensemble +21,6**, au lieu de 18,1 pour la somme (mesuré + calcul, §4.8). Les groupes et une place pleine bloquent ensemble ; lever l'un rend l'autre plus utile. C'est V5 en réussite de run. C'est aussi une marge qui s'empile : d'où « une seule marge à la fois » (§5.4).

### 4.5 Le Deuxième souffle vaut un klaxon

| Le pardon d'une défaite | Gain de réussite de run |
|---|---|
| pour toute la run (le plan, §5.14) | **+16,6 pts** |
| dans le 1ᵉʳ quartier | +9,7 |
| dans le 2ᵉ quartier | +11,9 |
| dans le 3ᵉ quartier | +9,2 |

(mesuré + calcul, quartiers du plan, décors tirés au hasard ; +16,0 et +8,7 à +11,4 dans la configuration recommandée)

Le Deuxième souffle du plan, tiré dans la run, est le 4ᵉ klaxon que la question 16 écarte au Dépôt (+16,7, `../meta/mesures.md`, §6). Le modèle le confirme : la politique prudente le prend **97 %** du temps où il est proposé. Limité au quartier où on le prend, il vaut à peu près une Place de dépannage.

### 4.6 Ce que paient les reliques de ligne (V4)

Les tickets se comptent sur les niveaux livrés. Une relique qui paie un bus parti plein paie autant de fois qu'il y a de bus, puisque tout part à la victoire. **C'est une borne haute** : avec une condition de jeu (§5.2), la relique ne paie qu'une partie de ces événements.

| Relique, plafonnée à 5 tickets par niveau | Dans son quartier | Autres quartiers, en moyenne | V4 |
|---|---|---|---|
| Gros porteurs : 1 par bus | 4,8 (Écoles) | 2,2 | **× 2,2** |
| Voyage en famille : 1 par groupe | 5,0 (Gare) | 1,5 | **× 3,3** |
| Ouvreur : 4 par barrière | 4,0 (Stade) | 1,2 | **× 3,3** |
| Navette du personnel : 3 par garage | 4,9 (Zone) | 0 | **seulement là** |
| Jour de marché : 1 par couleur, niveaux à 7 couleurs | 5,0 (Marché) | 0 | **seulement là** |
| Rotation | – | – | ne paie que dans la Vieille ville, par sa règle |

(mesuré, configuration recommandée, tickets par niveau ; `outils/resultats_mesures_gz.txt`)

- **Avec les garages de la rampe partout**, la Navette ne valait que 1,4 fois plus en Zone (mesuré, quartiers du plan) ; dans le modèle, elle devenait le choix évident, prise 97 à 100 % du temps où elle était proposée. D'où les garages réservés à la Zone.
- **Gros porteurs à 2 tickets par bus**, comme dans la première version du plan, plafonnerait aux Écoles et ailleurs : V4 tomberait à 1,5. D'où 1 ticket.

### 4.7 Les quartiers « purs »

Une deuxième mesure (200 runs, niveaux de base seuls) donne à chaque quartier **sa seule mécanique** : les garages ne restent qu'en Zone ; la Gare n'a que ses groupes, le Stade que sa barrière ; les Écoles, le Marché et la Vieille ville n'en ont aucune.

- La Navette ne paie plus qu'en Zone, et les quartiers se distinguent mieux : la distance entre les deux plus proches, sur ce que le joueur voit, passe de 0,19 à 0,28 sur une échelle de 0 à 1 (mesuré ; échelle dans `outils/analyse_variete.py`).
- La difficulté va de 45,4 % (Gare) à 59,3 % (Vieille ville) pour une run d'un seul quartier ; de 45,1 % à 59,6 % selon le décor (mesuré + calcul).
- **Le prix** : un décor « Écoles, Marché, Vieille ville » n'aurait aucune mécanique de la campagne, et la Zone n'aurait ni groupe ni barrière. Plusieurs paires de reliques ne pourraient jamais se lier (J5).

Je ne la retiens pas. Elle a montré que l'effet sur les garages suffit.

### 4.8 La configuration recommandée : les garages réservés à la Zone

160 runs ; toutes les variantes, sauf la levée des barrières (`outils/resultats_mesures_gz.txt`).

- **Ce qu'on voit.** Les Écoles ont 7,8 bus par niveau (2,7 au témoin), la Gare 11 groupes (4,2), la Zone 1,9 garage et 7,5 voitures de garage, avec 4,9 groupes et 0,4 barrière. Ailleurs, plus de garage. La distance entre les deux quartiers les plus proches est de 0,28, comme pour les quartiers purs.
- **La difficulté.** Pour une run d'un seul quartier : 54,0 % au témoin (la rampe sans garages), de 45,7 % (Gare) à 59,7 % (Vieille ville). Selon le décor : de **43,5 %** (Marché, Gare, Zone) à **60,6 %** (Écoles, Vieille ville, Stade), écart type 3,5 points (mesuré + calcul). Le décalage de bande reste nécessaire.
- **Une place de plus** : +7,8 points sur un quartier de Gare, +16,0 au Stade (mesuré + calcul).
- **Couper les groupes de 3** : 3 669 niveaux sur 3 669 prouvés gagnables ; +10,3 points sur un quartier de Gare ; +21,6 avec une place de plus (§4.4).
- **Les paires qui peuvent se lier.** La liaison (§5.1) demande un départ qui fasse payer les deux reliques. Il faut d'abord un niveau où les deux mécaniques sont là, puis un départ qui remplisse les deux règles :

  | Paire | Niveaux d'une Tournée où les deux mécaniques sont là | Où | Un même départ peut-il payer les deux ? |
  |---|---|---|---|
  | Gros porteurs et Voyage en famille | 38 % | surtout la Gare | oui : un bus qui emporte deux groupes |
  | Gros porteurs et Ouvreur | 38 % | surtout le Stade | oui : un bus qui lève une barrière |
  | Gros porteurs et Jour de marché | 13 % | le Marché | oui : le premier bus d'une couleur |
  | Navette et Voyage en famille ; Navette et Ouvreur | 6 % chacune | la Zone | oui : la dernière voiture d'un garage, avec deux groupes, ou qui lève la barrière |
  | Jour de marché et Voyage en famille | 6 % | le Marché | oui |
  | Jour de marché et Ouvreur | 6 % | le Marché | oui, si la barrière se lève au premier départ de sa couleur |
  | Gros porteurs et Navette | 15 % | la Zone | **non** : un bus n'est jamais une voiture de garage |
  | Voyage en famille et Ouvreur ; Navette et Jour de marché | **0 %** | jamais | **non** |

  (mesuré + calcul pour la présence, `outils/resultats_paires.txt` ; les règles pour le même départ) **7 paires sur 10** peuvent se lier. Rotation se lie dans la Vieille ville, avec toute relique dont la mécanique y passe.

---

## 5. La proposition : une ligne par quartier

### 5.1 Le principe en six règles

1. **Chaque quartier a sa ligne.** Une ligne, ce sont deux reliques : une **relique de gain** et un **outil**.
2. **Une relique de gain paie un geste, pas le plateau.** Elle paie un événement propre à son quartier (un bus, deux groupes, une barrière, un garage, une couleur) sous **une condition de jeu** : en cascade, avant la mi-file, à plusieurs dans un véhicule. Une relique de ligne paie au plus 5 tickets par niveau, une relique commune au plus 3.
3. **Le sac suit le décor.** Il contient les **5 reliques communes** (Sobriété, Covoiturage, et les trois marges) et **les lignes des trois quartiers** : 11 reliques à chaque run. Le décor annoncé à l'accueil dit donc ce qu'on pourra construire.
4. **Une relique de ligne n'est proposée que pendant son quartier ou celui d'avant** (J16). Une relique des Écoles ne sort pas après les Écoles, ni au premier niveau si les Écoles sont le troisième quartier.
5. **La liaison**, une règle et une ligne de texte : **un départ qui fait payer deux reliques de ligne rapporte 2 tickets de plus**, 6 au plus par niveau. Un bus qui part en cascade et lève une barrière avant la mi-file, avec Gros porteurs et l'Ouvreur ; un bus qui emporte deux groupes, avec Gros porteurs et Voyage en famille. Elle ne joue qu'entre reliques de ligne : ouverte aux communes, Covoiturage, qui croise tous les départs en cascade, devenait le partenaire universel (pris 87 à 97 % du temps où il était proposé, modèle). Je l'appelle « liaison » pour ne pas la confondre avec le panneau d'affluence Correspondances (§5.15 du plan).
6. **Les garages sont réservés à la Zone d'activités**, qui garde les groupes et la barrière de la rampe, et chaque quartier a un décalage de bande (§4.2, §4.8).

### 5.2 Les lignes

| Quartier | Relique de gain : ce qu'elle paie, sous quelle condition | Outil | L'outil, pour la preuve |
|---|---|---|---|
| **Écoles** | **Gros porteurs** : un bus qui part plein **dans une cascade** rapporte 1 ticket | **Grue à bus** : au début de chaque niveau des Écoles, une Grue offerte, qui ne soulève qu'un bus ; elle disparaît à la fin du niveau | (b). L'état après la Grue est à vérifier à l'étape 0 (plan, §4.2). |
| **Gare** | **Voyage en famille** : un véhicule qui part avec **deux groupes ou plus** à bord rapporte 2 tickets | **Billets de groupe** : dans le quartier en cours ou le suivant, les groupes de 3 voyagent en 2 + 1. C'est une marge (§5.4). | Une levée partielle : le niveau est prouvé à nouveau (3 669 sur 3 669, §4.8). |
| **Stade** | **Ouvreur** : lever une barrière **avant que la moitié de la file soit montée** rapporte 4 tickets | **Supporters** : lever une barrière recharge 1 Annuler, une fois par quartier ; 3 Annuler au plus en réserve | (b), comme le Klaxon d'or (T4). |
| **Zone d'activités** | **Navette du personnel** : la dernière voiture d'un garage, si elle part **avant la mi-file**, rapporte 3 tickets | **Plan du gardien** : chaque garage montre ses trois prochaines voitures, au lieu d'une | Une information. Aujourd'hui, un garage ne montre que la couleur de sa prochaine voiture (`src/play.rs:1862`). |
| **Marché** | **Jour de marché** : dans un niveau à 7 couleurs, le premier départ de chaque couleur, **avant la mi-file**, rapporte 1 ticket | **Double aimant** : au début de chaque niveau du Marché, un Aimant offert, qui fait monter deux couleurs ; il disparaît à la fin du niveau | (b) : deux Aimants de suite, un état que le modèle représente (`queue_order`). |
| **Vieille ville** | **Rotation** : dans la Vieille ville, un véhicule reparti au plus 2 coups après s'être garé rapporte 1 ticket | **Plan de quartier** : une sonde offerte au début de chaque niveau de la Vieille ville | Une information (la sonde du kiosque, §5.7 du plan). |

- **Pourquoi des conditions de jeu.** À la victoire, tout part : une relique qui paie chaque bus compte le plateau, et ne demande aucun coup (J17). Avec une condition, il faut préparer la cascade du bus, servir la couleur de la barrière tôt, vider un garage avant la mi-file. **La « mi-file »** est un repère visible : la moitié des passagers sont montés.
- **Pourquoi les outils donnent leur bonus.** Une Grue à bus ou un Double aimant qui ne feraient que modifier un bonus seraient morts sans ce bonus en réserve (J7). Offerts niveau par niveau, dans leur quartier, ils servent toujours, et ne s'accumulent pas.
- **Pourquoi pas de levée des barrières** : elle n'aide pas (§4.4). **Pourquoi Supporters** : il paie le geste propre au Stade par une charge de bonus, au même rythme que les pièces du Dépôt.
- **Pourquoi Rotation passe à la Vieille ville.** La Vieille ville était sans ligne : une run sur deux avait un sac plus petit (J7, J8). Et Rotation, commune, faisait de « sobre » la ligne principale d'une run gagnée sur deux (V3, modèle de la première version). Son lien avec les grilles étroites n'est pas mesuré : il est posé par la règle [estimation : à mesurer à l'étape 3].

### 5.3 Les reliques communes

- **Le style** : **Sobriété** (les Sobres) et **Covoiturage** (les Convois). La **prime de convoi** reste une règle de base.
- **Les marges** : **Place de dépannage**, **Annulation offerte**, **Deuxième souffle**.
- Le catalogue complet : **17 reliques** (6 lignes de 2, et 5 communes). Le sac d'une run en garde **11**.

### 5.4 Les marges : une à la fois, avec leur durée

| Marge | Durée | Valeur mesurée |
|---|---|---|
| **Place de dépannage** | une place cadenassée s'ouvre pour le quartier en cours ou le suivant | +7,8 (Gare) à +16,0 (Stade) points sur un quartier (mesuré + calcul) |
| **Annulation offerte** | la première annulation de chaque niveau ne prend pas de charge, toute la run | non mesurable : les bots n'annulent pas |
| **Deuxième souffle** | une défaite pardonnée, une fois, **dans le quartier où on le prend** | +8,7 à +11,4 (mesuré + calcul) |
| **Billets de groupe** | les groupes de 3 en 2 + 1, dans le quartier en cours ou le suivant | +10,3 sur un quartier de Gare (mesuré + calcul) |

- **Une seule marge active à la fois**, Billets de groupe compris : avec une place de plus sur la Gare, il dépasse la somme des deux (+21,6 contre +18,1, §4.4).
- **Les autres outils ne sont pas des marges.** La Grue à bus et le Double aimant donnent un bonus d'un niveau, dans leur quartier ; Supporters recharge un Annuler par quartier ; le Plan du gardien et le Plan de quartier ne sont que des informations. Ils restent bornés par leur quartier (J13).
- **Ce que ça coûte en réussite** : avec la politique prudente, 61,7 % au lieu de 64,5 % quand Billets de groupe est hors du compte des marges (modèle). La bande se règle de toute façon tirage compris (§7.5 du plan).

### 5.5 Les archétypes et les synergies

**Un archétype, c'est une ligne et une école.** Les lignes viennent du décor, l'école du style du joueur : « les bus en cascade » (Écoles et Convois), « les groupes au par » (Gare et Sobres), « les garages vidés tôt » (Zone, Plan du gardien)… Six lignes et deux écoles. Le décor en ouvre trois par run.

**Les synergies réelles** (V5) :

| Paire | Ce qui se passe | Mesuré ou modélisé |
|---|---|---|
| Billets de groupe et une place de plus, en Gare | +21,6 au lieu de +18,1 | **mesuré + calcul** ; c'est pourquoi la règle les sépare |
| Gros porteurs et Voyage en famille | un bus qui part en cascade avec deux groupes à bord : liaison | possible sur 38 % des niveaux (mesuré + calcul) ; le gain, modèle |
| Gros porteurs et l'Ouvreur | un bus en cascade qui lève une barrière avant la mi-file | 38 % des niveaux ; modèle |
| La Navette et l'Ouvreur, ou Voyage en famille | dans la Zone, la dernière voiture d'un garage qui part tôt en levant la barrière, ou avec deux groupes à bord | 6 % des niveaux ; modèle |
| Jour de marché et Gros porteurs | au Marché, la première couleur partie en bus, en cascade | 13 % des niveaux ; modèle |
| Grue à bus et Gros porteurs | sortir le bus enfoui pour le faire partir en cascade | [estimation] |
| Plan du gardien et la Navette | ordonner les sorties de garage trois voitures à l'avance | [estimation] |
| Double aimant et Jour de marché | un Aimant fait partir deux couleurs avant la mi-file | [estimation] |
| Supporters et la Feuille de route (Dépôt) | deux recharges d'Annuler, plafonnées à 3 | [estimation] |
| La Mascotte et le décor | une relique de ligne de départ, au choix entre deux tirées parmi les quartiers de la run | règle |

**Les anti-synergies à éviter** :
- **une marge qui s'empile** sur un même quartier : une à la fois (§5.4) ;
- **un partenaire universel** : la liaison réservée aux lignes (§5.1) ;
- **une relique qui paie partout** : V4 ≥ 2, les garages réservés à la Zone (§4.6) ;
- **une ligne qui s'annule** : la première version faisait disparaître les groupes que Voyage en famille paie ; Billets de groupe les garde, et en fait plus (J6) ;
- **une relique morte dans le temps** : l'horaire des offres (§5.1, règle 4).

### 5.6 Deux Tournées qui se suivent

Une illustration, pas une mesure. Même joueur, même car (Dépanneuse et Feuille de route), deux runs d'affilée.

| | **Mardi soir** | **Mercredi midi** |
|---|---|---|
| **Le décor** | Écoles, Gare, Stade. Heure de pointe : « deux couleurs en groupes ». | Marché, Zone d'activités, Vieille ville. Heure de pointe : « 4 places ouvertes ». |
| **Ce qu'on voit** | Des bus partout au 1ᵉʳ quartier ; des voyageurs par deux et par trois ; une barrière par niveau à la fin. | Sept couleurs et des voitures en nombre ; deux garages qui crachent ; puis des grilles serrées. |
| **La Mascotte** | Gros porteurs, choisi contre Voyage en famille. | Jour de marché, choisi contre le Plan de quartier. |
| **Ce qu'il prend** | Grue à bus au niveau 1 ; Voyage en famille avant la Gare : un bus qui part en cascade avec deux groupes déclenche la liaison. L'Ouvreur pour le Stade. Annulation offerte comme marge. | Double aimant au niveau 1 : un Aimant offert à chaque niveau du Marché. Plan du gardien et la Navette avant la Zone. Rotation et le Plan de quartier pour la Vieille ville. |
| **Ce qu'il fait** | Il prend les rues riches en bus, garde ses bus pour une cascade, sert tôt la couleur de la barrière, garde sa + Place pour l'heure de pointe. | Il fait partir chaque couleur avant la mi-file, lit les garages trois voitures à l'avance, fait repartir vite ses voitures dans les ruelles. |
| **Sa main à la fin** | Gros porteurs, Grue à bus, Voyage en famille, Ouvreur, Annulation offerte. | Jour de marché, Double aimant, Plan du gardien, Navette du personnel, Rotation, Plan de quartier. |

Aucune relique commune : la distance de main vaut 1. Avec le catalogue du plan, les deux mains auraient eu au moins Gros porteurs, Covoiturage et Sobriété en commun.

---

## 6. Ce que le modèle en dit

### 6.1 Le plan et la proposition

2 000 Tournées par catalogue et par politique, sur les niveaux mesurés de la configuration recommandée (§4.8 ; `outils/resultats_modele_v2.txt`).

| Catalogue | Politique | Réussite | Reliques tenues | V1 | V1 sous 0,25 | V1d | V1j | V2 | V3 | V6 : la plus prise quand proposée |
|---|---|---|---|---|---|---|---|---|---|---|
| **Le plan** | glouton | 51,9 % | 3,8 | 0,09 | 64 % | 0,09 | – | 100 % | 1,7 | Gros porteurs 95 % |
| | **mixte** | 67,7 % | 5,0 | **0,12** | 65 % | **0,12** | 0,35 | **100 %** | 1,6 | Gros porteurs 88 % |
| | **prudent** | 66,5 % | 3,0 | **0,48** | 20 % | **0,48** | 0,46 | **55 %** | 1,4 | Deuxième souffle 97 % |
| | hasard | 59,6 % | 4,9 | 0,24 | 34 % | 0,24 | 0,66 | 100 % | 2,0 | Rotation 41 % |
| **La proposition** | glouton | 52,5 % | 3,6 | 0,58 | 4 % | 0,37 | – | 5 % | 5,3 | Covoiturage 97 % |
| | **mixte** | 62,9 % | 5,3 | **0,63** | 3 % | **0,48** | 0,71 | **5 %** | 6,2 | Covoiturage 90 % |
| | **prudent** | 61,7 % | 2,9 | **0,81** | 1 % | **0,74** | 0,78 | **8 %** | 7,0 | Deuxième souffle 82 % |
| | hasard | 57,5 % | 5,9 | 0,67 | 1 % | 0,52 | 0,81 | 5 % | 6,2 | Voyage en famille 42 % |

(modèle, sur des niveaux mesurés ; « – » : le glouton ne prend aucun outil ni marge)

- **V1, V1d, V1j et V2 passent** pour les deux politiques visées. Le plan échoue sur V1, V1d, V1j et V2 pour la mixte, et sur V1 et V2 pour la prudente.
- **À décor égal, le choix compte** (J1). Deux runs qui tirent les mêmes quartiers finissent à 0,48 l'une de l'autre pour la mixte ; avec le plan, à 0,12. La proposition ne fait pas que recopier le décor.
- **V6 n'est tenu ni par le plan ni par la proposition.** Avec deux reliques par offre, la plus forte du moment gagne presque toujours. En baissant le plafond des communes à 2 puis à 1 ticket, la dominance passe de Covoiturage à Voyage en famille (91 à 93 %), sans changer la variété (modèle). C'est la tension que relève Gemini entre V4 et V6 (J3) : une relique qui vaut trois fois plus dans son quartier gagne son offre. Elle se règle sur des tickets mesurés, pas estimés, et peut-être en composant les offres (deux reliques de lignes différentes, de valeur proche).
- **La réussite baisse un peu** (62,9 % au lieu de 67,7 % pour la mixte) : le Deuxième souffle limité et la marge unique. La bande se règle de toute façon tirage compris.

### 6.2 Les autres versions essayées

| Version (politique mixte) | V1 | V1d | V2 | V6 | Ce qu'elle montre |
|---|---|---|---|---|---|
| La proposition, **sans l'horaire des offres** | 0,65 | 0,47 | 6 % | Covoiturage 91 % | L'horaire (règle 4) ne coûte rien en variété, et retire les reliques mortes. |
| La proposition, **dans un sac unique, sans horaire** (l'option b de la question 22) | 0,62 | 0,58 | 9 % | Covoiturage 91 % | Elle passe aussi, avec plus de variété à décor égal : les offres y sont plus au hasard. Mais une relique sort hors de son quartier, souvent morte. |
| La proposition, **Billets de groupe hors du compte des marges** | 0,62 | 0,47 | 6 % | Covoiturage 89 % | La même variété ; la réussite monte de 62,9 % à 65,9 %. |
| **La première version** (`f668d69`), sur les quartiers du plan | 0,55 | – | 10 % | Gros porteurs 85 % | Sans conditions de jeu ni horaire ; le modèle de l'époque (`outils/resultats_modele.txt`). |
| La première version, **avec les garages de la rampe partout** | 0,54 | – | 8 % | Navette 97 % | La Navette devient le choix évident (§4.6). |

### 6.3 La sensibilité aux estimations

| Réglage (politique mixte) | V1 | V1d | V1j | V2 |
|---|---|---|---|---|
| Référence : la moitié des événements remplissent leur condition ; un point de réussite vaut 2 tickets | 0,63 | 0,48 | 0,71 | 5 % |
| 30 % des événements remplissent leur condition | 0,62 | 0,50 | 0,67 | 8 % |
| 80 % | 0,62 | 0,45 | 0,70 | 6 % |
| Un point de réussite vaut 1 ticket | 0,58 | 0,43 | 0,68 | 7 % |
| Un point de réussite vaut 4 tickets | 0,67 | 0,51 | 0,79 | 7 % |
| Le plan, dans les mêmes réglages | 0,12 à 0,16 | 0,12 à 0,16 | 0,35 à 0,48 | 100 % |

(modèle, 1 000 Tournées par réglage, `outils/resultats_modele_v2.txt`) **La conclusion ne dépend pas de ces estimations.**

### 6.4 Les limites du modèle

- **Les bots ne choisissent rien.** Les politiques sont des règles simples ; un humain lit le décor et planifie.
- **Les conditions de jeu sont estimées.** Le modèle suppose qu'une même part des événements les remplit pour toutes les lignes. Les compter sur les parties des bots demande le journal des coups (B10).
- **Les tickets ne servent à rien dans le modèle** (J12). Le kiosque est réduit à une relique parmi deux ; les prix, la courbe des tickets et le puits de fin de run ne sont pas joués. La valeur d'un point de réussite en tickets est un réglage, que la sensibilité fait varier de 1 à 4.
- **Les outils sont comptés pour un humain** [estimation : 1 à 2 points de réussite dans leur quartier] ; pour les bots, ils ne valent rien.
- **La Mascotte n'est pas jouée** : son choix entre deux reliques de ligne tirées n'est pas dans le modèle.
- **La liaison** se calcule par niveau : pour deux reliques tenues, le nombre de départs qui font payer les deux est estimé par le produit de leurs parts, sur les véhicules du niveau livré ; 2 tickets chacun, 6 au plus par niveau.

---

## 7. Ce qui avance dans les étapes

### 7.1 La règle : la variété arrive avec la méta, et l'étape 3 la tient entière

- Le compteur des « 15 runs » démarre à l'étape 2, avec le Dépôt et les kilomètres. Guillaume y joue ses 10 Tournées de test.
- Le plan dit qu'on peut **s'arrêter après l'étape 3** : elle donne « déjà une Tournée complète » (§8 du plan). La variété doit donc y être entière, et se mesurer dès l'étape 3. Elle ne peut pas attendre l'étape 4b.

### 7.2 Le catalogue, étape par étape

| Étape | Le décor (tiré) | La main : ce qui change la façon de jouer | La main : ce qui rapporte | Le sac d'une run |
|---|---|---|---|---|
| **1** | – | 4 cartes : Place de secours, Une couleur de moins, Un point de patience, Rue chargée | – | 3 cartes parmi 4 |
| **2** | **6 quartiers, 3 par run** (question 21) | la réserve (3ᵉ bonus parmi Aimant, Mélanger, Grue) ; 2 marges (Annulation offerte, Deuxième souffle) ; sonde, ticket de reprise ; 5 pièces du Dépôt ; le rodage | les tickets et leurs primes | 2 marges, le kiosque |
| **3** | + l'heure de pointe (environ 6 règles), 3 allures, le pari et 2 contrats | **+ 6 outils de ligne** et la Place de dépannage : **3 marges et 6 outils**, dont Billets de groupe, qui compte comme marge | **+ 6 reliques de ligne, 2 de style, la liaison** | **11 reliques sur 17** |
| **4a** | + 5 panneaux | + 2 pièces lourdes | les galons, le multiplicateur | idem |
| **4b** | + le quartier Arrêt de car (le banc est dans le mode infini depuis la v0.5.0) | + l'outil du banc ; 2 profils | + la relique du banc, 2 de style (*Place nette*, *Effet domino*, MB15), entrées par les missions | 13 à 15 reliques sur 21 |
| **7** | | | les cartes dorées par paire (MB17), si Guillaume veut des combinaisons nommées | |

- **Le banc dans la rampe** (v0.5.0, `docs/idees/banc.md`, §4). En Difficile, le mode infini met le banc un niveau sur trois à partir du niveau 31 : le 30 est un gros pic, et suivent le 34, le 37, le 40… La Tournée prend les niveaux 7 à 42 de cette rampe (§5.1 du plan). Les niveaux 32, 37 et 42 sont dans la zone du banc, mais seul le 37, le 7ᵉ niveau de la Tournée, en a un. **Décidé le 02/12/2026 : pas de banc dans la Tournée tant que le quartier Arrêt de car n'existe pas** (§5.17 du plan). Avant l'étape 4b, une Tournée n'a donc aucun niveau à banc ; ce quartier en fera un décor. Les mesures de cette étude (v0.3.2) n'ont pas de banc.
- **Ce que le décor offre à lui seul, à l'étape 3** : 120 décors ordonnés (calcul : 6 × 5 × 4) et environ 6 règles d'heure de pointe, soit environ 720 départs annoncés. Deux runs de suite tombent sur les mêmes trois quartiers une fois sur 20 (calcul).
- **Le « sens interdit »**, qui bannit une relique du tirage (`../meta/proposition.md`, §10, ligne 21), devait venir quand le catalogue dépasse 18 reliques (K15). Le catalogue y arrive à l'étape 4b (21 reliques). Mais le sac d'une run, qui suit le décor, reste à 13 ou 15 : la dilution que le sens interdit combat n'arrive pas. Il reste à l'étape 7, sans urgence.

### 7.3 Ce qui avance

Tout est décidé (questions 21 à 23 et 25, le 30/11/2026).

| Élément | Aujourd'hui | Proposé | Pourquoi | Coût |
|---|---|---|---|---|
| Les six quartiers | étape 3 | **étape 2** (question 21) | Le décor est l'objet de jeu le moins cher : des paramètres, une icône, une ligne. Il change ce qu'on voit sans toucher au solveur. | S : des jeux de paramètres, la relecture du livré (B2), un décalage de bande par quartier, 12 clés de texte |
| Les lignes, le sac du décor, l'horaire des offres | 4 ou 5 reliques de gain, étape 3 | **6 lignes, étape 3** (question 22) | C'est ce qui fait suivre le décor à la main, et demander des coups. | S par relique (B12) ; 11 reliques nouvelles, 22 clés |
| La liaison | les correspondances, étape 7 | **étape 3**, une règle unique (question 23) | La synergie réelle, sans une carte par paire. | S : un compteur sur le journal de run ; 1 clé |
| La Mascotte (une pièce du Dépôt, T5) | une relique de gain de départ, parmi celles déjà rencontrées | **le choix entre deux reliques de ligne tirées parmi les quartiers de la run** (question 25) | Un profil léger dès l'étape 3, qui suit le décor sans laisser prendre toujours la même relique (J14). | rien de plus ; la pièce reste une des 8 |

### 7.4 Ce qui reste où il est

- **Les profils de départ restent à l'étape 4b** (Q18, décidée). Un profil change la valeur des objets ; avec les lignes, chaque profil serait « une ligne de départ ». Mais chacun demande sa calibration (moins de 5 points d'écart avec l'Omnibus). La Mascotte en tient lieu à l'étape 3 (question 25).
- **Les missions restent à l'étape 4b.** Elles ajoutent au tirage la ligne du banc et deux reliques de style : de 17 à 21 reliques. La variété se remesure avec elles.
- **La boîte à gants reste à l'étape 4b, et doit passer V1.** Elle pousse la run suivante vers la même relique : la distance de main baisse. Gemini fait la même remarque (`gemini/v1_propositions.md`, §6). Sa règle « pas deux fois de suite la même » limite l'effet ; on le mesure avec elle.

---

## 8. Ce que ça change au plan

Le plan est révisé le 30/11/2026 :
- **§1** : la réponse à la condition de Guillaume, et les trois questions à décider (21, 22, 23).
- **§5.12** : les quartiers, les garages réservés à la Zone, le décalage de bande par quartier, les mesures du §4.
- **§5.13** : les reliques de ligne et de style, leurs conditions de jeu, le sac du décor, l'horaire des offres, la liaison, les plafonds.
- **§5.14** : une marge à la fois, Billets de groupe compris, avec la durée de chacune ; le Deuxième souffle limité à un quartier.
- **§7** : les quartiers à l'étape 2 si Guillaume le veut ; à l'étape 3, les lignes, la liaison et les critères de variété des bots ; la Mascotte, si Guillaume le veut ; à l'étape 4b, la boîte à gants mesurée ; à l'étape 7, les cartes dorées.
- **§8** : le risque « les runs se ressemblent ».
- **§9.3** : les questions 21 à 25.
- **§10** : les verdicts de C8 et C15.

`../meta/proposition.md` renvoie ici (§1 et question 2 du §9). Le Dépôt, le car, l'affluence et le reste de la méta ne changent pas, sauf la règle de la Mascotte (question 25, décidée).

---

## 9. Les risques et leurs parades

| Risque | Ce qui arriverait | Parade | Où |
|---|---|---|---|
| **Une relique de ligne paie partout.** | Elle devient le choix évident. | V4 ≥ 2, compté sur les niveaux livrés avant d'écrire la relique ; les garages réservés à la Zone. | §4.6, étape 3 |
| **Une relique gagne toujours son offre** (V6). | Le choix est creux quand elle sort. | Régler les prix sur les tickets mesurés (B10) ; composer les offres de reliques de valeur proche. | §6.1, étape 3 |
| **Les marges s'empilent.** | Une run qui tire Place de dépannage et Billets de groupe pour la Gare s'achète un quartier. | Une marge à la fois, avec sa durée écrite ; la bande réglée avec le tirage. | §5.4, étape 3 |
| **Le décor change la difficulté.** | Une run « Marché, Gare, Zone » est plus dure de 17 points qu'une run « Écoles, Vieille ville, Stade ». | Un décalage de bande par quartier, mesuré ; chaque quartier à ± 5 points du témoin. | §4.8, étape 2 ou 3 |
| **Les conditions de jeu se lisent mal.** | « Avant la mi-file » ou « en cascade » restent obscurs en portrait. | Un repère de mi-file sur la file ; l'étiquette « +1 Gros porteurs » au gain ; « Liaison +2 » quand deux reliques paient le même départ. | étape 3 |
| **Les textes.** | 11 reliques, une règle et 6 quartiers : environ 35 clés, 210 lignes en six langues. | Une ligne par règle, le lexique du jeu (rue, bus, groupe, barrière, garage, couleur, cascade, mi-file). Moitié moins que les 30 objets de Gemini. | toutes |
| **La Tournée du jour.** | Une relique qui toucherait la génération donnerait des niveaux différents selon les choix. | Aucune relique ne touche la génération : les outils agissent après elle, et le sac suit le décor du jour, fixé par la date. Le décalage de bande dépend du quartier, pas des choix. | étape 5 |
| **Les bots ne jouent pas les outils.** | La Grue à bus, le Double aimant, Supporters, les deux Plans n'ont pas de valeur mesurée. | Les lire sur les Tournées de Guillaume ; ils sont bornés à leur quartier. | étape 3 |
| **Une levée casse la preuve.** | Un niveau aux groupes coupés deviendrait perdu. | Toujours prouver à nouveau, et regénérer en cas d'échec (B2) ; aucun cas sur 11 669. | étape 3 |
| **L'économie des tickets** (J18). | Trop de tickets en fin de run, pas assez au premier kiosque pour qui prend des outils. | Régler la courbe des tickets et les prix à l'étape 3, sur les parties comptées ; garder un usage aux tickets jusqu'à l'heure de pointe. | étape 3 |
| **La boîte à gants refait la même run.** | La distance de main baisse. | Pas deux fois la même relique ; V1 mesurée avec elle. | étape 4b |
| **Deux « correspondances ».** | Le panneau d'affluence et la règle de synergie se confondent. | La règle s'appelle « liaison ». | étape 3 |

---

## 10. Les relectures de Gemini

### 10.1 L'appel 1 : ses propositions, et ce que j'en garde

Gemini a reçu le catalogue et les contraintes du jeu, rien d'autre (`gemini/v1_propositions.md`).

| Sa proposition | Verdict | Raison |
|---|---|---|
| Cinq mesures : archétypes, distance visuelle, divergence tactique, super-additivité, pivot | **En partie** | La distance et la super-additivité deviennent V1 et V5. La divergence tactique demande des bots spécialisés qui n'existent pas. Le pivot est couvert par V4 et V1d. |
| Les **Itinéraires**, objets (a) qui orientent les rues suivantes, un actif à la fois | **Écartés** | Le générateur recale : ils changent l'aspect sans aider. Et ils font dépendre les rues des choix, contre la Tournée du jour. Le sac du décor fait le même travail sans toucher à la génération. |
| **Badge de péage** (une barrière demande un départ de moins), **Clé de barrière** | **Écartés** | Lever les barrières n'aide pas le bot (§4.4). |
| **Billet individuel** (des groupes séparés), avec sa mise en garde sur la preuve | **Retenu**, en Billets de groupe (2 + 1) | Sa crainte ne s'est pas vérifiée sur 11 669 niveaux ; la re-preuve reste dans le code. |
| **Rétroviseur de dépôt** (voir tout le garage) | **Retenu**, en Plan du gardien | Le nom est pris par T17. |
| **Double électroaimant**, **Grue poids lourd** | **Retenus**, en Double aimant et Grue à bus | Offerts dans leur quartier, après sa critique (J7). |
| **Plan de ville** (3 rues et leur par avant de choisir) | **Écarté** | Il faut générer les rues pour connaître leur par : pas de fil en WASM, plusieurs dixièmes de seconde sur téléphone (§5.10 du plan). |
| **Banc pliable** (un banc sur chaque rue) | **Plus tard** | C'est la relique « banc partout » du plan (§5.17), à mesurer comme +1 place. |
| **Balance de pari**, **Stationnement alterné**, **Sonde embarquée**, **Bourse de fret**, **Peinture fraîche**, **Rétro-compteur**, **Borne horodateur**, **Chronotachygraphe**, **Prime de terminus**, **Mégaphone de quai**, **Réservoir auxiliaire** | **Écartés pour l'étape 3** | Ils ne tiennent pas au décor (V4) ou ajoutent de la marge partout. Certains peuvent entrer par les missions (étape 4b). La Sonde embarquée revient, bornée, dans le Plan de quartier. |
| 30 à 34 objets pour la sortie | **Écarté** | 17 reliques suffisent si la valeur dépend du décor (§2.4) ; le coût en textes double. |
| 5 profils, dont 2 dès la run 1 | **Écarté** | Q18 est décidée ; la Mascotte en tient lieu (question 25). |
| Correspondances conçues dès la création des objets, avec un badge d'école | **Retenu**, sous la forme de la liaison | |
| La boîte à gants fait baisser la variété | **Retenu** | V1 mesurée avec elle à l'étape 4b. |
| 1 Itinéraire, 1 Marge et 3 reliques visibles au plus | **En partie** | Une marge à la fois, oui. Pas d'emplacements limités pour les autres : le sac du décor et l'horaire des offres bornent déjà la main. |
| Repères de catalogue (*Balatro* 150 Jokers, *Slay the Spire* environ 70 cartes par personnage…) | **Non utilisés** | Gemini dit lui-même que plusieurs chiffres sont incertains ; aucun choix n'en dépend. |

### 10.2 L'appel 2 : sa critique de la première version, et ce qui a changé

Gemini a relu la version commitée dans `f668d69` (`gemini/v2_critique.md`, points J1 à J18). Sa critique est dure et souvent juste : elle a changé la proposition. J'ai jugé chaque point sur les mesures et sur le modèle.

| Point | Ce qu'il dit | Verdict | Ce qui change |
|---|---|---|---|
| **J1** | V1 et V2 sont achetées par le tirage du décor : un automate qui recevrait les lignes de ses quartiers ferait aussi bien. | **Juste** | Une mesure de plus : **V1d**, à décor égal (§2.3). La proposition y passe (0,48), le plan non (0,12). |
| **J2** | V1 mêle les objets de jeu et les compteurs de tickets. | **Juste** | **V1j**, sur les outils et les marges (§2.3). |
| **J3** | V3 est un artefact de la taille de la main ; V6 est en tension avec V4. | **Juste en partie** | V3 reste, avec sa limite écrite. La tension V4–V6 est réelle, et dite (§6.1). |
| **J4** | V4 ne mesure pas la valeur au moment de l'offre. | **Juste** | L'horaire des offres (J16) ; V4 reste une mesure du décor. |
| **J5** | La liaison est impossible pour plusieurs paires, dont les deux exemples du texte. | **Juste** | La Zone garde les groupes et la barrière de la rampe : 7 paires sur 10 peuvent payer un même départ (§4.8). Les exemples faux sont retirés, et la Navette paie un départ : celui de la dernière voiture d'un garage. |
| **J6** | La ligne de la Gare s'annule ; « le quartier suivant » tombe mal. | **Juste** | **Billets de groupe** (3 en 2 + 1) : les groupes restent, plus nombreux ; quartier en cours ou suivant. Mesuré (§4.8). |
| **J7** | Gros porteurs domine ; la Grue à bus meurt ; l'Ouvreur est faible ; le Double aimant est mort sans Aimant ; la Vieille ville laisse un trou. | **Juste** | Les outils donnent leur bonus dans leur quartier ; l'Ouvreur passe à 4 ; Gros porteurs à 1 ticket par bus en cascade ; **la Vieille ville a une ligne**. |
| **J8** | Le sac du décor est trop étroit. | **Juste en partie** | Le sac compte toujours 11 reliques. Pas de reliques transversales : celles qui paient partout deviennent le choix évident (§6.1). Les missions de l'étape 4b l'élargissent. |
| **J9** | Une règle de tickets reste comptable ; il faut des synergies d'effet. | **Retenu par une autre voie** | Les conditions de jeu (J17) : une liaison demande de faire coïncider deux conditions sur un même départ. Un effet de bonus au bout de trois liaisons reste une option (question 23). |
| **J10** | L'entre-deux « garages réservés à la Zone » n'est pas mesuré ; le calcul de la liaison n'est pas documenté. | **Juste** | **Mesuré** (§4.8) ; le modèle tourne sur ces niveaux. Le calcul est au §6.4. |
| **J11** | Double standard entre la levée des barrières et le Plan du gardien ; la dispersion dans la bande ; les essais non indépendants. | **Juste en partie** | Le Plan du gardien vaut 0 pour le bot par construction ; la levée des barrières a été mesurée sans effet, mais un humain qui choisit quand la lever ne l'est pas. Les déciles sont au §4.2. Une défaite fait rejouer **le même niveau** (Q3) ; les essais du bot sont indépendants, ceux d'un humain non (plan, §4.3). |
| **J12** | Dans le modèle, les tickets ne servent à rien. | **Juste** | Écrit comme limite (§6.4) ; la sensibilité fait varier la valeur d'un point en tickets. La courbe des tickets se règle à l'étape 3 (B10). |
| **J13** | Les durées des marges sont floues ; le Double aimant multiplie les Aimants. | **Juste** | Chaque durée est écrite (§5.4). Le Double aimant donne un seul Aimant par niveau du Marché. |
| **J14** | Q22 et Q23 « non en l'état » ; Q24 mal découpée ; la Mascotte au choix fera prendre toujours la même relique. | **Juste en partie** | Q22 et Q23 portent sur la version révisée. Q24 garde ses deux volets, qui se tiennent (un seul pardon, une seule marge). La Mascotte donne le choix entre deux reliques **tirées**. |
| **J15** | Il manque des questions : les garages, l'horaire des offres et la Vieille ville, la place des tickets. | **En partie** | Les garages réservés à la Zone valent quelle que soit l'étape (§5.1, règle 6) ; l'horaire et la ligne de la Vieille ville sont dans la question 22 ; les tickets, dans la question 23. |
| **J16** | Les cartes mortes dans le temps. | **Juste** | **Une relique de ligne n'est proposée que pendant son quartier ou celui d'avant.** |
| **J17** | Les reliques de ligne comptent le plateau livré ; elles ne changent aucun coup. | **Juste, et le plus important** | **Une condition de jeu** pour chaque relique de ligne. V4, compté sur le livré, devient une borne haute. |
| **J18** | L'économie des tickets. | **Juste** | Un risque de plus (§9), à régler à l'étape 3. |

---

## 11. Les questions fermées pour Guillaume

Elles prennent la suite des questions du plan : 21 à 25. Ma recommandation est en gras. **Les cinq questions ont été décidées par Guillaume le 30/11/2026 : (a) pour toutes.**

21. **Les quartiers, à quelle étape ?** — **Décidée le 30/11/2026 : (a).**
    - (a) **À l'étape 2, avec la méta : les six quartiers, les garages réservés à la Zone d'activités, un décalage de bande par quartier.**
    - (b) À l'étape 3, comme prévu.
    - (c) Dès l'étape 1, la Tournée nue.

    *Pourquoi (a)* : le compteur des 15 runs démarre à l'étape 2. Le décor ne coûte presque rien et change ce qu'on voit ; ses écarts de difficulté se corrigent par la bande (§4.2). (c) mêlerait deux réglages à l'étape 1 : la bande sur Guillaume et l'écart entre quartiers. Les garages réservés à la Zone valent dans les trois cas.
22. **Les reliques de l'étape 3 : des lignes, ou le catalogue de la première version du plan ?** — **Décidée le 30/11/2026 : (a).**
    - (a) **Six lignes de deux reliques, une par quartier, à condition de jeu, et cinq reliques communes ; le sac d'une run suit son décor ; une relique de ligne n'est proposée que pendant son quartier ou celui d'avant.**
    - (b) Les mêmes reliques, dans un sac unique pour toutes les runs.
    - (c) La première version du plan : 4 ou 5 reliques de gain en deux écoles, 3 marges.

    *Pourquoi (a)* : (a) et (b) passent V1, V1d et V2 pour la politique mixte (0,63, 0,48 et 5 % ; 0,62, 0,58 et 9 %) ; (c) non (0,12, 0,12 et 100 %, modèle). Je préfère (a) : le décor annoncé à l'accueil dit ce qu'on pourra construire, et l'horaire des offres retire les reliques mortes.
23. **Les correspondances de reliques, quand et sous quelle forme ?** — **Décidée le 30/11/2026 : (a).**
    - (a) **À l'étape 3, une règle unique, « la liaison » : un départ qui fait payer deux reliques de ligne rapporte 2 tickets de plus, 6 au plus par niveau.**
    - (b) À l'étape 7, des cartes dorées par paire (MB17), comme prévu.
    - (c) La liaison à l'étape 3, et en plus un effet : la 3ᵉ liaison d'une run rend une charge de bonus (J9).

    *Pourquoi (a)* : une ligne de texte au lieu de six à huit cartes ; 7 paires sur 10 peuvent se lier, et lesquelles dépend du décor. (c) rend la synergie plus visible, au prix d'une règle de plus.
24. **Les marges, avec les lignes ?** — **Décidée le 30/11/2026 : (a).**
    - (a) **Une marge à la fois, Billets de groupe compris, chacune avec sa durée ; le Deuxième souffle ne vaut que pour le quartier où on le prend.**
    - (b) Une marge générale, plus Billets de groupe à côté.
    - (c) Le Deuxième souffle pour toute la run, comme dans la première version du plan.

    *Pourquoi (a)* : Billets de groupe et une place de plus se renforcent (+21,6 au lieu de +18,1, mesuré + calcul) ; (b) fait monter la réussite de 3 points sans plus de variété (modèle) ; (c) tire un 4ᵉ klaxon dans la run (+16,6, mesuré + calcul).
25. **Les profils de départ et la Mascotte** (Q18, décidée : les profils à l'étape 4b) — **Décidée le 30/11/2026 : (a).**
    - (a) **Les profils restent à l'étape 4b. À l'étape 3, la Mascotte (T5) donne le choix entre deux reliques de ligne tirées parmi les quartiers de la run, et sert de profil léger.**
    - (b) La Mascotte reste comme dans la méta : une relique de gain de départ, parmi celles déjà rencontrées.
    - (c) Deux profils avancent à l'étape 3, avec les lignes.

    *Pourquoi (a)* : la décision sur les profils tient, et le départ suit le décor. Un choix libre parmi toutes les reliques de ligne ferait prendre toujours la plus forte (J14) ; un choix entre deux tirées, non.

---

## 12. Les sources

### 12.1 Les sources internes

- `../plan.md` : §4.2, §4.3, §5.1, §5.7 à §5.17, §7, §8, §9, §10.
- `../faisabilite.md` : les familles (a), (b), (c) (§2) ; les briques B2, B10, B12 (§7).
- `../meta/proposition.md` : T1 à T23 ; §9, question 2 ; §10, lignes 20, 21 et 29.
- `../meta/mesures.md` : la méthode, la valeur d'un joker (§6), la rampe 7 + 5i.
- `../meta/recherche_ludique.md` (MB15, MB17), `../meta/gemini/m2_elements_ludiques.md` (M2-1, M2-2, M2-3), `../recherche_claude.md` (C8, C9, C15), `../recherche_gemini.md` (G5, G8, G12). Un relevé de leurs objets et synergies a été fait pour cette étude ; ses éléments utiles sont cités où ils servent.
- `../brief.md` et `src/play.rs` (ligne 1862) : un garage ne montre que la couleur de sa prochaine voiture.

### 12.2 Gemini

- `gemini/v1_propositions.md` : propositions d'objets, d'archétypes et de mesures (appel 1, 30/11/2026).
- `gemini/v2_critique.md` : critique de la première version (appel 2, 30/11/2026).
- Les deux appels utilisent le modèle `gemini-4-neon-high`, en bac à sable, avec du texte de jeu seulement.

### 12.3 Pas de recherche externe nouvelle

Les recherches existantes suffisaient : il manquait le choix et l'ordre, pas des sources. Les chiffres de catalogue cités par Gemini (*Balatro*, *Slay the Spire*, *Luck be a Landlord*) ne sont pas vérifiés et ne portent aucun choix.

---

## Annexe : la méthode

- **L'exemple des bots** : `outils/etude_variete.rs`, sur la v0.3.2.
  - Les niveaux : `endless_params(7 + 5(i − 1), Difficile)`, bande 0,70–0,80, `tier` 0, comme `../meta/mesures.md`.
  - Les quartiers du plan posent leurs paramètres sur la rampe :
    - Écoles : part de véhicules longs + 0,15 (0,6 au plus), 90 % de bus ;
    - Vieille ville : une colonne et une rangée de moins ;
    - Zone d'activités : 2 garages d'au moins 3 voitures, ni groupe ni barrière ;
    - Gare : au moins une couleur groupée, pas de barrière ;
    - Marché : 7 couleurs, moitié moins de véhicules longs ;
    - Stade : au moins une barrière, pas de groupe.

    Le nombre de véhicules est recalculé pour garder la densité ; au plus deux mécaniques par niveau.
  - **Les quartiers « purs »** retirent en plus toute autre mécanique ; les garages ne restent qu'en Zone.
  - **La configuration recommandée** retire les garages hors de la Zone ; la Zone prend la rampe avec 2 garages, et garde ses groupes ou sa barrière.
  - Les graines : celles de `../meta/mesures.md` (`0x7041_0000_0000_0000 ^ (run << 16) ^ i`), les mêmes dans tous les quartiers. Les parties : la graine du niveau combinée à une étiquette par variante.
  - Les variantes : le niveau ; + 1 place (le même `LevelDef`, 6 ouvertes) ; sans barrières (`gen::without_barriers`) ; groupes séparés (`gen::without_groups`) ; groupes de 3 en 2 + 1 ; ces levées avec + 1 place. `difficulty(niveau, 200, graine)` à chaque fois : 200 parties de chaque bot, la preuve à 300 000 nœuds, la marge.
  - Le temps : 33 min pour 400 runs, 10 min pour les 200 runs « purs », 10 min pour les 160 runs recommandées, sur 10 fils d'une machine très chargée par d'autres travaux. Ce n'est pas une mesure de vitesse.
- **La recomposition** : `outils/analyse_variete.py`. Réussite de run exacte, niveau par niveau, avec le taux mesuré (l'estimateur naïf, dont le biais est négligeable à 200 parties, `../meta/mesures.md`, §1.3). Le pardon limité à un quartier se calcule par une machine à états (défaites, pardon restant). Les paires : `outils/paires.py`.
- **Le modèle** : `outils/modele_variete.py`, option `--v2` pour la version révisée. Pour chaque Tournée :
  - un décor tiré, une run mesurée tirée parmi 160 ;
  - 7 récompenses de 2 reliques et une option sûre (5 tickets, ou un bonus compté 2 points pour la politique prudente), 2 kiosques d'une relique parmi deux ;
  - une relique prend effet au niveau suivant ; une relique de ligne n'est offerte que pendant son quartier ou celui d'avant.

  Les valeurs :
  - les tickets des reliques de ligne : le compte des événements sur les niveaux mesurés du décor, multiplié par la part qui remplit la condition de jeu [estimation : 0,5 ; 0,3 et 0,8 en sensibilité] ;
  - ceux des communes, estimés : 20 % des départs en cascade, la moitié des niveaux au par ;
  - les marges, par leur effet mesuré sur la réussite ;
  - les outils, pour un humain : 1 à 2 points [estimation].
