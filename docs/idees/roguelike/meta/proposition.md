# La méta-progression de la Tournée : la proposition consolidée

Ce document tranche entre onze recherches et propose **ce qu'on garde d'une run à l'autre** dans la Tournée, le futur mode roguelike de *Bouchon !*. Il répond à la demande de Guillaume : « Comme dans tout roguelike, il faut qu'on puisse récupérer des choses entre chaque run qui nous permettent ensuite d'aller plus loin. » Il tient aussi ses trois décisions du 29/11/2026 : une seule Tournée durcie par les panneaux (Q1 a), environ deux runs gagnées sur trois (Q2 b), une défaite qui coûte un point et fait rejouer le niveau (Q3 a).

**Révisé le 30/11/2026 après la relecture de Gemini** (§12). Les changements principaux : la charge du car devient des **places** ; le Dépôt passe de dix pièces surtout défensives à **huit pièces, dont quatre récompensent le beau jeu ou le choix** ; la méta se coupe en une **V1 resserrée** et une V2.

**Comment lire les renvois.**
- **T1 à T23** sont les éléments de ce document (§3).
- **MA1–MA19** viennent de `recherche_meta.md`, **MB1–MB21** de `recherche_ludique.md`, **MC1–MC16** de `recherche_mobile_puzzle.md`, **MD1–MD20** d'`economie.md`. **M1-x à M4-x** viennent des fichiers `gemini/m1` à `m4`, **PA/PB** de ses synthèses `s1a` et `s1b`, **K1 à K15** de sa critique `gemini/critique_proposition.md`.
- **C, G, B** et les numéros de section (§5.15…) renvoient à `plan.md` et à `faisabilite.md`, comme dans le plan.
- **[V1] à [V18]** sont les sources rouvertes pour cette proposition (§11.1). **[R…]** renvoie à une source citée par un chercheur et non rouverte ici (§11.2).

**Comment lire les chiffres.** Chaque chiffre porte sa marque :
- **(mesuré)** : un chiffre de `mesures.md`, pris par les bots sur la v0.3.2 ;
- **(mesuré + calcul)** : je l'ai calculé sur les parties mesurées de `mesures.md`, avec une machine à états décrite en annexe ;
- **(calcul)** : un calcul binomial que j'ai refait ;
- **(modèle)** : le modèle de cette proposition, calculé exactement, sur le patron de celui d'`economie.md` (annexe). Ses entrées sur les bonus et sur trois panneaux sont des estimations ;
- **(calcul `economie.md`)** : un chiffre du modèle d'`economie.md`, repris sans le refaire ;
- **[estimation]** : personne ne l'a mesuré.

**Le vocabulaire du jeu**, pour s'y retrouver :
- **run** : une partie longue, gagnée ou perdue en entier ; ici, une Tournée de 8 niveaux. **Méta** : ce qui reste d'une run à l'autre.
- **klaxon** : un point de patience ; la Tournée en a 3, une défaite en coûte un.
- **bande visée** : le taux de victoire que le générateur vise pour son joueur simulé ; plus elle est basse, plus le niveau est dur.
- **par** : le nombre de places que la meilleure solution occupe au plus fort ; tenir le par paie des tickets.
- **allure** : l'étiquette de difficulté d'une rue (fluide, dense, bouchée). **Pic** : un niveau plus dur, le 3ᵉ et le 6ᵉ. **Heure de pointe** : le 8ᵉ niveau, annoncé dès l'accueil.
- **relique** : un avantage tiré pendant la run, qui change ce qui rapporte ou ajoute de la marge. **Tickets** : la monnaie de la run, dépensée au **kiosque**, la boutique entre deux quartiers.
- **panneau d'affluence** : un malus qu'on pose avant la run ; la somme de leurs points est l'**affluence** (A0, A1…). **Front** : l'affluence la plus haute qu'on tient à deux runs sur trois.
- **famille (b)** : ce qui ajoute de la marge sans toucher au niveau ; un niveau gagnable sans rien le reste avec (§4.2 du plan).
- **build** : l'ensemble cohérent qu'on assemble pendant une run. **Hasard d'entrée** : un hasard qu'on voit avant de décider, comme les rues proposées.

Tous les chiffres « bot » sont ceux de l'**anticipateur**, le joueur simulé qui regarde deux coups plus loin. Pour Guillaume, ce sont des repères, pas des prédictions (§4.3).

---

## 1. En bref

### La boucle

1. **On joue une Tournée** : 8 niveaux, 3 klaxons.
2. **On gagne des kilomètres**, même en perdant : 5, 10 puis 15 km par niveau gagné selon le quartier, 25 km au terminus (MD2).
3. **On les dépense au Dépôt**, contre des pièces à prix fixes. Ce qu'on achète reste acquis. Le Dépôt est fini : **8 pièces, 1 320 km**, environ 15 runs pour tout avoir (modèle).
4. **Avant la run, on charge le car.** Il a **2 places**, et **chaque panneau d'affluence posé en ajoute une, deux au plus**. Chaque pièce prend une place. Les deux pièces « lourdes » ne montent dans le car qu'à partir d'une certaine affluence.
5. **On pose des panneaux** pour durcir la run. La première victoire à une affluence coud un **galon**, paie une prime, et ouvre l'achat d'une pièce lourde.
6. **Le Rétroviseur** garde la position où l'on a perdu, pour la rejouer hors run.

En une phrase : **les kilomètres achètent des pièces ; le car en emporte deux, plus une par panneau posé ; la moitié des pièces récompense le beau jeu ou le choix ; les galons ouvrent le matériel lourd.**

La **V2** (étape 4b) ajoute des profils de départ, des missions, l'Album, la boîte à gants et le Service de nuit (§3.4).

### Comment les deux runs sur trois tiennent

- **La base devient plus facile, puis s'arrête.** La Tournée nue part vers 60 %. Avec deux pièces dans le car, elle atteint environ 2/3 vers la 4ᵉ run. Elle ne dépasse pas 69,5 % pour le bot, ni 74 % pour un joueur qui apprend de ses défaites (modèle).
- **Pourquoi deux places et pas trois ou quatre dès l'affluence 0.** Deux pièces de base valent +10,5 points ; trois valent +14,9 (mesuré + calcul). Trois places porteraient la base vers 75 %, et la méta pleine du test en donne 99 % (mesuré).
- **Ensuite, la force sert à monter.** Chaque panneau coûte plus que la place qu'il ouvre : je l'ai mesuré pour Embouteillage et Patience courte, et le modèle l'estime pour les trois autres (§4.4). Avec le Dépôt complet, le front du bot est à l'affluence 2 (62 %), celui d'un joueur qui apprend vers l'affluence 4 (63 %) (modèle). Au-delà, c'est l'adresse.
- **Q2 devient « deux sur trois là où je joue ».** C'est une nouvelle lecture de sa décision : reposée, elle a été décidée le 30/11/2026 (question 1 du §9).

### Ce qui change pour le plan

- **La règle tombe :** « la méta élargit le choix, elle ne rend pas plus fort » (§1 et §5.16 du plan). Elle devient : **la méta rend plus fort, dans la poche ; les places du car plafonnent ce qu'on emporte.**
- **Rien ne change dans le solveur ni dans le moteur.** Tout ce que vend le Dépôt est de la marge, la famille (b), ou de l'économie de run. Chaque niveau reste prouvé gagnable sans aucun bonus (MD10). Le code de run regénère un niveau quand une règle annoncée manque, comme le plan le prévoit déjà (B2).
- **Trois corrections au plan**, trouvées par les mesures : la rampe des niveaux (§5.1), le panneau Travaux, la place ouverte pour toute la run au kiosque.
- **L'étape 4 du plan se coupe en deux** : 4a, la V1 de la méta (M–L) ; 4b, la V2 (L).

### Les décisions (§9)

Les trois plus importantes, décidées par Guillaume le 30/11/2026 :
1. **Où valent les deux runs sur trois ?** Au front, là où l'on joue.
2. **Une verticale resserrée ou longue ?** Resserrée, à une condition : chaque run doit avoir l'air différente, grâce aux objets combinés différemment. La variété des runs est maintenant une exigence. Son étude est faite : `../variete/proposition.md` (une ligne de reliques par quartier, à condition de jeu, un sac qui suit le décor, une règle unique de liaison entre reliques, et les questions 21 à 25 du plan).
3. **Des profils de départ dès la V2 ?** Oui : deux profils à l'étape 4b.

---

## 2. Comprendre la méta-progression

La **méta-progression**, ou « méta », c'est tout ce qui reste quand une run se termine.

### 2.1 Une petite taxonomie

| Type | Ce que c'est | Un exemple de jeu | Dans la Tournée |
|---|---|---|---|
| **La puissance** (verticale) | On repart plus fort : plus de vie, plus d'outils. | Le Miroir de la Nuit de *Hades* : des talents permanents, achetés avec une monnaie gagnée en run. Chaque talent a une variante, et on n'active jamais les deux [V2]. | Le Dépôt (T1–T9). |
| **Les options** (horizontale) | On a plus de façons de jouer, pas plus de force. | Les 15 jeux de cartes de *Balatro*, chacun avec sa règle de départ [R : `recherche_ludique.md`, 5]. | Les profils de départ et les missions (T18, T19). |
| **La connaissance** | Ce que le joueur a appris. Rien ne s'écrit dans la sauvegarde. | *Good Sudoku* : les indices enseignent une technique, et c'est elle qui progresse [V16]. | Le Rétroviseur (T17), la frise de défaite. |
| **Les raccourcis** | Commencer plus loin que le début. | Les tunnels de *Spelunky 2*, payés avec l'argent de la run [R : `recherche_meta.md`, 77]. | Plus tard (§10). |
| **Les paliers de défi** | Des difficultés qu'on choisit, ouvertes en gagnant. | L'Ascension de *Slay the Spire* : 20 niveaux cumulatifs, chacun ouvert par une victoire au précédent [V8]. | L'affluence et les galons (T14–T16). |
| **La collection** | Une liste visible de ce qu'on a trouvé ou réussi. | Dans *Balatro*, un Joker reste « non découvert » tant qu'on ne l'a pas tenu, et ses conditions de déblocage sont affichées [V11]. | L'Album (T21). |
| **Le récit léger** | La défaite fait avancer une petite histoire. | Dans *Hades*, le récit réagit à chaque run [R : `recherche_meta.md`, 102]. | Plus tard (la Gazette, MA15). |
| **Le cosmétique** | Une récompense sans effet sur le jeu. | Les cadres de maîtrise de *Monster Train* [R : `recherche_meta.md`, 48]. | Les galons cousus sur la manche (T15). |

**La verticale et l'horizontale.** La puissance rend plus fort ; les options donnent plus de choix. Guillaume demande la première. La seconde reste utile : c'est elle qui renouvelle une run quand on ne gagne plus en force.

### 2.2 Ce qui rend une méta ludique

1. **Chaque run compte, même perdue.** *Rogue Legacy* a ajouté sa progression permanente pour rendre la mort amusante [V18]. Ici, les kilomètres paient la distance faite (T10).
2. **La première dépense arrive vite.** Dans *Dead Cells*, la première fiole de soin coûte 5 cellules, les suivantes 50, 150 et 300 [V6]. Ici, la première pièce coûte 40 km : la première run, même perdue, la paie souvent.
3. **On choisit sous un plafond.** Dans *Hades II*, le nombre de cartes d'Arcanes qu'on équipe dépend d'une jauge, l'Emprise, qu'on fait monter avec une ressource [V1]. Ici, les places du car (T11).
4. **La puissance monte avec le défi.** Dans *Dead Cells*, chaque cellule de boss rend le jeu plus dur, et relève en même temps la forge et les gains [V5]. Ici, les galons et le matériel lourd (T7, T8, T15).
5. **Le défi récompense le progrès, pas la répétition.** Dans *Hades*, chaque nouveau point de Chaleur redonne des récompenses ; sauter des points les fait perdre [V4]. Ici, la prime de record paie aussi les points sautés (T15).
6. **L'aide est facultative.** Le mode Dieu de *Hades* part de 20 % de résistance, gagne 2 % par mort, plafonne à 80 %, et se coupe à tout moment. Greg Kasavin voulait un héros plus solide, pas des ennemis plus faibles [V3]. Ici, la Tournée nue (T13).
7. **Un déblocage change la façon de jouer.** Dans *Hoplite*, une prouesse ouvre une prière, qui peut ensuite apparaître aux sanctuaires [V13]. Ici, les pièces actives (T3, T4) et le rodage des bonus (T9).
8. **Le but proche attire.** Les clients d'une carte de fidélité achètent plus souvent quand le café offert approche [V14]. Ici, le Dépôt montre la prochaine pièce et ce qu'il manque pour l'avoir.

### 2.3 Ce qui la rend corvée

1. **Le grind** : répéter des runs pour accumuler. Zagal, Björk et Lewis le rangent parmi les pièges de conception : il récompense le temps passé plutôt que l'adresse [V15]. *Parade* : un Dépôt fini et court, des galons qui se gagnent une fois.
2. **La difficulté réglée sur la méta.** Josh Bycer veut une méta « cerise sur le gâteau ». Il critique les jeux dont la difficulté dépend de la progression plutôt que de l'adresse [V17]. *Parade* : la bande du générateur ne lit jamais le Dépôt (MD10).
3. **La boutique qu'on remplit à égalité.** Dans *Rogue Legacy*, chaque achat renchérissait toutes les autres compétences. Les auteurs jugent eux-mêmes cette solution mauvaise, choisie parce qu'elle coûtait moins cher [V18]. *Parade* : des prix fixes.
4. **Le rendez-vous forcé.** Zagal et ses coauteurs décrivent aussi le jeu « sur rendez-vous », quand le jeu impose ses horaires [V15]. *Parade* : pas de série quotidienne, pas d'énergie.
5. **La puissance qui écrase la run.** La méta pleine du test donne 99 % de runs gagnées (mesuré). *Parade* : deux places à l'affluence 0.
6. **L'assurance à la place du jeu.** Une méta faite surtout de secondes chances ne change rien quand on joue bien (K1). *Parade* : la moitié des pièces paie le beau jeu ou le choix.
7. **Les petits tours de marketing.** Des tampons offerts d'office, des paliers de fidélité très lointains (K11). *Parade* : rien de cela ; le compteur kilométrique reste un simple record.

---

## 3. La méta de la Tournée

### 3.1 Trois sous-systèmes

| Sous-système | Rôle | Écran | Éléments |
|---|---|---|---|
| **1. Le Dépôt et le car** | La puissance qu'on garde. Une monnaie, des prix fixes, des places. | L'écran du Dépôt ; sur l'accueil, le car et ses places. | T1 à T13 |
| **2. L'affluence et les galons** | Les paliers de défi, où l'on va « plus loin ». | L'accueil : les panneaux, les galons. | T14 à T16 |
| **3. Le Carnet de bord** | Le savoir, puis les options et la collection. Aucune force. | Un écran ; en V1, le Rétroviseur seul. | T17 à T21 |

Deux éléments complètent : le **Service de nuit** (T22), qui prolonge une Tournée gagnée, et le **tableau des départs** (T23), l'écran de bilan.

### 3.2 La monnaie : les kilomètres

- **Une seule monnaie** pour la méta, les kilomètres (km). Six recherches sur onze proposent une seule monnaie (MA1, MB1, MD1, M2-10, M3-1, M4-1).
- **Elle paie la distance**, run gagnée ou perdue :
  - 5 km par niveau gagné au 1ᵉʳ quartier, 10 au 2ᵉ, 15 au 3ᵉ ;
  - 25 km au terminus ; une run gagnée rapporte 15 + 30 + 30 + 25 = **100 km** ;
  - une run perdue en rapporte **environ 30** : 29,6 km si la run se gagne une fois sur deux, 31,3 km à 60 % (calcul) ;
  - une défaite au 1ᵉʳ niveau ne rapporte rien.
- **Elle paie l'affluence** : le gain est multiplié par 1 + 0,1 × A (MD3).
- **Elle paie le record** : 50 km par point d'affluence gagné au-dessus de son record, points sautés compris (MD4).
- **Rien ne s'y convertit.** Les tickets et les bonus restants meurent avec la run (MD1, M4-3).
- **Elle ne se montre qu'au bilan et au Dépôt.**
- **Les galons ne sont pas une monnaie** (K13) : ils ne se dépensent pas. Ils ouvrent l'achat des pièces lourdes.

**Pourquoi la distance et pas seulement la prouesse.** MC1 ne paie que des prouesses, pour ne pas récompenser le temps passé. Je garde la distance, parce qu'une run perdue au 6ᵉ niveau doit laisser quelque chose. Le grind reste borné : le Dépôt est fini, et complet vers la 15ᵉ run (modèle).

### 3.3 Le catalogue

**La colonne « Effet ».** C'est le gain en points de réussite de run pour le bot, à **la base mesurée** : bande visée 0,70–0,80, 3 klaxons, bonus masqués, 49,6 % (mesuré). Ces gains bougent peu avec la bande : la Dépanneuse vaut +5,2, +5,3 et +5,0 aux bandes 0,65–0,75, 0,70–0,80 et 0,75–0,85 (mesuré + calcul). Ils sont pris **sans la réserve de départ** du plan : avec elle, ils seront un peu plus petits, car les sauvetages se chevauchent (K9). Le modèle, qui inclut une réserve estimée, donne +4,5 pour la Dépanneuse et +5,1 pour le Sursis de pointe.

**La colonne « Genre ».** Un **filet** sauve après une erreur ; un **actif** paie le beau jeu ; un **choix** agit sur le tirage. Toutes les pièces prennent une place. Il n'y a plus de poids.

#### Le Dépôt : les pièces de base, utilisables dès l'affluence 0

| ID | Nom | Règle | Genre | Coût | Déblocage | Effet (bot) | Garantie « prouvé sans rien » |
|---|---|---|---|---|---|---|---|
| **T1** | **La Dépanneuse** | Une fois par run : après une défaite, une place cadenassée s'ouvre pour les essais suivants de ce niveau. | filet | 40 km | libre | **+5,3** (mesuré) | Gardée : la place s'ouvre après la génération ; le modèle la connaît. |
| **T2** | **Le Détour** | Une fois par run : refaire le tirage des trois cartes, des deux rues ou de l'étal du kiosque. | choix | 80 km | libre | +0,7 [estimation] | Gardée : le tirage se fait entre les niveaux ; la relance a son propre numéro dans la graine. |
| **T3** | **La Feuille de route** | Chaque niveau tenu au par rapporte 2 tickets de plus. Deux niveaux de suite au par rechargent 1 Annuler, une fois par quartier. Jamais plus de 3 Annuler en réserve. | actif, école Sobre | 120 km | libre | +2 [estimation] | Gardée : un Annuler ramène un état passé. |
| **T4** | **Le Klaxon d'or** | Un départ en cascade de 3 véhicules ou plus recharge 1 Aimant ou 1 Annuler, au choix, une fois par quartier. Jamais plus de 2 Aimants ni 3 Annuler en réserve. | actif, école Convoi | 120 km | libre | +2 [estimation] | Gardée : l'état après l'Aimant est représentable. |
| **T5** | **La Mascotte** | La run part avec une relique de ligne, au choix entre deux tirées parmi les quartiers de la run (révisée le 30/11/2026, question 25 du plan ; avant : une relique de gain parmi celles déjà rencontrées). | actif, build | 160 km | dès l'étape 3 (les reliques) | +1,5 [estimation] | Gardée : une relique de gain ne touche pas le niveau. |
| **T6** | **Le Sursis de pointe** | La première défaite à l'heure de pointe ne coûte pas de klaxon. | filet | 200 km | libre | **+5,1** (mesuré + calcul) | Gardée : rien ne touche le niveau. |

#### Le Dépôt : le matériel lourd, qui ne monte qu'avec l'affluence

| ID | Nom | Règle | Genre | Coût | Déblocage | Effet (bot) | Garantie |
|---|---|---|---|---|---|---|---|
| **T7** | **Le Sursis du dernier quartier** | Il remplace le Sursis de pointe : la première défaite des niveaux 7 et 8 ne coûte pas de klaxon. Il ne monte dans le car qu'à l'**affluence 4** ou plus. | filet lourd | 280 km | galon A3 | **+9,5** en tout, soit +4,4 de plus (mesuré + calcul) | Gardée. |
| **T8** | **La seconde Dépanneuse** | Une deuxième dépanneuse par run. Elle ne monte qu'à l'**affluence 6** ou plus. | filet lourd | 320 km | galon A5 | **+4,2** de plus que la première (mesuré + calcul) | Gardée. |

**Pourquoi le galon s'obtient un cran plus bas que l'usage.** On achète le Sursis du dernier quartier avec le galon A3, et on l'emporte à A4. Sinon, la pièce qui aide à tenir une affluence exigerait d'y avoir déjà gagné. C'est aussi un choix assumé : **un galon est une course d'effort**. On le tente un cran au-dessus de son front, à environ 55 à 60 % pour le bot (modèle).

#### Le Dépôt : ce qui change l'usage des bonus

| ID | Nom | Règle | Coût | Déblocage | Effet | Garantie |
|---|---|---|---|---|---|---|
| **T9** | **Le rodage des bonus** | Chaque bonus compte ses usages utiles en Tournée. Au 5ᵉ, il est **rodé** pour de bon, sans réglage à faire. **Annuler rodé** défait jusqu'à 2 coups pour une charge. **Aimant rodé** fait aussi monter un groupe de 2 ou 3. **+ Place rodée** ne fait plus perdre la prime du par. **Grue rodée** soulève aussi un véhicule de garage, si la 1.0 le permet. Pas de rodage pour Mélanger tant que la 1.0 n'a pas fixé sa forme (K7). Le rodage ne prend pas de place dans le car. | gratuit | 5 usages utiles du bonus | Pour un humain, +1 à +3 [estimation] ; 0 pour le bot, qui ne joue pas les bonus | Gardée : chaque état après usage est représentable (à vérifier pour la Grue, étape 0 du plan). |

**Pourquoi le rodage.** Le joueur n'utilise jamais ses bonus (brief du plan). Ici, s'en servir améliore l'outil, et la récompense a la forme de ce qu'elle a fait pratiquer (MB4). Les variantes changent ce que fait le bonus ; aucune ne paie de tickets, pour ne pas pousser à gaspiller un bonus sur un niveau déjà gagné (K10). Il arrive dès l'étape 2, avec les bonus (K14).

#### Le Dépôt : les règles

| ID | Nom | Règle | Coût | Déblocage | Effet | Garantie |
|---|---|---|---|---|---|---|
| **T10** | **Les kilomètres** | La monnaie (§3.2). | – | dès la 1ʳᵉ run | 100 km par victoire à A0 ; environ 30 par défaite (calcul) | Hors niveau. |
| **T11** | **Les places du car** | Le car a **2 places**. **Chaque panneau posé en ajoute une, deux au plus.** Chaque pièce prend une place. Le choix est gardé d'une run à l'autre. L'accueil montre le car, ses places, et ce qu'un panneau de plus permettrait d'emporter. | – | dès la 1ʳᵉ pièce | À A0, le Dépôt complet plafonne la base à 69,5 % pour le bot, 74 % pour un humain (modèle) | Hors niveau. |
| **T12** | **Le compteur kilométrique** | Le total ne baisse jamais. C'est un record de distance, sans palier à atteindre. | – | – | Aucun | Hors niveau. |
| **T13** | **La Tournée nue** | Chaque pièce se décroche gratuitement, comme un bonus au maximum se désactive dans *Vampire Survivors* [V7]. Un bouton « Tournée nue » part sans rien du Dépôt, avec son propre record. La Tournée du jour est toujours nue. | – | dès la 1ʳᵉ pièce | Aucun | Hors niveau. |

**Pourquoi des places plutôt qu'une charge** (K2). La première version vendait dix pièces pesant 0 à 3 points, et le car emportait 2 points plus 1 par point d'affluence. Gemini a relevé deux défauts, que je retiens :
- **un panneau d'un point rapportait plus qu'il ne coûtait** : Kiosque cher retirait environ 2 points de run, et ouvrait un point de charge qui en valait 4,7 à 5,3 (K3) ;
- **le choix était résolu d'avance** par les rapports gain/poids, et ce qu'on achetait au-delà de 2 points restait au garage à A0.

Avec les places :
- **tout ce qu'on achète sert dès A0**, sauf le matériel lourd, mais deux pièces à la fois : la Dépanneuse ou la Feuille de route, le Sursis ou le Klaxon d'or ;
- **une place coûte un panneau entier**, pas un point : le moins cher, Kiosque cher renforcé, retire environ 6,6 points [estimation, modèle], plus que ce qu'apporte une pièce de base ;
- **la base reste plafonnée**, ce qui tenait les 2/3 : deux places font +10,5 au plus (mesuré + calcul).

Je n'ai pas repris les 3 ou 4 places dès A0 que propose Gemini : trois pièces de base valent +14,9 (mesuré + calcul), soit environ 75 %.

**Ce que ce choix coûte.** La verticale porte moins loin. Avec la charge, `economie.md` menait le bot jusqu'à A7. Avec les places et des petits panneaux renforcés, le front du bot s'arrête vers A2, et celui d'un joueur qui apprend vers A4 (modèle). Au-delà, c'est l'adresse qui fait monter. C'est la question 2 du §9.

#### L'affluence et les galons

| ID | Nom | Règle | Coût | Déblocage | Effet | Garantie |
|---|---|---|---|---|---|---|
| **T14** | **Les panneaux, corrigés** | Les cinq panneaux du plan (§5.15), avec quatre corrections. **Travaux** (3 points) ne ferme une place que sur 3 rues, une par quartier (2, 5 et 7). Si la marge y manque, on regénère avec la graine suivante, comme pour un garage perdu (B2). Avec le pari, les places fermées ne descendent jamais sous le par. **Patience courte** passe à 3 points. **Kiosque cher** (1 point) : chaque article coûte 3 tickets de plus, et la revente est fermée. **Correspondances** (1 point) : deux couleurs groupées de plus. **Embouteillage** (2 points) ne change pas. L'affluence va de 0 à 10. | – | après la 1ʳᵉ Tournée gagnée | **Embouteillage : −11,0** (mesuré + calcul) ; **Patience courte : −19,9** (mesuré + calcul) ; Travaux réduit : −20 ; Kiosque cher : −6,6 ; Correspondances : −4,9 [estimation, modèle] | Gardée : familles (a) et (a′), jamais sous le par. |
| **T15** | **Les galons** | La première victoire à l'affluence A **ou plus** coud le galon A sur la manche, et paie la prime de record (50 km par point). Le galon A3 ouvre l'achat de T7, le galon A5 celui de T8. | – | une victoire avec panneaux | Aucun par lui-même | Hors niveau. |
| **T16** | **Le multiplicateur d'affluence** | Les kilomètres d'une run sont multipliés par 1 + 0,1 × A. | – | – | Une victoire à A4 rapporte 140 km au lieu de 100 | Hors niveau. |

**Ce qui est retiré de cette famille** : le tableau des six dernières runs, qui proposait un panneau après 3 victoires sur 4. Pour un joueur pile à 2/3, ce conseil se déclenche 59 % du temps (calcul : 48/81, K6). Le record par affluence suffit.

#### Le Carnet de bord

| ID | Nom | Règle | Coût | Déblocage | Effet | Garantie |
|---|---|---|---|---|---|---|
| **T17** | **Le Rétroviseur** (V1) | Après une défaite, la frise connaît le dernier état encore gagnable. Le Rétroviseur garde cette position. Hors run, on la rejoue autant qu'on veut, sans patience ni bonus, et sans rien gagner (K10). Il en garde 10. | – | dès la 1ʳᵉ défaite | Le savoir, invisible pour le bot | Hors run : la position est déjà prouvée gagnable par `solve_state`. Environ 1,3 Ko par position (§4.4 du plan). |
| **T18** | **Les missions** (V2) | Un écran liste les missions, chacune avec sa condition et sa progression. On en épingle trois à l'accueil, librement. Ce sont des compteurs : « gagner un niveau sans jamais occuper plus de 3 places », « faire partir 3 bus pleins dans un même niveau ». La récompense **ajoute un élément au tirage** (une relique, un quartier) ou **ouvre un profil** (T19), jamais dans la main. Aucune mission ne paie la présence. | – | étape 4b | Options, pas de force | Hors niveau : des compteurs sur le journal de run, sans appel au solveur (K7). |
| **T19** | **Les profils de départ** (V2) | Avant la run, on choisit son **profil**. **L'Omnibus** : la réserve du plan. **La Navette des écoles** : la relique Gros porteurs au départ, 1 Annuler au lieu de 2 ; le quartier Écoles sort plus souvent. **Le Car du marché** : 2 Aimants au lieu de la + Place ; le quartier Marché (sept couleurs) sort plus souvent. Un record par profil. | – | deux missions : faire partir 3 bus pleins dans un même niveau ; gagner un niveau à sept couleurs sans Annuler | Changent la valeur des reliques et des rues ; aucun profil ne doit gagner 5 points de plus que l'Omnibus [estimation] | Gardée : réserves de la famille (b) ; les quartiers favoris sont des paramètres d'avant génération (a), et le générateur recale la difficulté. |
| **T20** | **La boîte à gants** (V2) | À la fin d'une Tournée qui a passé le 1ᵉʳ quartier, on y glisse **une relique** de la run. Elle attend au premier kiosque de la suivante : offerte si la run était gagnée, à moitié prix si elle était perdue. Pas deux fois de suite la même. Jamais un bonus. | – | étape 4b | +0 à +1 [estimation] ; surtout l'envie de relancer | Gardée : une relique de gain ou de marge ; une seule relique de marge active (§5.14 du plan). |
| **T21** | **L'Album** (V2) | Une page par famille : reliques, quartiers, panneaux, profils. Une carte est grise tant qu'on ne l'a pas rencontrée, avec sa condition si elle est verrouillée, puis en couleur, avec le nombre de fois où on l'a prise. La première rencontre porte un ruban, coupé après le niveau. | – | étape 4b | Aucun | Hors niveau. |

**D'où viennent la boîte à gants et les profils.** Dans *Into the Breach*, après une défaite, un seul pilote passe dans la chronologie suivante, avec son expérience [V9] : un seul objet crée un lien sans empiler. Les profils de départ sont la plus forte convergence des idées que la première version repoussait : six recherches sur huit les proposent (MA7, MB8, MC6, M1-16, M2-12, M3-14). Gemini demande de les avancer (K1) ; je les mets en V2, à l'étape 4b, avec deux profils en plus de l'Omnibus.

#### Après la victoire, et le bilan

| ID | Nom | Règle | Coût | Déblocage | Effet | Garantie |
|---|---|---|---|---|---|---|
| **T22** | **Le Service de nuit** (V2) | Après la victoire au 8ᵉ niveau, la Tournée est **gagnée** et enregistrée. Un bouton propose de « prendre le Service de nuit » : **4 arrêts au plus**, de nuit. La bande visée baisse de 0,05 par arrêt (0,70, 0,65, 0,60, 0,55). Pas de kiosque, pas de patience rendue. Le 4ᵉ arrêt est « le dernier bus », avec une règle annoncée. Le record : aller jusqu'au bout. Chaque arrêt rapporte 5 km. | – | après 3 Tournées gagnées | Aucun sur la réussite : la victoire est déjà acquise | Gardée : chaque arrêt est généré, puis prouvé sans rien. Borné, pour finir (K7), et au-dessus du plancher du générateur, qui ne livre pas moins de 0,48 en moyenne (mesuré). |
| **T23** | **Le tableau des départs** (V1) | Le bilan : un panneau de gare qui montre les 8 niveaux, la rue, le par tenu ou non, puis le compteur kilométrique qui tourne. Une run perdue a le sien : « Terminus anticipé : arrêt Gare, niveau 5 », avec la mention « ajouté au Rétroviseur ». 8 secondes au plus ; un toucher passe. | – | dès l'étape 1, en version simple | Aucun | Hors niveau. |

**Pourquoi le Service de nuit.** C'est le sens le plus littéral d'« aller plus loin ». Trois recherches y arrivent séparément (MB19, M1-14, M2-5). *Balatro* laisse continuer après la victoire, pour le record [V12]. Je le borne à 4 arrêts, pour une session courte sur téléphone.

### 3.4 La V1 et la V2

| | La V1 de la méta (étapes 2 et 4a) | La V2 (étape 4b) | Plus tard (étape 7) |
|---|---|---|---|
| **Le Dépôt** | Les kilomètres, les 8 pièces, les places, la Tournée nue, le rodage | – | La + Place de réserve, une 3ᵉ pièce lourde, si la mesure le permet |
| **L'affluence** | Les panneaux corrigés, les galons, la prime, le multiplicateur | – | De nouveaux panneaux (M3-13) |
| **Le Carnet** | Le Rétroviseur | Les missions, les profils, la boîte à gants, l'Album | Le sens interdit, si le catalogue dépasse 18 reliques (K15) |
| **Le reste** | Le tableau des départs, en simple | Le Service de nuit, le tableau des départs complet | Le hub dessiné, le récit, les raccourcis |

**À l'accueil de la V1, sur un téléphone en portrait** : l'heure de pointe, les trois klaxons, la réserve, les panneaux posés, et le car avec ses 2 à 4 places. C'est tout. Le Dépôt et le Rétroviseur sont deux boutons.

---

## 4. La courbe

### 4.1 Deux bases de chiffres, deux usages

| | La base mesurée | La base du modèle |
|---|---|---|
| **D'où elle vient** | `mesures.md` : bande 0,70–0,80, bonus masqués, 1 000 runs mesurées | Le modèle de cette proposition (annexe), sur le patron d'`economie.md` : p = 0,7023 par niveau, et la réserve de départ du plan estimée |
| **Réussite du bot, sans rien** | 49,6 % (mesuré) | 39 % sans réserve, **60 %** avec la réserve (modèle) |
| **Ce qu'elle porte ici** | La valeur des pièces mesurables (T1, T6, T7, T8) et des panneaux mesurables (Embouteillage, Patience courte) | La courbe run par run, le front, la durée |
| **Quand elle vaut** | Étape 1 du plan : la réserve est masquée | Dès l'étape 2 : la réserve est là, et la bande est réglée pour que la Tournée nue fasse 60 % |

Le modèle retrouve les mesures à un point près : +4,5 pour la Dépanneuse contre +5,3, +5,1 pour le Sursis de pointe, −10,7 pour Embouteillage contre −11,0.

### 4.2 Run par run

Un joueur qui achète dès qu'il peut, dans l'ordre du catalogue. Il joue l'affluence la plus haute où il gagne encore 62 % de ses runs, et tente le galon suivant quand la pièce qu'il ouvre est presque payée. Médiane de 400 trajectoires (modèle). La colonne « humain » suppose qu'au second essai sur un même niveau, l'échec est multiplié par 0,6, parce qu'on a vu la frise [estimation `economie.md`].

| Run | Ce qu'il possède | Affluence jouée : bot / humain | Réussite : bot / humain | La prochaine envie |
|---|---|---|---|---|
| **1** | rien | A0 / A0 | 60 % / 66 % | La Dépanneuse (40 km) : la première run, même perdue, la paie souvent. |
| **5** | Dépanneuse, Détour, Feuille de route, Klaxon d'or | A1 / A2 | 63 % / 63 % | La Mascotte, le Sursis de pointe ; ses premiers galons. |
| **10** | + Mascotte, Sursis de pointe ; l'humain a déjà le Sursis du dernier quartier | A2 / A3 | 62 % / 64 % | Le galon A3, puis le Sursis du dernier quartier. |
| **20** | les 8 pièces, complètes vers la 15ᵉ run (13ᵉ pour l'humain) | A2 / A4 | 62 % / 63 % | Le record d'affluence ; en V2, les profils et le Service de nuit. |
| **40** | les 8 pièces | A2 / A4 | 62 % / 63 % | Les records, les missions, la Tournée du jour. |
| **80** | les 8 pièces | le front de son adresse | vers 62 % au front | Plus de force à gagner : l'adresse, les records, la Tournée du jour. |

**Bot ou Guillaume.** Ce tableau règle la Tournée nue à 60 % pour le bot. Si on la règle à 60 % mesurés sur Guillaume, comme je le recommande, il faut une bande plus basse, et toutes les cases « bot » baissent d'environ 6 points (calcul `economie.md`, §2.3). La colonne « humain », décalée d'autant, décrit alors sa courbe : elle part de 60 % et reste vers 2/3 au front [estimation].

**Les durées** (hypothèses d'`economie.md` : 1,8 minute par partie gagnée, 1,3 par partie perdue, 15 secondes entre deux niveaux, 1 minute pour l'accueil et le bilan) :
- une run gagnée dure environ **19 minutes**, une run perdue environ **14** (calcul, K12) ;
- la Tournée de base atteint environ 2/3 vers la **4ᵉ run**, soit une heure de jeu (modèle) ;
- **le Dépôt est complet vers la 15ᵉ run** (13ᵉ à 18ᵉ pour neuf joueurs sur dix), **soit environ 4 heures** (modèle) ;
- 80 runs font environ 22 heures.

Le Dépôt complet repose sur une hypothèse : le joueur tente ses galons. Celui qui ne pose jamais de panneau garde les six pièces de base, et sa Tournée plafonne vers 69,5 %.

### 4.3 Ce que Guillaume ressentira

**Les premières runs : la Tournée devient plus facile.** Il perd sa première run au 7ᵉ niveau et repart avec 45 km. Il achète la Dépanneuse. À la 4ᵉ run, il a aussi la Feuille de route ou le Klaxon d'or : sa Tournée de base passe de 60 % à environ 2/3.

**De la 5ᵉ à la 10ᵉ run : il choisit son style, et il monte.** Ses pièces actives paient le beau jeu : tenir le par recharge un Annuler, une belle cascade recharge un Aimant. Il n'a que deux places : il choisit entre la sécurité (Dépanneuse, Sursis) et le style (Feuille de route, Klaxon d'or, Mascotte). Chaque panneau posé lui donne une place de plus. Il passe d'A0 à A2 ou A3.

**De la 10ᵉ à la 15ᵉ run : le matériel lourd.** Il tente le galon A3 et l'obtient ; le Sursis du dernier quartier monte dans le car à A4. Le Dépôt est complet.

**Ensuite : la force s'arrête, le reste continue.** Le front dépend de son adresse. La V2 lui donne des profils, des missions, le Service de nuit.

**Ce qu'il ne sentira pas.** Sur 10 runs, sa part de victoires a un écart type de 15 points ; à 95 %, l'intervalle fait ±29 points (calcul, K6). Il ne distinguera pas 60 % de 67 %. Ce qu'il sentira, ce sont les pièces, les galons et la place de plus. Pour la même raison, **on ne règle pas la bande sur ses runs gagnées, mais sur ses niveaux** : 10 runs donnent plus de 80 premiers essais, soit environ ±9 points à 95 % sur son taux par niveau (calcul). On mesure aussi son second essai, pour savoir ce qu'il apprend de la frise. On repasse du niveau à la run par la récurrence niveau par niveau : la formule à taux unique surestime la run de 6 à 8 points (mesuré).

**Q2 n'est donc plus tout à fait Q2.** Il a dit « deux sur trois ». Avec une méta verticale, cela ne peut tenir que là où il joue : au front. À l'affluence 0, il finira vers 70 %. **Il faut lui reposer la question** (question 1 du §9).

### 4.4 La vérification mesurée : un panneau coûte-t-il plus que la place qu'il ouvre ?

Sur les 400 runs mesurées communes à plusieurs bandes, avec les pièces mesurables (mesuré + calcul) :
- **Embouteillage** fait passer les niveaux 1, 2, 4, 5 et 7 à une allure plus chargée, soit 0,10 de bande en moins ;
- **Patience courte** retire un klaxon.

| Pièces mesurables dans le car | A0 | Embouteillage | Patience courte | Les deux |
|---|---|---|---|---|
| rien | 49,1 % | 38,1 % | 29,2 % | 21,0 % |
| Dépanneuse | 54,4 % | 43,4 % | 33,5 % | 24,8 % |
| Sursis de pointe | 54,2 % | 42,4 % | 33,8 % | 24,5 % |
| Dépanneuse + Sursis de pointe | **59,7 %** | 48,1 % | 38,6 % | 28,7 % |
| Dépanneuse + Sursis du dernier quartier | 64,2 % | 53,1 % | 43,7 % | 33,6 % |
| les deux Dépanneuses + Sursis du dernier quartier | 69,0 % | 58,2 % | 46,0 % | 35,6 % |

Ce que j'en tire :
- **À A0, deux places** : le meilleur car mesurable fait 59,7 %.
- **Embouteillage seul** ouvre une 3ᵉ place. Avec les deux mêmes pièces mesurables, et une pièce active en plus, le car y fait 48,1 % plus l'apport de la pièce active, estimé à +2 : le panneau coûte environ 10 points de plus que la place ne rapporte.
- **Patience courte seule** ouvre aussi une place : 38,6 % plus la pièce active, soit environ 19 points de moins qu'à A0.
- **Les deux** ouvrent deux places, et le Sursis du dernier quartier monte : 33,6 % plus deux pièces actives. Même équipé, le car reste loin sous l'affluence 0.
- **Kiosque cher, Correspondances et Travaux ne sont pas dans ces données.** Le modèle estime leur effet ; la règle est à refaire pour eux à l'étape 4a (§7).

**La même règle dans le modèle**, réserve comprise, avec Kiosque cher et Correspondances renforcés : à chaque état du Dépôt, la réussite du bot baisse à chaque point d'affluence de plus, de 0 à 10. Pour le joueur humain, une marche est presque plate : d'A3 à A4, −1,3 point, quand le Sursis du dernier quartier monte dans le car. C'est voulu : le matériel lourd tire le joueur vers le haut. Si la mesure montre une marche montante, on décale l'usage de la pièce d'un cran.

---

## 5. Les éléments ludiques retenus

La méta ne vaut que si la run elle-même est jubilatoire. Voici ce que je retiens des recherches ludiques, et où cela se place.

### 5.1 Pendant la run

| Moment | Élément | Ce que le joueur fait ou voit | Idées | Étape |
|---|---|---|---|---|
| L'accueil | **Charger le car** | Il pose ses panneaux, puis remplit les places du car. Une décision avant le premier coup, avec du hasard d'entrée : il voit l'heure de pointe annoncée (§5.9 du plan). | T11, MA3, MA14 | 2 (2 places), 4a (+1 par panneau) |
| Les reliques de gain | **Sobre ou Convoi** | Deux familles de reliques tirent le plateau dans deux sens. Les **Sobres** paient quand on garde peu de places occupées (Sobriété, Rotation). Les **Convois** paient quand plusieurs véhicules partent ensemble (Covoiturage, Gros porteurs). Tenir le par demande peu de véhicules garés ; une cascade en demande plusieurs. La Feuille de route (T3) et le Klaxon d'or (T4) prolongent les deux écoles dans le Dépôt. | MB15 | 3 (plan §5.13) |
| Les départs | **La prime de convoi** | Dans un même départ en cascade, chaque véhicule après le premier rapporte 1 ticket, 3 au plus par cascade et 6 au plus par niveau. On l'entend : les klaxons de la cascade, qui existent déjà dans le jeu, sonnent en accord. C'est une prime qui s'ajoute, sans multiplicateur. | MB16, M2-1, K10, K11 | 3 (plan §5.5) |
| Le dernier klaxon | **La tension, puis le soulagement** | Quand il ne reste qu'un klaxon, il tremble à chaque coup où les places sont presque pleines. Si l'on gagne dans cet état, un silence d'un cinquième de seconde, puis la foule applaudit, avec un tampon « Ouf ! ». **Aucun ticket ne récompense le danger** : sinon, on remplirait les places exprès. | MB18, M2-7 | 2 |
| Les bonus | **La jauge de rodage** | Une jauge à 5 crans sur l'icône de chaque bonus. Elle se remplit à chaque usage utile ; au 5ᵉ, le bonus change pour de bon. | T9 | 2 |
| Une défaite | **La Dépanneuse, le Sursis** | Après un bouchon, la dépanneuse arrive et ouvre une place pour rejouer. À l'heure de pointe, un klaxon barré rappelle que le Sursis couvre la première défaite. | T1, T6, T7 | 2, 4a |
| Le premier tirage d'un élément | **Le ruban** | Une relique, un quartier ou un panneau jamais vu porte un ruban ; la scène de la coupe attend la fin du niveau. | MB10, M2-9 | 4b |
| Le premier kiosque | **La boîte à gants** | La relique gardée de la run d'avant l'attend, offerte ou à moitié prix. | T20 | 4b |
| Après le niveau 8 | **Le Service de nuit** | La palette passe à la nuit ; quatre arrêts au plus, jusqu'au dernier bus. | T22 | 4b |

**Ce qui ne bouge pas.** Le plateau reste sobre pendant qu'on réfléchit. Le *juice*, cette cascade de petits retours (son, rebond, pause) qui rend une action vivante, se déclenche aux moments de récompense : un départ en cascade, la fin d'un niveau, le kiosque, le bilan (MB, §1.12). Il montre ce que le joueur a fait, jamais un tirage au sort.

### 5.2 Entre les runs

| Moment | Élément | Ce que le joueur fait ou voit | Idées | Étape |
|---|---|---|---|---|
| Le bilan | **Le tableau des départs** | Les 8 niveaux sur un panneau de gare, puis le compteur kilométrique qui tourne. 8 secondes au plus. | T23, MB20, M2-17 | 1 (simple), 4b |
| Le bilan d'une défaite | **« Ajouté au Rétroviseur »** | La frise montre le moment décisif ; la position part dans le Rétroviseur. | T17, MB14, MC11 | 1 (on stocke), 2 (on rejoue) |
| Le Dépôt | **La prochaine pièce** | Les pièces, leurs prix, leur genre. La prochaine pièce est mise en avant, avec ce qu'il manque : « encore 35 km ». Les pièces lourdes affichent leur galon. | T1–T8 | 2, 4a |
| L'accueil | **Le profil** | Trois cartes de profil, le record de chacun. | T19 | 4b |
| L'accueil | **Trois missions** | Les trois missions épinglées, avec leur progression. | T18 | 4b |

---

## 6. Une Tournée vue par Guillaume

### Sa 1ʳᵉ run
- **L'accueil.** Trois klaxons, la réserve du plan (2 Annuler, 1 + Place, 1 Grue), un car vide à deux places. Aucun panneau : ils s'ouvrent après la première victoire.
- **La run.** Au niveau 3, un bouchon : −1 klaxon, il rejoue le niveau et passe. Au niveau 7, il perd ses deux derniers klaxons.
- **Le bilan.** « Terminus anticipé : arrêt Écoles, niveau 7. » Le compteur tourne jusqu'à 45 km. La position perdue entre au Rétroviseur. Le Dépôt s'allume : la Dépanneuse coûte 40 km. Il l'achète, et la met dans le car. Avant de relancer, il rejoue sa position perdue au Rétroviseur, et trouve le coup qui manquait.

### Sa 10ᵉ run
- **L'accueil.** Il a la Dépanneuse, le Détour, la Feuille de route, le Klaxon d'or, la Mascotte et le Sursis de pointe. Il pose Embouteillage et Kiosque cher : affluence 3, deux panneaux, donc quatre places. Il emporte la Dépanneuse, le Sursis de pointe, le Klaxon d'or, et la Mascotte avec Gros porteurs : son build sera un Convoi.
- **La run.** Il cherche les rues riches en bus. Au niveau 4, une cascade de trois bus : la prime de convoi sonne, le Klaxon d'or lui rend un Aimant. Au niveau 6, il s'en sert, et l'Aimant rodé fait monter tout un groupe de trois. Au niveau 7, un bouchon : la dépanneuse ouvre une place, il repasse.
- **Le bilan.** Sa première victoire à A3 : le galon A3 est cousu. 130 km pour la run, 50 de prime de record. Le Sursis du dernier quartier est maintenant à vendre : 280 km. Il lui en manque 100.

### Sa 30ᵉ run
- **L'accueil.** Le Dépôt est complet depuis la 13ᵉ run environ. Une mission lui a ouvert la Navette des écoles ; il la prend. Il joue A4 : Embouteillage, Kiosque cher et Correspondances, trois panneaux, donc quatre places. Le Sursis du dernier quartier monte dans le car. Il prend aussi la Dépanneuse, la Feuille de route et le Klaxon d'or : un pied dans chaque école.
- **La run.** Il gagne au niveau 8, puis prend le Service de nuit. Il tombe au 3ᵉ arrêt, à un arrêt du dernier bus.
- **Le bilan.** 140 km, plus les arrêts de nuit. Son record de nuit monte. Le dernier bus reste à prendre.

### Sa 100ᵉ run
- **L'accueil.** Il hésite entre trois envies : le galon A6, qui demande Travaux ; une Tournée nue pour son record nu ; la Tournée du jour en 10 minutes. Il tente A6, avec la seconde Dépanneuse, qui ne monte qu'à cette affluence.
- **La run.** Il perd au niveau 8, sur une heure de pointe à quatre places.
- **Le bilan.** La position perdue entre au Rétroviseur. Il n'a plus de force à gagner : il revient pour ses records, pour le profil qu'il n'a pas encore maîtrisé, et pour la Tournée du jour.

---

## 7. Ce que ça change au plan

`plan.md` est révisé en conséquence (même date). Voici, section par section, ce qui change.

### §1 En bref
- **« Ce qui est décidé »** : la puce « La méta-progression élargit le choix. Elle ne rend pas le joueur plus fort » devient : « **La méta rend plus fort, dans la poche du joueur.** Le Dépôt vend des pièces à prix fixes ; le car en emporte deux, plus une par panneau posé. Chaque niveau reste prouvé gagnable sans bonus. »
- **Q1, Q2 et Q3 sont décidées par Guillaume le 29/11/2026.** Q2 est à lui reposer sous sa nouvelle forme (§9, question 1).

### §3 La Tournée
- **§3.2, les règles complètes** : ajouter le car et ses places à l'accueil, les kilomètres au bilan.
- **§3.3, le tableau des piliers** : la ligne « une méta-progression horizontale » devient « une méta verticale bornée (le Dépôt et le car), puis des options (les profils, les missions) ».
- **§3.4, la Tournée minute par minute** : à 0:00, il charge le car. Au bilan, des kilomètres. Les étoiles de la Boutique deviennent une question ouverte (§9, question 7).

### §4 Les tensions
- **§4.3, la difficulté** : la cible devient « deux sur trois au front ». La bande ne lit jamais le Dépôt (MD10). La Tournée nue, réserve comprise, est réglée vers 60 % pour Guillaume, sur son taux par niveau au premier et au second essai.

### §5 Le contenu de la run
- **§5.1, la forme des niveaux** : la rampe « 6 + 5i », lue à la lettre, ne donne que des niveaux de respiration. À bande égale, elle fait gagner 67,9 % des runs au lieu de 48,4 % (mesuré). **Il faut prendre 7 + 5i** (§9, question 9).
- **§5.2, la patience** : le plafond de 4 klaxons (kiosque compris) reste. Le Sursis n'est pas un klaxon et n'y entre pas.
- **§5.5, les tickets** : la prime de convoi, plafonnée (§5.1 de ce document).
- **§5.6, le kiosque** : retirer la place ouverte pour toute la run. Achetée au départ, elle porte la run de 60 % à 93,3 % ; au premier kiosque, à 82,4 % (calcul `economie.md`). Garder une place pour le dernier quartier seulement (MD15). Le ticket de reprise reste au kiosque, et seulement là (Q3 a).
- **§5.14, les reliques de marge** : Deuxième souffle quitte le sac si l'on emporte un Sursis (MD16).
- **§5.15, les panneaux** : Travaux sur 3 rues, avec regénération si la marge manque ; Patience courte à 3 points ; Kiosque cher et Correspondances renforcés (T14). Travaux, tel qu'il est écrit, retire environ 35 points (calcul `economie.md`), loin des 5 à 20 visés.
- **§5.16, ce qui reste d'une run à l'autre** : à réécrire avec les trois sous-systèmes (§3).
- **§5.18, ce que la Tournée n'aura pas** : ajouter « pas de grind obligatoire : le Dépôt est fini et court ».

### §7 Les étapes, et ce que les bots y mesurent

| Étape | Ce que la méta y ajoute | Ce que les bots mesurent, et la cible |
|---|---|---|
| **0. Remesurer** | Rien. | En plus du plan : refaire sur la 1.0 la table de `mesures.md` (bande × patience × place une fois), avec la rampe 7 + 5i. |
| **1. La Tournée nue** | Le compteur kilométrique au bilan, rien à acheter. Le tableau des départs, en version simple. Le stockage des positions perdues. | La base : **45 à 55 %** pour le bot à la bande 0,70–0,80, sans carte, réserve masquée (mesuré : 49,6 %). Pour Guillaume : son taux par niveau au premier et au second essai. 10 Tournées ne jugent qu'un réglage grossier : leur part gagnée a ±29 points à 95 % (calcul). |
| **2. Les bonus comptent** | La V1 du Dépôt, première moitié : les kilomètres, le car à 2 places, la Dépanneuse, le Détour, la Feuille de route, le Klaxon d'or, le Sursis de pointe ; le rodage ; la Tournée nue ; le Rétroviseur jouable. | **La bande est réglée à nouveau**, réserve comprise, pour que la Tournée nue fasse environ 60 % pour Guillaume. **Réserve et pièces simulées ensemble** (K9) : la + Place de la réserve jouée en borne haute (une place ouverte sur le premier niveau perdu), avec la Dépanneuse et le Sursis. La Dépanneuse et le Sursis de pointe valent chacun **+4 à +6** (mesuré + calcul : +5,3 et +5,1). Deux places ajoutent **au plus 12 points**. |
| **3. Les choix** | La Mascotte (T5), qui a besoin des reliques. Sobre et Convoi. La prime de convoi. | En plus du plan : la politique gloutonne ne prend pas une famille de reliques plus de 75 % du temps ; la prime de convoi ne dépasse jamais son plafond. |
| **4a. La V1 de la méta** (M–L) | Les panneaux corrigés, une place par panneau posé, les galons, la prime de record, le multiplicateur, le matériel lourd (T7, T8). | **Chaque marche d'affluence fait baisser la réussite**, à chaque état du Dépôt : le tableau du §4.4 refait avec la réserve, Travaux, Kiosque cher et Correspondances. **Travaux** : la part des rues où la marge manque, et le temps de regénération sur téléphone. **L'affluence 0 équipée** ne dépasse pas 72 %. **Le front** mesuré à chaque état. |
| **4b. La V2** (L) | Les profils (deux en plus de l'Omnibus), les missions, la boîte à gants, l'Album, le Service de nuit, le tableau des départs complet. | Chaque profil reste à moins de 5 points de l'Omnibus, réserve en borne haute. Un bot qui poursuit une mission ne perd pas plus de 5 points (MC12). Le Service de nuit : 100 % des arrêts prouvés, aucun niveau de secours. |
| **5. La Tournée du jour** | Toujours nue. | En plus du plan : le même niveau pour tous, quel que soit le Dépôt (MD10). |
| **6. L'instructif** | Les voyants (MA5) et les stages (MA11) peuvent y entrer. | Inchangé. |
| **7. Plus tard** | La + Place de réserve, une 3ᵉ pièce lourde, le sens interdit, de nouveaux panneaux, les correspondances de reliques, les raccourcis, le hub dessiné. | Au cas par cas. |

**Ce qu'on mesure sur Guillaume, à chaque étape** (MD20) : l'affluence jouée, les pièces emportées, les bonus utilisés, l'issue, les niveaux franchis au premier et au second essai, la durée. Après 20 runs, on recale les estimations, puis les prix.

### §9 Les décisions
- Marquer Q1 (a), Q2 (b) et Q3 (a) comme décidées par Guillaume le 29/11/2026.
- Ajouter les questions du §9 de ce document.

### §10 Le tri des idées
- **C20**, « un catalogue qui s'élargit » : retenu dans le Carnet (missions, Album), à côté d'une méta verticale.
- **G16**, les profils de départ : avancés à l'étape 4b (T19).
- **G3**, les prolongations : retenues sous la forme du Service de nuit (T22), à l'étape 4b.
- Renvoyer au §10 de ce document pour les idées MA, MB, MC, MD et M1 à M4.

---

## 8. Les risques et leurs parades

| Risque | Ce qui arriverait | Parade | Où |
|---|---|---|---|
| **La base devient triviale.** | La méta pleine du test gagne 99 % (mesuré). | Deux places à l'affluence 0 : +10,5 au plus (mesuré + calcul). La bande ne lit jamais le Dépôt. | T11, MD10 |
| **Un panneau rend la run plus facile.** | Avec la place qu'il ouvre, poser un panneau aiderait. | Une place par panneau, pas par point ; petits panneaux renforcés. Mesuré pour Embouteillage et Patience courte ; estimé pour les trois autres, à mesurer en premier. | §4.4, étape 4a |
| **Les pièces actives ne sont pas mesurables.** | La Feuille de route, le Klaxon d'or, la Mascotte reposent sur des estimations. | Elles valent peu pour le bot ; leur poids réel se lit sur les runs de Guillaume. Si l'une devient la meilleure pièce, on baisse sa recharge. | T3–T5, MD20 |
| **Les gains ne s'additionnent pas.** | La réserve et le Dépôt sauvent les mêmes niveaux. | La simulation conjointe de l'étape 2, avant de fixer les prix. | K9, étape 2 |
| **La verticale paraît courte.** | Plus de force à gagner après 4 heures. | Les profils, les missions et le Service de nuit en V2 ; en réserve, une 3ᵉ pièce lourde ou la + Place de réserve, si la mesure le permet. Question 2 du §9. | §4.2 |
| **Le galon bloque.** | La pièce qui aide à tenir une affluence exige d'y avoir gagné. | Le galon s'obtient un cran plus bas que l'usage de la pièce. | T7, T8 |
| **Le grind.** | Jouer beaucoup paie plus que bien jouer. | Un Dépôt fini et court ; les galons se gagnent une fois ; rien n'oblige à acheter. | T10, T15 |
| **On perd exprès pour une aide.** | Une boucle de « défaites rentables ». | Aucune aide ne dépend d'une défaite ; le Rétroviseur ne rapporte rien ; une défaite au 1ᵉʳ niveau rapporte 0 km. | T10, T17 |
| **Guillaume n'est pas le bot.** | Les chiffres le décrivent mal. | Régler sur son taux par niveau, au premier et au second essai ; repasser à la run par la récurrence niveau par niveau. | §4.3 |
| **L'écran est trop chargé en portrait.** | Le joueur se perd dans les menus. | La V1 n'ajoute à l'accueil que le car et ses places ; le Dépôt et le Rétroviseur sont deux boutons. | §3.4 |
| **Mélanger et la Grue changent dans la 1.0.** | Un rodage qui ne tient plus. | Pas de rodage pour Mélanger ; la Grue rodée attend la réponse de la 1.0. | T9 |
| **Travaux regénère trop souvent.** | Une attente de plus sur téléphone. | Le mesurer à l'étape 4a ; sinon, viser d'autres rues. | T14 |
| **La Tournée du jour devient inéquitable.** | Un ancien joueur gagne grâce à son Dépôt. | Toujours nue. | T13 |
| **La sauvegarde de méta se corrompt.** | Des kilomètres comptés deux fois si l'appli se ferme au bilan. | Une clé à part (`bouchon_meta_v1`) ; les kilomètres s'écrivent avec la clôture de la run (M4-16). | Étape 2 |
| **Les traductions.** | Des dizaines de clés en six langues. | Des icônes, des règles d'une ligne ; la V1 a peu de textes. | Toutes |

---

## 9. Les questions fermées pour Guillaume

Ma recommandation est en gras.

1. **Où valent les deux runs sur trois ?** (Elle reformule Q2, décidée le 29/11/2026.) — **Décidée le 30/11/2026 : (a).**
   - (a) **Au front, l'affluence la plus haute où il gagne encore deux fois sur trois. À l'affluence 0, la Tournée finit vers 70 %.**
   - (b) À l'affluence 0, pour toujours. La force achetée ne s'y sentirait presque pas.
   - (c) Dès la 1ʳᵉ run, puis la base devient plus facile sans plafond : 99 % avec la méta pleine du test (mesuré).

   *Pourquoi (a)* : c'est la seule lecture qui tient les deux phrases de sa demande, « aller plus loin » et « deux sur trois ».
2. **Une verticale resserrée ou longue ?** — **Décidée le 30/11/2026 : resserrée, si chaque run a l'air différente.**
   - (a) **Resserrée : 8 pièces, 1 320 km, complète vers la 15ᵉ run (environ 4 heures). Elle porte le front du bot d'A0 à A2, celui d'un joueur qui apprend vers A4. Au-delà, l'adresse.**
   - (b) Longue, celle d'`economie.md` : une charge qui grandit d'un point par point d'affluence, 31 à 39 runs, un front du bot vers A7. Mais un petit panneau y rapporte plus qu'il ne coûte (K3).
   - (c) Resserrée d'abord, puis une 3ᵉ pièce lourde à haute affluence, si la mesure de l'étape 4a le permet.

   *Pourquoi (a)* : elle tient les 2/3 sans exploit ; (c) reste possible plus tard.

   **Réponse de Guillaume le 30/11/2026 : resserrée, à une condition.** Si c'est court, il faut que ce soit rejouable : chaque partie doit avoir l'air différente, grâce aux objets combinés différemment. Le Dépôt resserré est donc accepté, et la variété des runs devient une exigence. Le catalogue actuel la tient mal :
   - 4 ou 5 reliques de gain, qui changent ce qui rapporte, pas la façon de jouer (§5.13 du plan) ;
   - une seule relique de marge active à la fois (§5.14 du plan) ;
   - les correspondances de reliques à l'étape 7 ; les profils, les missions et la boîte à gants à l'étape 4b.

   Une étude dédiée, la variété des Tournées, dira ce qui doit avancer dans les étapes et comment mesurer que deux runs diffèrent. **Elle est faite** : `../variete/proposition.md`. Elle garde le Dépôt (8 pièces), le car et le reste de cette proposition tels quels, sauf la règle de la Mascotte (T5), changée le 30/11/2026 (question 25 du plan : le choix entre deux reliques de ligne tirées parmi les quartiers de la run). Elle change les reliques de la run (§5.12 à §5.14 du plan). Guillaume a décidé le 30/11/2026 d'avancer à l'étape 3 la correspondance des reliques (ligne 29 du §10), sous la forme d'une règle unique, « la liaison », et les quartiers à l'étape 2 (questions 21 à 23 du plan), une seule marge à la fois et un Deuxième souffle limité à un quartier (question 24). Le sens interdit (ligne 21) reste à l'étape 7 : le sac d'une run, qui suit son décor, ne dépasse pas 15 reliques.
3. **Comment plafonner ce qu'on emporte ?**
   - (a) **Deux places, plus une par panneau posé, deux au plus ; le matériel lourd ne monte qu'à son affluence.**
   - (b) La charge 2 + A, avec des poids (première version, MD7).
   - (c) Trois ou quatre places dès l'affluence 0 (K2).

   *Pourquoi (a)* : (b) rend les petits panneaux rentables ; (c) porte la base vers 75 % (trois pièces : +14,9, mesuré + calcul).
4. **Un 4ᵉ klaxon au Dépôt ?**
   - (a) **Non. Le Sursis, de pointe puis du dernier quartier.**
   - (b) Oui, un klaxon de réserve (MB3).

   *Pourquoi (a)* : un klaxon vaut +16,7 d'un coup (mesuré) ; le Sursis vaut +5,1 puis +9,5 (mesuré + calcul).
5. **Des pièces qui récompensent le beau jeu ?**
   - (a) **Oui : la Feuille de route, le Klaxon d'or, la Mascotte, et le Détour pour le choix.**
   - (b) Non : un Dépôt de filets seulement, plus facile à mesurer avec les bots.

   *Pourquoi (a)* : il trouvait le jeu facile ; une méta d'assurances ne change rien quand on joue bien (K1).
6. **Les profils de départ, quand ?** — **Décidée le 30/11/2026 : (a).**
   - (a) **En V2, à l'étape 4b, avec deux profils en plus de l'Omnibus.**
   - (b) Dès l'étape 4a (K1).
   - (c) À l'étape 7, comme le plan le prévoyait.

   *Pourquoi (a)* : c'est la plus forte convergence des recherches, mais chaque profil demande sa calibration, et la V1 doit rester légère.
7. **Les étoiles de la Tournée** (question 6 du plan, qui recommandait de les verser à la Boutique) :
   - (a) **Aucune étoile : les kilomètres sont la monnaie de la Tournée.**
   - (b) 1 à 3 étoiles par run, au porte-monnaie de la Boutique.

   *Pourquoi (a)* : un bilan à une seule monnaie se lit mieux sur téléphone (K13).
8. **La Tournée du jour avec le Dépôt ?**
   - (a) **Non : toujours nue.**
   - (b) Avec un équipement standard, le même pour tous (PA, `s1a`).

   *Pourquoi (a)* : plus simple, et c'est une épreuve d'adresse pure.
9. **La rampe des niveaux** (§5.1 du plan) :
   - (a) **7 + 5i : des niveaux normaux.**
   - (b) 6 + 5i : des niveaux de respiration, avec une bande plus basse.

   *Pourquoi (a)* : la lecture littérale du plan ne donne que des respirations, et 20 points de réussite en plus à bande égale (mesuré).
10. **Le Service de nuit ?**
    - (a) **En V2, à l'étape 4b, borné à 4 arrêts.**
    - (b) Plus tard.

    *Pourquoi (a)* : c'est le sens le plus littéral d'« aller plus loin », et il ne risque rien.
11. **Où part la Tournée nue ?**
    - (a) **Vers 60 % pour lui, réserve comprise ; environ 2/3 vers la 4ᵉ run.**
    - (b) Deux sur trois dès la 1ʳᵉ run.

    *Pourquoi (a)* : le premier progrès se sent en quelques runs, et sur 5 runs personne ne distingue 60 % de 67 % (écart type de 21 points, calcul).

---

## 10. Le tri des idées

**Les notes.** **Plaisir** : la profondeur des décisions. **Lisib.** : la lisibilité en portrait. **Orig.** : l'originalité. **Vert.** : la réponse à la demande verticale. Ces quatre notes vont de 1 (faible) à 3 (forte). **Garantie** : G, gratuite (« prouvé sans rien » tient). **Coût** : S, M, L. **2/3** : ✓ tient, ~ à surveiller. **Conv.** : le nombre de recherches, sur huit (MA, MB, MC, MD, M1, M2, M3, M4), qui proposent l'idée. Les doublons sont regroupés sur une ligne. Les verdicts tiennent compte de la relecture de Gemini (§12).

| # | Groupe | Idées | Plaisir | Lisib. | Garantie | Coût | Orig. | Vert. | 2/3 | Conv. | Verdict | Raison |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Une monnaie à la distance | MA1, MB1, MD1, MD2, M1-15, M3-1, M4-1, M4-2 | 2 | 3 | G | S | 2 | 3 | ✓ | 6 | **Retenue** : T10 | Chaque run compte. Les échelons sans boutique de MA1 cèdent la place au Dépôt. |
| 2 | Le multiplicateur d'affluence | MD3, M4-4 | 2 | 3 | G | S | 1 | 2 | ✓ | 2 | **Retenue** : T16 | 0,1 par point, pas 0,15. |
| 3 | La prime de record | MD4, M4-5 | 2 | 3 | G | S | 2 | 2 | ✓ | 2 | **Retenue** : T15 | Paie le progrès, points sautés compris. |
| 4 | Un Dépôt fini à prix fixes | MB2, MD5, MD6, M2-10, M4-7, M4-8 | 2 | 3 | G | M | 1 | 3 | ✓ | 4 | **Retenue** : T1–T8 | Pas de piège d'ordre d'achat. Les emplacements de reliques de M2-10 et la remise à zéro de MB2 sont écartés. |
| 5 | Le plafond de ce qu'on emporte | MA3, MA14, MA19, MD7, MD8, M1-1, MC2 | 3 | 3 | G | M | 2 | 3 | ✓ | 4 | **Retenue sous forme de places** : T11 | Une place par panneau, comme l'anneau prêté de MA14 ; les poids de MD7 et MD8 sont écartés (K2, K3). |
| 6 | La cible au front | MC7, MD19, MB7, M2-14, M3-13 | 2 | 3 | G | S | 2 | 3 | ✓ | 5 | **Retenue** : §4 ; **écartés** : les conseils de MB7 et MD19 ; **plus tard** : M3-13 | Le conseil après 3 victoires sur 4 se déclenche 59 % du temps à 2/3 (K6). |
| 7 | La force derrière le défi | MA13, MC1, M1-13, M4-6, M2-14 | 3 | 2 | G | S | 2 | 3 | ✓ | 5 | **Retenue** : galons et matériel lourd (T7, T8, T15) | Bon verrou d'ouverture, mauvais garde-fou. La double monnaie de M1-13 et les jetons de MC1 sont écartés. |
| 8 | Pas de 4ᵉ klaxon : le Sursis | MD9, MD16, M1-4, M3-5, M4-9, MB3 | 3 | 2 | G | S | 2 | 3 | ✓ | 5 | **Retenue** : T6, T7 ; **écartés** : MB3 et le Sursis dès le niveau 4 | Un klaxon (+16,7) est trop gros ; le Sursis dès le niveau 4 en était presque un (K5). |
| 9 | Une place une fois par run | MD15, M4-9 | 3 | 3 | G | S | 2 | 3 | ✓ | 2 | **Retenue** : T1, T8 | +5,3 (mesuré). La place pour toute la run, elle, achète la run. |
| 10 | Une réserve de départ plus riche | M1-3, M3-2, MC2, MB2 | 2 | 3 | G | S | 1 | 2 | ~ | 4 | **Écartée en partie** (Annuler de plus, ticket de reprise au départ) ; **plus tard** (+ Place de réserve) | Le ticket de reprise reste au kiosque (Q3 a, K8) ; les recharges des pièces actives remplacent l'Annuler de plus. |
| 11 | Des tickets au départ | M1-5, M3-3, MB2 | 1 | 3 | G | S | 1 | 1 | ✓ | 3 | **Écartée** | Une pièce passive et faible (+1,5 estimé) (K1). |
| 12 | Les remises du kiosque | M1-5, M3-4, MB2, M4-14 | 1 | 2 | G | S | 1 | 1 | ~ | 4 | **Écartée** | Elles vident le kiosque de sa tension et contredisent Kiosque cher. |
| 13 | Les relances | MA3, MB2, M1-6, M3-4, M2-4 | 2 | 3 | G | S | 1 | 1 | ✓ | 5 | **Retenue** : T2 | Une par run. La relance payante de M2-4 est écartée. |
| 14 | Plus de choix affichés | M1-9, MC5 | 2 | 1 | G | S–M | 1 | 1 | ✓ | 2 | **Plus tard** | Quatre cartes ou trois rues chargent l'écran. |
| 15 | L'information d'avance | M1-8, M3-11, MC13 | 2 | 2 | G | S | 2 | 1 | ✓ | 3 | **Déjà dans le plan** (M1-8, M3-11 partie 1) ; **écartée** (M3-11 partie 2) ; **plus tard** (MC13) | L'accueil montre déjà les quartiers (§3.4 du plan) ; la marge du pari ne se connaît qu'après génération. |
| 16 | Les interrupteurs et le record nu | MA19, MB2, MD18, M4-10, MC8 | 2 | 3 | G | S | 1 | 1 | ✓ | 5 | **Retenue** : T13 | Le panneau « Remise fermée » de MC8 est écarté : le record nu suffit. |
| 17 | La Tournée du jour sans méta | MB21, MD18, M4-13, MC8, M2-18 | 2 | 3 | G | S | 2 | 1 | ✓ | 5 | **Retenue** : étape 5, toujours nue | La règle du jour et le calendrier sans série entrent aussi à l'étape 5. |
| 18 | Le rodage des bonus | MA4, MB4, M2-11 | 3 | 3 | G | S–M | 3 | 2 | ✓ | 3 | **Retenue** : T9, dès l'étape 2 | Automatique et tactique (K14) ; sans tickets (K10). |
| 19 | Les faces et les variantes | M1-2, M4-11, M1-11 | 2 | 2 | G | S–M | 1 | 1 | ✓ | 2 | **Écartées** (M1-2, M4-11) ; **plus tard** (M1-11) | Une seconde couche de règles ; le rodage en tient lieu. |
| 20 | Un objet passe à la run suivante | M1-10, MB6, MC3, MC4, M2-13, M3-6, M3-7, M3-8, MC16 | 3 | 3 | G | S | 2 | 2 | ✓ | 5 | **Retenue** : T20 (V2), une relique ; **écartées** : M3-6, M3-8, MC16, les promotions de MC4 et M3-7 | Pas de consommable : on stockerait au lieu de dépenser. |
| 21 | Bannir du tirage | MA9, MC14, M1-7, M3-9 | 2 | 3 | G | S | 1 | 2 | ✓ | 4 | **Plus tard** (étape 7) | Pas de dilution avant 18 reliques (K15). |
| 22 | Les missions | MB11, MC12, M1-12, M2-16, M3-12, MA17, M2-19 | 3 | 2 | G | S–M | 2 | 2 | ✓ | 6 | **Retenue** : T18 (V2), des compteurs ; **plus tard** : les missions secrètes (M2-19) | La récompense entre dans le tirage ou ouvre un profil ; pas d'appel au solveur (K7). |
| 23 | La collection | MB12, MB10, M2-15, M2-9, M1-19, MA10 | 2 | 2 | G | S | 1 | 1 | ✓ | 4 | **Retenue simplifiée** : T21 (V2) | Deux états, pas quatre ; ni tampons offerts, ni tampons de mise (K4, K11). |
| 24 | Rejouer sa défaite | MB14, MC11 | 3 | 3 | G | S | 3 | 1 | ✓ | 2 | **Retenue** : T17, en V1 | Le savoir comme progression ; sans kilomètres (K10). |
| 25 | Le bilan en cérémonie | MB20, M2-17, M3-15, M2-8 | 2 | 3 | G | S–M | 2 | 1 | ✓ | 3 | **Retenue** : T23 | Simple en V1, complet en V2. |
| 26 | La tension et le soulagement | MB18, M2-7 | 2 | 3 | G | S | 2 | 1 | ✓ | 2 | **Retenue** : §5.1, étape 2 | Sans ticket pour le danger. |
| 27 | La fin qui s'emballe | MB19, M1-14, M2-5 | 3 | 3 | G | S–M | 2 | 2 | ✓ | 3 | **Retenue** : T22 (V2), 4 arrêts | Bornée, pour finir (K7). |
| 28 | Les deux écoles et le compteur | MB15, MB16, M2-1 | 3 | 2 | G | S–M | 3 | 1 | ✓ | 2 | **Retenue** : les deux écoles ; le compteur devient la prime de convoi | Une prime qui s'ajoute, plafonnée, au lieu du multiplicateur (K10, K11). |
| 29 | Les correspondances de reliques | MB17, M2-2 | 3 | 2 | G | M | 2 | 1 | ✓ | 2 | **Plus tard** (étape 7) | Une seule version, une fois les reliques de gain réglées. |
| 30 | La maîtrise recharge la poche | M2-3 | 3 | 2 | G | S–M | 2 | 2 | ~ | 1 | **Retenue** : T3, T4 | La réponse de K1 : des pièces qui paient le beau jeu. Non mesurable par les bots ; plafonnée. |
| 31 | Les offres à double tranchant | M2-6, MC15 | 2 | 2 | G | S–M | 2 | 1 | ~ | 2 | **Écartée** (M2-6) ; **plus tard** (MC15) | La rue bouchée et le pari du plan font déjà ce travail. |
| 32 | La valise de service | M2-4 | 1 | 2 | G | S | 1 | 1 | ✓ | 1 | **Écartée** | Un coffre-surprise : du hasard de sortie, façon machine à sous. |
| 33 | Les profils de départ | MA7, MB8, MC6, M1-16, M2-12, M3-14, M3-10 | 3 | 2 | G | M | 2 | 1 | ~ | 6 | **Retenue** : T19 (V2), deux profils ; **M3-10 écartée** | Avancés de l'étape 7 à l'étape 4b (K1). M3-10 biaise le tirage sans le dire. |
| 34 | Les raccourcis | MA12, M1-17, M3-16, MB8 | 2 | 3 | G | S | 1 | 1 | ✓ | 4 | **Plus tard** ; la barre au pouce de M3-16 est **retenue** pour l'interface (étape 2) | Utile seulement si les runs sont trop longues (question 4 du plan). |
| 35 | L'aide après les défaites | MA6, MB5, MC9, MC10 | 2 | 3 | G | S | 2 | 2 | ~ | 3 | **Plus tard**, en réglage facultatif | Pas la priorité pour un joueur qui trouve le jeu facile. |
| 36 | Le hub dessiné | MA8, MB13, M1-18, M2-20 | 2 | 2 | G | M | 2 | 1 | ✓ | 4 | **Plus tard** | Un hub coûte cher en dessin ; un écran sobre d'abord. |
| 37 | Les voyants et les stages | MA5, MA11 | 3 | 2 | G | S–M | 3 | 2 | ~ | 1 | **Plus tard**, à l'étape 6 | Les voyants rendent en partie l'indice retiré de la Tournée : à essayer sur Guillaume. |
| 38 | Le récit | MA15, MA16 | 2 | 2 | G | S–M, L | 2 | 1 | ✓ | 1 | **Plus tard** (MA15) ; **écartée** (MA16) | Des textes en six langues ; MA16 est un chantier L. |
| 39 | Les cosmétiques et le puits final | MA18, MB9, MD17, M1-20, M4-12 | 1 | 3 | G | S | 1 | 1 | ✓ | 5 | **Retenue** : T12, sans palier ; **plus tard** : MA18, MB9 ; **écartées** : M1-20, M4-12 | Le compteur reste un record (K11). |
| 40 | Les promotions | MA2 | 2 | 2 | G | S | 2 | 2 | ✓ | 1 | **Écartée** | Le Dépôt donne déjà le choix de l'ordre. |
| 41 | Les règles de l'économie | MD10, MD11, MD12, MD20, M4-3, M4-15, M4-16 | – | – | G | S | – | – | ✓ | 2 | **Retenues** | La marge et jamais la bande ; le mesurable d'abord ; la rampe courte ; la télémétrie ; rien de converti ; une sauvegarde à part. |
| 42 | Les corrections des panneaux | MD13, MD14 | – | – | G | S | – | – | ✓ | 1 | **Retenues** : T14 | Vérifiées en partie (§4.4). |

**Le bilan du tri.** Sur 148 idées, regroupées en 42 lignes :
- **26 lignes retenues**, en tout ou en partie : 1 à 9, 13, 16 à 18, 20, 22 à 28, 30, 33, 39, 41 et 42. S'y ajoute la barre au pouce de la ligne 34 ;
- **15 lignes pour plus tard**, en tout ou en partie : 6, 10, 14, 15, 19, 21, 22, 29, 31, 34 à 39 ;
- **4 lignes écartées en entier** : 11, 12, 32 et 40. Des parties sont écartées dans 17 autres lignes : 4 à 8, 10, 13, 15, 16, 19, 20, 23, 28, 31, 33, 38 et 39.

---

## 11. Les sources

### 11.1 Les sources vérifiées pour cette proposition

Un agent a rouvert chacune de ces pages le 30/11/2026, à ma demande. Je donne ce que la page soutient, en mes mots. « Partiel » signale ce qu'elle ne soutient pas.

- **[V1]** Siliconera, *How to increase Grasp in Hades 2*, 9 mai 2024. Le nombre d'Arcanes équipées dépend de l'Emprise, qu'on monte en dépensant de la Psyché. **Partiel** : la page ne donne ni le départ ni le maximum. Le wiki Fextralife donne un départ à 10 ; le maximum de 30 n'a été trouvé sur aucune page ouverte. https://www.siliconera.com/how-to-increase-grasp-in-hades-2/
- **[V2]** Wiki Fextralife, *Mirror of the Night* (*Hades*). Chaque talent a une variante, et on ne peut pas utiliser les deux. Le Défi de la mort coûte 30, 500 puis 1 000 Ténèbres. https://hades.wiki.fextralife.com/Mirror+of+the+Night
- **[V3]** Inverse, entretien avec Greg Kasavin sur le mode Dieu, 11 août 2021. 20 % de résistance au départ, +2 % par mort, 80 % au plus, activable à tout moment ; un héros plus solide plutôt que des ennemis plus faibles. https://www.inverse.com/gaming/hades-god-mode-interview
- **[V4]** RPG Site, *Hades Pact of Punishment*, 25 septembre 2020. La Chaleur est liée à l'arme ; chaque nouveau point redonne des récompenses de boss ; sauter de la Chaleur 0 à 5 fait perdre celles des points 1 à 4. https://rpgsite.net/feature/10287-hades-pact-of-punishment-heat-modifiers-and-how-to-maximize-your-rewards
- **[V5]** Wiki *Dead Cells* (wiki.gg), *Boss Stem Cells*. Cinq cellules, chacune gagnée en battant un boss final avec les précédentes actives ; chacune réduit les soins, relève la forge, multiplie les cellules gagnées et relève le niveau des objets. La 5ᵉ se gagne contre le Géant. https://deadcells.wiki.gg/wiki/Boss_Stem_Cells
- **[V6]** Wiki *Dead Cells* (wiki.gg), *Runes and upgrades*. La fiole de soin, une fois débloquée, coûte 5, 50, 150 puis 300 cellules. https://deadcells.wiki.gg/wiki/Runes_and_upgrades
- **[V7]** Wiki *Vampire Survivors*, *PowerUps*. Le remboursement rend tout, à un arrondi près ; un bonus au maximum peut être désactivé. Le prix vaut le prix de base × (rangs possédés + 1), plus des frais partis de 20 pièces, qui montent d'environ 10 % par rang acheté. https://vampire.survivors.wiki/w/PowerUps
- **[V8]** Wiki *Slay the Spire* (wiki.gg), *Ascension*. 20 niveaux cumulatifs, par personnage ; battre le boss de l'acte 3 au niveau N ouvre le niveau N + 1. https://slaythespire.wiki.gg/wiki/Ascension
- **[V9]** Wikipédia (anglais), *Into the Breach*. Après une défaite, on peut renvoyer un pilote, qui garde son expérience. **Partiel** : la page ne parle pas du cas de la victoire. https://en.wikipedia.org/wiki/Into_the_Breach
- **[V10]** Wiki *Desktop Dungeons* (QCF), *Shop Spawn*. Jusqu'à 7 vetos sur les objets des boutiques : 4 par les défis des guildes, 3 achetés ; les boutiques du jour les ignorent. http://www.qcfdesign.com/wiki/DesktopDungeons/index.php?title=Shop_Spawn
- **[V11]** Balatro Wiki, *Jokers*. La plupart des Jokers verrouillés affichent leur condition ; Mr. Bones s'ouvre après 5 runs perdues ; un Joker jamais vu reste « non découvert ». https://balatrowiki.org/w/Jokers
- **[V12]** Balatro Wiki, *Endless Mode*. Après l'Ante 8, on continue pour le record ; les exigences montent très vite et débordent à l'Ante 39. https://balatrowiki.org/w/Endless_Mode
- **[V13]** SuperCheats, *Hoplite achievements and unlockable prayers*, 25 octobre 2017. Certaines prouesses ouvrent des prières, qui deviennent ensuite disponibles aux sanctuaires (*shrines*). https://www.supercheats.com/iphoneipad/hoplite/8570/achievements-and-unlockable-pr/
- **[V14]** Kivetz, Urminsky et Zheng, *The Goal-Gradient Hypothesis Resurrected*, *Journal of Marketing Research* 43, 2006, résumé de Columbia. Dans un programme « dix cafés achetés, un offert », les achats accélèrent près du but ; une carte de 12 cases avec 2 tampons offerts se remplit plus vite qu'une carte de 10. https://business.columbia.edu/faculty/research/goal-gradient-hypothesis-resurrected-purchase-acceleration-illusionary-goal
- **[V15]** Zagal, Björk et Lewis, *Dark Patterns in the Design of Games*, 2013, version des auteurs. Le grinding est un piège temporel, qui récompense le temps passé plus que l'adresse ; le jeu « sur rendez-vous » impose ses horaires. https://gup.ub.gu.se/file/101018
- **[V16]** Brendon Bigley, *Good Sudoku is a roguelike*, 14 septembre 2020. La technique du joueur, enseignée par les indices, est la vraie progression. https://medium.com/from-the-aether/good-sudoku-is-a-roguelike-11dcc2e92baa
- **[V17]** Josh Bycer, *The Pitfalls of Meta Game Design*, Game Developer, 16 juin 2015. La méta doit être une « cerise sur le gâteau » ; il critique les jeux dont la difficulté dépend de la méta plutôt que de l'adresse. **Partiel** : les mots « grind » et « améliorations achetées » ne sont pas de lui. https://www.gamedeveloper.com/design/the-pitfalls-of-meta-game-design
- **[V18]** Teddy et Kenny Lee, *Rogue Legacy Design Postmortem*, GDC 2014, diapositives. La permanence pour rendre la mort amusante ; Charon prend l'or à chaque run ; chaque achat renchérissait toutes les autres compétences, une solution que les auteurs jugent mauvaise. https://media.gdcvault.com/GDC2014/Presentations/Lee_Teddy_Rogue_Legacy_Design.pdf

### 11.2 Les sources reprises des recherches, sans les rouvrir

Les chercheurs disent les avoir ouvertes ; je ne l'ai pas refait. Elles ne portent aucun choix central.
- *Balatro*, les jeux de cartes : `recherche_ludique.md`, source [5].
- *Spelunky 2*, les tunnels : `recherche_meta.md`, source [77].
- *Hades*, le récit qui réagit à chaque run : `recherche_meta.md`, source [102].
- *Monster Train*, les cadres de maîtrise : `recherche_meta.md`, source [48].

Les liens de Gemini (`gemini/`) sont des redirections opaques ; je ne m'appuie sur aucun d'eux.

### 11.3 Les sources internes

- `mesures.md` : la base, la patience, la place, la bande (§2 à §9), et les données de ses 1 000 runs, reprises pour mes calculs.
- `economie.md` : son modèle, son Dépôt, ses durées (§1, §2, §5).
- `plan.md` : §1, §3, §4.3, §5, §7, §9, §10.
- `faisabilite.md` : les familles (a), (b), (c) et les briques B1 à B16.
- Les recherches `recherche_meta.md`, `recherche_ludique.md`, `recherche_mobile_puzzle.md`, `gemini/m1` à `m4`, `s1a`, `s1b`, et la critique `gemini/critique_proposition.md`.

---

## 12. La relecture de Gemini

Gemini a relu la première version de ce document (`gemini/critique_proposition.md`, points K1 à K15). J'ai jugé chaque point sur les chiffres de `mesures.md` et d'`economie.md`.

| Point | Verdict | La raison, en une ligne |
|---|---|---|
| **K1** Un Dépôt d'assurances | **Retenu en partie** | Quatre pièces sur huit paient le beau jeu ou le choix (T2 à T5) ; le Billet, le Sursis dès le niveau 4, la Sonde, la Bourse, le Repentir et la + Place de réserve sortent ; deux profils arrivent à l'étape 4b, pas 4a, faute de calibration. |
| **K2** La charge 2 + A | **Retenu en partie** | La charge devient deux places, plus une par panneau posé. Mais pas 3 ou 4 places dès A0 : trois pièces de base donnent +14,9 (mesuré + calcul), soit environ 75 %. |
| **K3** Les petits panneaux rentables | **Retenu en partie** | Une place par panneau, et Kiosque cher et Correspondances renforcés ; la règle se teste marche par marche. Mais « 60 → 65 % à la run 5 » compare deux états du Dépôt : à 3 rangs, `economie.md` donne 66,5 % à A0 contre 64,6 % à A1. |
| **K4** La surcharge en portrait | **Retenu** | Une V1 resserrée (Dépôt, car, panneaux et galons, Rétroviseur) ; le reste en V2 ou plus tard ; tailles revues (4a : M–L ; 4b : L). |
| **K5** Le Sursis II dominé | **Retenu** | Retiré ; prix aplatis : la pièce la plus chère (320 km) coûte 3 à 4 runs au front (modèle). |
| **K6** La calibration | **Retenu en partie** | ±15 est un écart type, pas un intervalle à 95 % ; on calibre sur le taux par niveau, mais en repassant à la run niveau par niveau, car la formule à taux unique surestime de 6 à 8 points (mesuré). Le tableau des six est retiré (59 % de conseils à 2/3, calcul). |
| **K7** Le déterminisme | **Retenu** | Mélanger rodé retiré ; Travaux regénère si la marge manque (B2) ; missions sans solveur ; Service de nuit borné à 4 arrêts. |
| **K8** Q3 et la Sonde | **Retenu en partie** | Le ticket de reprise reste au kiosque seul (Q3 a). La Sonde quitte le Dépôt parce qu'elle était un non-choix ; mais « incertain » n'est pas un défaut, c'est la sonde du plan (§5.7). |
| **K9** L'additivité | **Retenu** | Les gains mesurés sont pris sans réserve ; l'étape 2 simule réserve et Dépôt ensemble ; le « 61 % » est retiré. |
| **K10** Les incitations perverses | **Retenu** | Le Rétroviseur ne paie plus ; la prime de convoi est plafonnée ; le rodage ne paie pas de tickets. Une cascade reste un risque choisi : il n'y a pas d'horloge. |
| **K11** Les réflexes F2P, *Balatro* | **Retenu en partie** | Tampons offerts, paliers à 10 000 km, changement de mission compté et tampons de mise retirés ; le multiplicateur devient une prime qui s'ajoute. Les 8 niveaux restent (question 4 du plan). |
| **K12** Les arrondis | **Retenu en partie** | Jalons et durées corrigés, annexe à 4 décimales. Mais p = 0,741 pour une run sur deux est juste ; seul le point 4 de l'ancienne annexe l'associait à 49,6 %. |
| **K13** Quatre monnaies | **Retenu en partie** | Les galons et le rodage ne sont pas des monnaies. Les étoiles de la Tournée deviennent une question ouverte (question 7 du §9), avec ma recommandation : aucune. |
| **K14** Le rodage tardif | **Retenu** | Il arrive à l'étape 2, s'active seul, et ses variantes sont tactiques. |
| **K15** Le sens interdit prématuré | **Retenu** | Plus tard, à l'étape 7, si le catalogue dépasse 18 reliques. |

**Ce que Gemini juge bon et que je garde** : la mesure avant le code, la garantie « prouvé sans rien », les kilomètres à la distance, un Dépôt fini à prix fixes, le Rétroviseur, les deux écoles Sobre et Convoi, la Tournée nue et la Tournée du jour nue, la question Q2 reposée.

---

## Annexe : la méthode des calculs

Les scripts étaient jetables, hors du dépôt. Voici de quoi les refaire.

1. **La formule de run.** Pour 8 niveaux à p par niveau et k défaites permises : P = Σ_{j=0..k} C(7 + j, j) · p⁸ · (1 − p)ʲ, vérifiée contre la queue binomiale à 10⁻¹² près. Elle redonne le tableau du §4.3 du plan : 38,3 %, 49,6 %, 67,8 %, 79,4 % et 93,0 % pour p = 0,70, 0,74, 0,80, 0,84 et 0,90 à 3 klaxons. Les seuils, à 4 décimales : une run sur deux, p = 0,7414 ; 60 %, p = 0,7745 ; deux sur trois, p = 0,7963 ; quatre sur cinq, p = 0,8424. La base mesurée (49,6 %) correspond à p = 0,7401.
2. **La machine à états sur les parties mesurées.** Je repars des comptes écrits pour `mesures.md` : pour chaque run et chaque niveau, les victoires de l'anticipateur sur 200 parties, au niveau de base et avec une place de plus (le même `LevelDef`). Un essai tire une partie sans remise dans l'urne du niveau. L'état est (défaites prises, Sursis restant, dépanneuses restantes).
   - Une défaite prend le Sursis s'il en reste un et si le niveau est couvert (8 pour le Sursis de pointe ; 7 et 8 pour le dernier quartier), sinon un klaxon.
   - Une dépanneuse s'ouvre après une défaite : les essais suivants de ce niveau tirent dans l'urne « une place de plus ».
   - **Deux vérifications.** Un Sursis valable dès le niveau 1 redonne exactement 4 klaxons : 66,3 %, comme `mesures.md`. Une dépanneuse donne +5,3, comme `mesures.md` (§4.2).
3. **Le tableau du §4.4.** 400 runs, communes à la base (bande 0,70–0,80) et à la bande 0,60–0,70, avec les mêmes graines. Embouteillage prend les niveaux 1, 2, 4, 5 et 7 dans la bande basse. Patience courte retire une défaite permise.
4. **Le modèle de cette proposition**, calculé exactement par récurrence sur (niveau, défaites restantes, charges de la réserve, dépanneuses, Sursis, premier ou second essai). Toutes ses entrées sur les bonus sont des estimations :
   - p = 0,7023 par niveau, pour que la Tournée nue fasse 60 % avec la réserve ; sans réserve, 38,9 % (`economie.md` : 39,1 %) ;
   - la réserve, d'après `economie.md` (§2.2) : une partie perdue est rattrapée par un Annuler avec la probabilité 0,15, puis par le bonus tiré (0,15), puis par la + Place (0,40) ;
   - la Dépanneuse multiplie l'échec par 0,45 pour les essais suivants du niveau ; les Sursis sont exacts ;
   - la Feuille de route et le Klaxon d'or rendent chacun un Annuler de plus avec la probabilité 0,7 [estimation] ; la Mascotte et le Détour multiplient l'échec par 0,98 et 0,99 [estimation] ;
   - les panneaux : Embouteillage retire 0,07 aux niveaux 1, 2, 4, 5 et 7 ; Patience courte retire une défaite permise ; Travaux multiplie l'échec par 1,68 sur trois niveaux ; Kiosque cher le multiplie par 1,09 ; Correspondances retire 0,02 partout [estimations, pour les trois derniers] ;
   - le car : 2 places, plus une par panneau posé, deux au plus ; le Sursis du dernier quartier à partir d'A4, la seconde Dépanneuse à partir d'A6 ;
   - pour chaque affluence, le meilleur jeu de panneaux de ce total, et les meilleures pièces qui tiennent dans le car.
5. **Les trajectoires.** 400 joueurs, 80 runs chacun. Le joueur joue l'affluence la plus haute où le modèle lui donne au moins 62 %. Il tente le galon suivant dès qu'il a 60 % du prix de la pièce qu'il ouvre. Chaque run est tirée au hasard dans le modèle ; on crédite les kilomètres, la prime de record, puis on achète dans l'ordre du catalogue.
6. **Le joueur humain.** Au second essai sur un même niveau, l'échec est multiplié par 0,6 [hypothèse `economie.md`]. À p = 0,7401, 0,7745 et 0,7963, la réussite passe de 49,6 à 55,8 %, de 60,0 à 65,5 % et de 66,7 à 71,6 % (calcul).
7. **La précision d'une mesure.** L'écart type d'une proportion sur n essais vaut √(r(1 − r)/n). Pour une part de runs gagnées à r = 2/3 : 21 points sur 5 runs, 15 sur 10, 9 sur 30 ; l'intervalle à 95 % est 1,96 fois plus large. Pour un taux par niveau à 0,80 sur 80 premiers essais : 4,5 points, soit ±9 à 95 % (calcul).
8. **Le conseil après 3 victoires sur 4.** Pour un joueur à 2/3 : 4 × (2/3)³ × (1/3) + (2/3)⁴ = 48/81, soit 59 % (calcul).
9. **Les kilomètres d'une défaite.** La loi du niveau où meurt la run, à p uniforme, multipliée par les kilomètres des niveaux franchis : 29,6 km à 49,6 %, 31,3 km à 60 % (calcul).
