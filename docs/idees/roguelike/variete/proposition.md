# La variété des Tournées : la proposition

Le 30/11/2026, Guillaume a accepté une méta-progression resserrée, d'environ 15 runs (question 14 du plan), **à une condition** : « si c'est court, il faut que ce soit rejouable, et donc que chaque partie ait l'air différente (grâce aux différents objets combinés différemment) ». Ce document dit comment le tenir. Il pose d'abord une mesure de la variété, puis propose un catalogue d'objets, et dit ce qui doit avancer dans les étapes du plan.

**Ce qui est fixé, et ne se rouvre pas ici** : deux runs sur trois au front d'affluence (Q13) ; le Dépôt de 8 pièces et les places du car (`../meta/proposition.md`) ; la Tournée du jour nue ; pas de 4ᵉ klaxon ; les profils de départ à l'étape 4b (Q18, décidée ; voir la question 25).

**Comment lire les renvois.**
- **§5.12, §7…** sans autre précision renvoient à `../plan.md`. **T1 à T23** sont les éléments de la méta (`../meta/proposition.md`). **B1 à B16** sont les briques de `../faisabilite.md`.
- **C, G** : les idées de `../recherche_claude.md` et `../recherche_gemini.md`. **MB** : `../meta/recherche_ludique.md`. **M2-x** : `../meta/gemini/m2_elements_ludiques.md`. **K…** : la critique de Gemini sur la méta. **J1 à J…** : la critique de Gemini sur ce document (§10).
- `gemini/v1_propositions.md` : les propositions d'objets de Gemini pour cette étude. `gemini/v2_critique.md` : sa critique de ce document.
- `outils/` : l'exemple des bots, les scripts et leurs sorties (`outils/README.md`).

**Comment lire les chiffres.**
- **(mesuré)** : les bots, sur la **v0.3.2** (code inchangé depuis le commit `13fdef8`), Mac M1 Max. 400 runs × 7 décors × 8 niveaux, 200 parties de l'anticipateur par niveau et par variante : **76 800 mesures** (`outils/resultats_mesures.txt`). Plus 200 runs de quartiers « purs », niveaux de base seuls (`outils/resultats_mesures_purs.txt`).
- **(mesuré + calcul)** : une réussite de run recomposée niveau par niveau sur ces mesures, comme dans `../meta/mesures.md` (une défaite coûte un klaxon et fait rejouer le niveau ; essais indépendants).
- **(calcul)** : un calcul exact, sans simulation.
- **(modèle)** : le modèle du tirage (`outils/modele_variete.py`). Il joue des choix de reliques sur les niveaux mesurés. Les tickets des reliques de style et la valeur des outils pour un humain y sont des **estimations**.
- **[estimation]** : personne ne l'a mesuré.

Tous les chiffres « bot » sont ceux de l'**anticipateur**, qui regarde deux coups plus loin. Pour Guillaume, ce sont des repères, pas des prédictions (§4.3 du plan).

---

## 1. En bref

- **La mesure.** « Aucune option prise plus de 75 % du temps » repère un choix évident, pas deux runs qui se ressemblent. Je mesure surtout **la distance de main** : entre deux Tournées qui se suivent, la part des reliques tenues en fin de run qui ne sont pas communes. Seuil : **0,5 en moyenne**, et moins de 10 % des paires sous 0,25 (§2).
- **Le diagnostic.** Avec le catalogue du plan (4 reliques de gain, 3 de marge, une seule marge active), on finit presque chaque run avec la même main : distance **0,13** pour la politique mixte, et le même ensemble de reliques dans **100 %** des runs gagnées (modèle). Ce qu'on combine ne change que ce qui rapporte, et vaut la même chose dans chaque run.
- **La proposition : une ligne par quartier.** Chaque quartier a deux reliques : une **relique de gain** qui paie ce qu'il montre (des bus, des groupes, une barrière, des garages, sept couleurs) et un **outil** qui change ce qu'on y fait. **Le sac d'une run suit son décor** : les reliques communes, plus les lignes de ses trois quartiers. Une **correspondance**, règle unique, paie deux reliques de ligne qui se croisent sur un même départ (§5).
- **Ce que le modèle en dit.** Distance de main **0,55** pour la politique mixte (0,13 avec le plan), **0,81** pour la prudente (0,48). Même ensemble de lignes : **10 %** des runs gagnées (100 %). Ces conclusions tiennent quand on change les estimations du modèle (§6).
- **Ce que les bots ont mesuré** (§4) :
  - les quartiers changent ce qu'on voit (7,2 bus par niveau aux Écoles contre 2,5 ; 12,3 groupes en Gare contre 4,6) ; à bande égale, ils changent aussi un peu la difficulté : de 39,7 % (Marché) à 54,4 % (Stade) pour une run faite d'un seul quartier, d'où **un décalage de bande par quartier** ;
  - **une relique de ligne vaut 2,7 à 2,9 fois plus dans son quartier** qu'ailleurs. Sauf la Navette du personnel (1,4) : les garages sont dans presque toute la rampe. D'où **les garages réservés à la Zone d'activités** ;
  - **une place de plus vaut presque deux fois plus selon le quartier** : +0,082 par niveau en Gare, +0,158 en Zone d'activités ;
  - **séparer les groupes** d'un niveau déjà prouvé le laisse gagnable dans 8 000 cas sur 8 000, et aide (+0,07 à +0,11 par niveau) ; **lever les barrières** ne change rien pour le bot (−0,015 à 0,000) ;
  - **une vraie synergie** : sur un quartier de Gare, Billets séparés et une place de plus valent ensemble **+21,3 points** de réussite de run, contre +18,5 pour la somme. C'est une raison de garder **une seule marge à la fois** ;
  - le **Deuxième souffle** du plan vaut un klaxon entier : +16,6 points. Limité à un quartier, il vaut +9 à +12.
- **Ce qui avance** (§7) : les quartiers à l'étape 2, avec la méta (question 21) ; les lignes et la correspondance à l'étape 3 (questions 22 et 23). Les profils restent à l'étape 4b ; la Mascotte devient une relique de ligne au choix et sert de profil léger (question 25).
- **Le coût** : 9 reliques nouvelles et une règle, environ 20 clés de texte, à la place des 4 ou 5 reliques de gain prévues. Rien dans le solveur ni le moteur.

---

## 2. La mesure de la variété, posée avant le catalogue

### 2.1 Ce que « avoir l'air différente » veut dire

Une Tournée montre trois choses au joueur :
- **le décor**, que le tirage impose : les trois quartiers, la règle de l'heure de pointe, les véhicules et les mécaniques des niveaux ;
- **la main**, qu'il compose : les reliques qu'il tient, la réserve, les pièces du car ;
- **le jeu**, ce qu'il fait de l'un et de l'autre : les rues prises, les paris, les bonus dépensés.

Le décor change tout seul, par le tirage. La main ne change que si le catalogue le permet. C'est elle que vise la condition de Guillaume : « grâce aux différents objets combinés différemment ».

### 2.2 Pourquoi le critère du plan ne suffit pas

Le plan demande qu'aucune option ne soit prise plus de 75 % du temps où elle est proposée (§7.5). Ce critère repère un choix évident. Il ne dit pas que deux runs diffèrent :
- sept reliques prises chacune 60 % du temps passent le critère ;
- mais avec neuf récompenses par run, on finit chaque run avec presque les mêmes cinq.

### 2.3 Les mesures retenues

| # | Mesure | Ce qu'elle compte | Seuil | Ce qu'elle ne voit pas |
|---|---|---|---|---|
| **V1** | **La distance de main** | Entre deux runs qui se suivent, la distance de Jaccard entre les reliques tenues en fin de run : 0 pour la même main, 1 pour deux mains sans relique commune. | moyenne **≥ 0,5** ; moins de **10 %** des paires sous 0,25 | Deux mains différentes qui se jouent pareil. |
| **V2** | **Le même ensemble de lignes** | Parmi les runs gagnées, la part de l'ensemble de lignes le plus fréquent. Une ligne, c'est une famille de reliques (§5). | **≤ 25 %** | L'ordre des choix. |
| **V3** | **Les lignes effectives** | Le nombre de lignes « comme si elles étaient jouées à parts égales » : l'inverse de la somme des carrés des parts de la ligne principale. | **≥ 3** | Une ligne jouée de deux façons. |
| **V4** | **La valeur qui dépend du décor** | Pour chaque relique de ligne, ce qu'elle rapporte dans son quartier, divisé par ce qu'elle rapporte ailleurs. Compté sur les niveaux livrés. | **≥ 2** | Ce que l'humain en fait. |
| **V5** | **La synergie réelle** | Pour une paire d'objets, le gain des deux ensemble moins la somme des gains seuls, en tickets ou en réussite de run. | **> 0** pour au moins une paire de chaque ligne ; aucune paire qui achète la run | Le plaisir d'un gros coup. |
| **V6** | **Le choix évident** (le critère du plan, gardé) | La part du temps où une relique est prise quand elle est proposée. | **≤ 75 %** pour la politique gloutonne et la mixte | La variété : c'est un garde-fou. |

**Plusieurs politiques, pas une.** Une seule politique de choix mesure la politique, pas le catalogue. Le modèle (§6) en fait tourner cinq :
- le **glouton** : les tickets seuls (c'est la politique du plan, §7.5) ;
- le **prudent** : la réussite de run seule ;
- le **mixte** : un point de réussite vaut deux tickets [estimation] ;
- le **joueur de ligne** : le mixte, qui préfère compléter une ligne ;
- le **hasard**, comme repère.

Les seuils V1 à V3 valent pour le mixte et le prudent. V6 vaut pour le glouton et le mixte : le prudent prend toujours une marge quand il en voit une.

### 2.4 Ce que le calcul dit de la taille du catalogue

- **Combien de reliques passent dans une run.** 7 récompenses de 2 reliques et une option sûre, plus 2 kiosques qui en montrent 2 : **18 cartes de relique** au plus. Le joueur en garde 3 à 7 selon sa politique (modèle, §6).
- **Le piège du petit catalogue.** Si le sac compte à peine plus de reliques qu'on n'en prend, chaque run finit avec presque tout. Avec les 7 reliques du plan et une seule marge active, on tient au plus 5 reliques sur les 5 possibles.
- **La règle de pouce** (calcul). Deux mains de k reliques tirées au hasard parmi N en ont en moyenne k²/N en commun, tant que k reste loin de N. Pour k = 5 :

  | N | Reliques communes | Distance de main |
  |---|---|---|
  | 7 (le plan) | presque 5 : on tient tout | proche de 0 |
  | 12 | 2,1 | 0,74 |
  | 16 | 1,6 | 0,82 |
  | 24 | 1,0 | 0,89 |

  Il faut donc **au moins deux fois plus de reliques dans le sac d'une run que de reliques tenues**, soit 10 à 12.
- **Ce que je n'en tire pas.** Gemini propose 30 à 34 objets (`gemini/v1_propositions.md`, §5). Ce serait 60 à 70 clés de texte de plus, en six langues. Je cherche la variété ailleurs : dans la valeur qui dépend du décor (V4). Un catalogue de 16 reliques, dont le sac d'une run garde 10 à 12, suffit si ce qu'on prend dépend des quartiers tirés.

### 2.5 Ce qui est mesuré, ce qui est modélisé

- **Mesuré** (bots) : la réussite de l'anticipateur sur chaque niveau, avec ou sans une place de plus, avec ou sans ses groupes, avec ou sans ses barrières ; les véhicules et les mécaniques livrés ; la preuve des niveaux allégés (§4).
- **Mesuré + calcul** : les réussites de run, recomposées sur ces niveaux.
- **Modélisé** : tout ce qui suppose un choix, soit V1, V2, V3, V6 et la part de V5 comptée en tickets. Les bots ne choisissent pas de relique, ne comptent pas de tickets et ne jouent aucun bonus.
- **[estimation]** : les tickets des reliques de style (la part des départs en cascade, des véhicules qui repartent vite, des niveaux tenus au par), et la valeur pour un humain des objets que les bots ne jouent pas (une Grue, un Aimant, une information).

---

## 3. Les deux groupes d'objets

### 3.1 Le critère

- **Change la façon de jouer** : l'objet change ce qu'on voit sur le plateau ou ce qu'on a en main, donc les coups qu'on cherche. Deux runs qui diffèrent par ces objets diffèrent à l'œil.
- **Ne change que ce qui rapporte** : l'objet paie des tickets ou des kilomètres pour une chose que le joueur faisait déjà. Le plateau et la main restent les mêmes.
- **Le cas mixte.** Une relique de gain change ce que l'on cherche à bien faire, et la rue qu'on choisit (C8 : « avec Gros porteurs, on choisit la rue riche en bus »). Elle ne se voit à l'œil que si le décor lui donne prise : une relique qui paie les bus, dans un quartier de bus. C'est la base de la proposition (§5).

La famille vient de `../faisabilite.md`, §2 : (a) avant la génération, (a′) morsure jusqu'au par, (b) marge, (c) verbe nouveau.

### 3.2 Le classement

| Objet | Où | Famille | Groupe | Pourquoi |
|---|---|---|---|---|
| Les quartiers | §5.12 | (a) | **jeu** | Ils changent les véhicules et les mécaniques (mesuré, §4.1). |
| L'heure de pointe | §5.9 | (a) | **jeu** | Une règle annoncée, préparée toute la run. |
| Les allures, la Rue chargée | §5.8, §5.10 | (a) | jeu, peu visible | Elles changent la difficulté, presque pas l'aspect. |
| Une couleur de moins | §5.8 | (a) | jeu, peu visible | Le générateur recale : elle change le genre, pas la force (`../meta/mesures.md`, §5). |
| Embouteillage, Correspondances (le panneau) | §5.15 | (a) | jeu | Des allures plus chargées ; deux couleurs groupées de plus. |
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
| Sobriété, Rotation, Covoiturage, Gros porteurs | §5.13 | – | **rapporte** ; mixte avec un décor | |
| Les kilomètres, le multiplicateur, la prime de record, les galons | T10, T15, T16 | – | rapporte (méta) | |

### 3.3 Ce que le classement montre

- **Le plan a beaucoup d'objets de jeu, presque tous dans le décor.** Les quartiers, l'heure de pointe, le pari et les panneaux changent la façon de jouer. Mais ce sont des tirages ou des réglages, pas des objets qu'on combine.
- **Dans la main, ce qui change la façon de jouer est rare** : la réserve, les marges, le rodage. Et les marges ne se combinent pas : une seule est active.
- **Ce qu'on combine ne change que ce qui rapporte.** Les quatre reliques de gain du plan paient en tickets. Elles se combinent entre elles (les deux écoles), mais elles ne disent rien du décor : la même relique vaut à peu près la même chose dans chaque run.
- **La conséquence.** Pour que des objets combinés différemment fassent des runs différentes, il faut **attacher les objets de la main au décor** : que leur valeur dépende du quartier tiré. Le décor change alors la main, et la main change le jeu.

---

## 4. Ce que mesurent les bots

**La méthode** (annexe). Chaque run de 8 niveaux est générée dans le témoin (la rampe du plan, §5.1, bande 0,70–0,80) et dans chacun des six quartiers, avec la même graine de niveau. Un quartier, ce sont les paramètres du §5.12 posés sur la rampe, au plus deux mécaniques par niveau. Une run à trois quartiers se recompose ensuite à partir des niveaux mesurés : niveaux 1 à 3, 4 à 6, puis 7 et 8. Aucun niveau de secours sur les 33 600 niveaux de base générés.

### 4.1 Les quartiers changent ce qu'on voit

| Quartier | Ce qui change, par niveau (mesuré) |
|---|---|
| Témoin (la rampe) | 2,5 bus, 17 voitures ; 1,3 garage ; 4,6 groupes ; 0,4 barrière ; 54 cases ; 5,4 couleurs |
| **Écoles** | **7,2 bus**, 9,7 voitures |
| **Vieille ville** | **40 cases** au lieu de 54 ; 11,8 voitures |
| **Zone d'activités** | **1,9 garage** (3,5 % des garages perdus en silence), 7,5 voitures de garage ; ni groupe ni barrière |
| **Gare** | **12,3 groupes** ; pas de barrière |
| **Marché** | **7 couleurs**, **24,2 voitures**, 1,4 bus |
| **Stade** | **une barrière** à chaque niveau ; pas de groupe |

Le par, lui, ne bouge presque pas : de 4,1 à 4,3 places selon le quartier (mesuré). Le décor change le plateau, pas la marge.

### 4.2 Le décor change aussi un peu la difficulté

| Quartier | Anticipateur moyen | Dans la bande ± 0,05 | Réussite de run, 8 niveaux de ce quartier, 3 klaxons |
|---|---|---|---|
| Témoin | 0,757 | 51 % | 48,9 % ± 0,7 |
| Écoles | 0,768 | 49 % | 51,6 % ± 0,7 |
| Vieille ville | 0,779 | 46 % | 54,1 % ± 0,7 |
| Zone d'activités | 0,764 | 56 % | 52,0 % ± 0,7 |
| Gare | 0,727 | 49 % | **40,8 %** ± 0,8 |
| Marché | 0,721 | 52 % | **39,7 %** ± 0,7 |
| Stade | 0,775 | 51 % | **54,4 %** ± 0,7 |

(mesuré, puis mesuré + calcul pour la run)

- **Le générateur recale, mais pas tout.** L'anticipateur moyen reste à ± 0,04 du témoin. Sur 8 niveaux, ces écarts s'accumulent : 15 points entre le Marché et le Stade.
- **Sur une vraie Tournée, trois quartiers se compensent.** Sur les 120 décors possibles (trois quartiers parmi six, dans l'ordre), la réussite va de **40,8 %** (Marché, Gare, Zone) à **54,5 %** (Vieille ville, Zone, Stade), avec un écart type de **3,2 points** entre décors (mesuré + calcul).
- **La parade : un décalage de bande par quartier.** Relever la bande de la Gare et du Marché d'environ 0,03, baisser celles de la Vieille ville et du Stade d'environ 0,02 : ce sont les écarts mesurés de l'anticipateur moyen [estimation : à vérifier par une seconde mesure]. Le critère : chaque quartier à ± 5 points du témoin.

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

(mesuré, puis mesuré + calcul)

La Place de dépannage du plan est donc déjà un objet dont la valeur dépend du décor : elle vaut 1,8 fois plus au Stade qu'en Gare. En Gare, les groupes bloquent autrement qu'une place pleine.

### 4.4 Lever une mécanique : les groupes oui, les barrières non

On prend le niveau généré et prouvé, puis on retire ses barrières, ou on fait voyager seuls les passagers de ses groupes. On le prouve à nouveau (300 000 nœuds) et on le mesure.

| Levée | Niveaux | Prouvés gagnables | Perdus | Inconnus | Gain par niveau | Avec une place de plus | Interaction |
|---|---|---|---|---|---|---|---|
| **Sans barrières** | 8 000 | 7 999 | 0 | 1 | **−0,015 à 0,000** | +0,15 à +0,16 | +0,004 à +0,017 |
| **Groupes séparés** | 8 000 | **8 000** | 0 | 0 | **+0,074 à +0,112** | +0,20 à +0,22 | **+0,024 à +0,035** |

(mesuré ; les fourchettes vont d'un quartier à l'autre)

- **Les barrières ne gênent pas le bot.** Les lever ne l'aide pas : une barrière ferme des coups, mais elle protège aussi des leurres (`gen::barred_decoys`). Une relique qui lève les barrières ne serait pas une aide. Je ne la propose pas.
- **Séparer les groupes aide**, et la preuve a tenu partout. Gemini craignait qu'un groupe séparé après coup ne casse la preuve : un passager monterait plus tôt dans un véhicule entamé (`gemini/v1_propositions.md`, §3). Ce n'est arrivé sur aucun des 8 000 niveaux. C'est un constat, pas une preuve : le code de run doit garder la re-preuve, et regénérer en cas d'échec (B2).
- **La synergie mesurée.** Sur un quartier de Gare entier, Billets séparés vaut +9,1 points de réussite de run, une place de plus +9,4, et **les deux ensemble +21,3**, au lieu de 18,5 pour la somme (mesuré + calcul). Les groupes et une place pleine bloquent ensemble ; lever l'un rend l'autre plus utile. C'est V5, en réussite de run. C'est aussi une marge qui s'empile : d'où la règle « une seule marge à la fois » (§5.4).

### 4.5 Le Deuxième souffle vaut un klaxon

| Le pardon d'une défaite | Gain de réussite de run |
|---|---|
| pour toute la run (le plan, §5.14) | **+16,6 pts** |
| dans le 1ᵉʳ quartier | +9,7 |
| dans le 2ᵉ quartier | +11,9 |
| dans le 3ᵉ quartier | +9,2 |

(mesuré + calcul, sur des décors tirés au hasard)

Le Deuxième souffle du plan, tiré dans la run, est le 4ᵉ klaxon que la question 16 écarte au Dépôt (+16,7, `../meta/mesures.md`, §6). Le modèle le confirme : la politique prudente le prend **96 %** du temps où il est proposé. Limité au quartier où on le prend, il vaut autant qu'une Place de dépannage.

### 4.6 Ce que paient les reliques de ligne (V4)

Les tickets se comptent sur les niveaux livrés : une relique qui paie un bus parti plein paie autant de fois qu'il y a de bus, puisque tout part à la victoire.

| Relique (règle proposée) | Dans son quartier | Ailleurs | Rapport |
|---|---|---|---|
| Gros porteurs : 1 ticket par bus | 7,2 (Écoles) | 1,4 à 2,5 | **× 2,9** |
| Voyage en famille : 1 par groupe, 6 au plus | 6,0 (Gare) | 0 à 2,2 | **× 2,7** |
| Ouvreur : 3 par barrière levée | 3,0 (Stade) | 0 à 1,1 | **× 2,7** |
| Jour de marché : 1 par couleur, niveaux à 7 couleurs | 7,0 (Marché) | 0 | **seulement là** |
| Navette du personnel : 1 par voiture de garage | 7,5 (Zone) | 5,2 à 5,4 | **× 1,4** : sous le seuil |

(mesuré, tickets par niveau)

**La Navette échoue** parce que la rampe met des garages presque partout. Dans le modèle, elle devient le choix évident : prise **97 à 100 %** du temps où elle est proposée. La parade est au §4.7.

### 4.7 Les quartiers « purs »

Une seconde mesure (200 runs, niveaux de base seuls) donne à chaque quartier **sa seule mécanique** : les garages ne restent qu'en Zone d'activités ; la Gare n'a que ses groupes, le Stade que sa barrière ; les Écoles, le Marché et la Vieille ville n'en ont aucune.

- **La Navette ne paie plus qu'en Zone** (mesuré : 0 voiture de garage ailleurs). Les cinq lignes passent V4.
- **Les quartiers se distinguent mieux.** La distance entre les deux quartiers les plus proches, sur ce que le joueur voit, passe de 0,19 à 0,28 sur une échelle de 0 à 1 (mesuré ; échelle et calcul dans `outils/analyse_variete.py`).
- **La difficulté bouge autrement.** De 45,4 % (Gare) à 59,3 % (Vieille ville) pour une run d'un seul quartier ; de 45,1 % à 59,6 % selon le décor, écart type 3,1 points (mesuré + calcul). Le décalage de bande par quartier reste nécessaire.
- **Le prix.** Un décor « Écoles, Marché, Vieille ville » n'aurait aucune mécanique de la campagne. L'heure de pointe, elle, en garde toujours une.

**Je recommande un entre-deux** : **les garages réservés à la Zone d'activités**, le reste de la rampe inchangé. C'est ce que fait le modèle (§6). La seconde mesure montre l'effet sur les garages ; l'effet sur la difficulté de cet entre-deux n'est pas mesuré [estimation : entre les deux tableaux].

---

## 5. La proposition : une ligne par quartier

### 5.1 Le principe en cinq règles

1. **Chaque quartier a sa ligne.** Une ligne, ce sont deux reliques : une **relique de gain**, qui paie ce que le quartier montre, et un **outil**, qui change ce qu'on y fait. La Vieille ville n'a pas de ligne : c'est le quartier du décor seul.
2. **Le sac suit le décor.** Le sac d'une run contient les **reliques communes** (trois de style, trois marges) et **les lignes de ses trois quartiers** : 10 à 12 reliques. Une relique de la Gare ne sort pas dans une run sans Gare. Le décor annoncé à l'accueil dit donc ce qu'on pourra construire.
3. **Les reliques de ligne paient au départ** : un bus, un groupe qui monte, le véhicule qui lève une barrière, une voiture de garage, la première couleur à partir. Une relique de ligne paie **au plus 5 tickets par niveau**, une relique commune **au plus 3**.
4. **La correspondance**, une règle et une ligne de texte : **un départ qui fait payer deux reliques de ligne rapporte 2 tickets de plus**, 6 au plus par niveau. Un bus qui lève une barrière, avec Gros porteurs et l'Ouvreur ; une voiture de garage qui emporte un groupe, avec la Navette et Voyage en famille. Les paires possibles dépendent des quartiers tirés : elles changent d'une run à l'autre.
5. **Les garages sont réservés à la Zone d'activités** (§4.7), et chaque quartier a un décalage de bande (§4.2).

**Pourquoi la correspondance ne joue qu'entre reliques de ligne.** Covoiturage, qui paie les départs en cascade, croise toutes les autres reliques. Avec une correspondance ouverte à toutes, il devient le partenaire universel : pris 97 % du temps où il est proposé sans plafond, 87 % encore avec le plafond de 3 tickets (modèle). Réservée aux lignes, la correspondance suit le décor.

### 5.2 Les lignes

| Quartier | Relique de gain | Outil | L'outil, pour la preuve |
|---|---|---|---|
| **Écoles** | **Gros porteurs** : un bus parti plein rapporte 1 ticket (2 dans le plan) | **Grue à bus** : une Grue de plus au début du quartier des Écoles ; elle ne soulève qu'un bus | (b). L'état après la Grue est à vérifier à l'étape 0, comme pour toute Grue (plan, §4.2). |
| **Gare** | **Voyage en famille** : un groupe qui monte rapporte 1 ticket | **Billets séparés** : dans le quartier suivant, les groupes voyagent seuls. Il compte comme une marge (§5.4). | Une levée : le niveau est prouvé à nouveau ; 8 000 sur 8 000 l'ont été (§4.4). |
| **Stade** | **Ouvreur** : le départ qui lève une barrière rapporte 3 tickets | **Supporters** : lever une barrière recharge 1 Annuler, une fois par niveau ; 3 Annuler au plus en réserve | (b), comme le Klaxon d'or (T4). |
| **Zone d'activités** | **Navette du personnel** : une voiture de garage partie pleine rapporte 1 ticket | **Plan du gardien** : chaque garage montre ses trois prochaines voitures, au lieu d'une | Une information : rien ne change pour la preuve. Les bots voient déjà tout. |
| **Marché** | **Jour de marché** : dans un niveau à 7 couleurs, le premier départ de chaque couleur rapporte 1 ticket | **Double aimant** : l'Aimant fait monter deux couleurs | (b) : deux Aimants de suite, un état que le modèle représente (`queue_order`). |
| **Vieille ville** | – | – | – |

**Pourquoi pas de levée des barrières** : elle n'aide pas (§4.4). **Pourquoi Supporters** : il paie le geste propre au Stade, servir la couleur de la barrière, par un bonus plutôt que par des tickets. **Pourquoi le Plan du gardien** : c'est la seule information cachée du jeu (« on voit la couleur de la suivante », brief) ; la montrer change la façon de jouer sans toucher au niveau.

### 5.3 Les reliques communes

- **Le style** : les deux écoles du plan restent. **Sobriété** et **Rotation** pour les Sobres, **Covoiturage** pour les Convois. Gros porteurs quitte les Convois : il devient la relique des Écoles. La **prime de convoi** reste une règle de base.
- **Les marges** : **Place de dépannage**, **Annulation offerte**, **Deuxième souffle**.
- Le catalogue complet : **16 reliques**, dont 10 à 12 au sac d'une run.

### 5.4 Les marges : une à la fois

- **La règle du plan reste** : une seule relique de marge active à la fois.
- **Billets séparés compte comme une marge.** Avec une place de plus sur le même quartier, il dépasse la somme des deux (+21,3 contre +18,5, §4.4). La règle empêche ce cumul.
- **Les autres outils de ligne ne comptent pas.** La Grue à bus, Supporters et le Double aimant passent par un bonus : ils sont bornés par la réserve. Le Plan du gardien n'est qu'une information.
- **Le Deuxième souffle ne vaut plus que pour le quartier où on le prend** : +9 à +12 points au lieu de +16,6 (§4.5).
- **Ce que ça coûte en réussite** : avec la politique prudente, 57,6 % au lieu de 60,6 % pour la même proposition sans cette règle (modèle). La bande se règle de toute façon tirage compris (§7.5 du plan).

### 5.5 Les archétypes et les synergies

**Un archétype, c'est une ligne et une école.** Les lignes viennent du décor, l'école du style du joueur : « les bus en cascade » (Écoles et Convois), « les groupes au par » (Gare et Sobres), « les garages lus à l'avance » (Zone, Plan du gardien et Navette)… Cinq lignes et deux écoles font dix archétypes. Le décor en ouvre deux ou trois par run.

**Les synergies réelles** (V5) :

| Paire | Ce qui se passe | Mesuré ou modélisé |
|---|---|---|
| Billets séparés et une place de plus, en Gare | +21,3 au lieu de +18,5 | **mesuré + calcul** ; c'est pourquoi la règle les sépare |
| Gros porteurs et l'Ouvreur (Écoles et Stade) | un bus qui lève une barrière : correspondance | modèle |
| Gros porteurs et Voyage en famille (Écoles et Gare) | un bus qui part avec un groupe à bord | modèle |
| La Navette et l'Ouvreur (Zone et Stade) | une voiture de garage qui lève une barrière | modèle |
| Jour de marché et Voyage en famille (Marché et Gare) | la première couleur à partir emporte un groupe | modèle |
| Grue à bus et Gros porteurs | sortir le bus enfoui pour le faire partir plein | [estimation] |
| Plan du gardien et la Navette | ordonner les sorties de garage trois voitures à l'avance | [estimation] |
| Double aimant et Jour de marché | un Aimant fait partir deux couleurs d'un coup | [estimation] |
| Supporters et la Feuille de route (Dépôt) | deux recharges d'Annuler, plafonnées à 3 | [estimation] |
| La Mascotte et le décor | une relique de ligne de départ, choisie parmi les quartiers tirés | règle |

**Les anti-synergies à éviter** :
- **une marge qui s'empile** sur un même quartier : la règle « une à la fois » (§5.4) ;
- **un partenaire universel** : la correspondance réservée aux lignes (§5.1) ;
- **une relique qui paie partout** : V4 ≥ 2, les garages réservés à la Zone (§4.7) ;
- **une levée qui efface le quartier** : Billets séparés fait disparaître ce qui distingue la Gare. C'est un choix du joueur, pas un défaut, mais il réduit le décor qu'il voit.

### 5.6 Deux Tournées qui se suivent

Une illustration, pas une mesure. Même joueur, même car (Dépanneuse et Feuille de route), deux runs d'affilée.

| | **Mardi soir** | **Mercredi midi** |
|---|---|---|
| **Le décor** | Écoles, Gare, Stade. Heure de pointe : « deux couleurs en groupes ». | Marché, Zone d'activités, Vieille ville. Heure de pointe : « 4 places ouvertes ». |
| **Ce qu'on voit** | Des bus partout au 1ᵉʳ quartier ; des voyageurs par deux et par trois ; une barrière par niveau à la fin. | Sept couleurs et des voitures en nombre ; deux garages qui crachent ; puis des grilles serrées. |
| **La Mascotte** | Gros porteurs. | Jour de marché. |
| **Ce qu'il prend** | Voyage en famille avant la Gare : un bus qui part avec un groupe déclenche la correspondance. L'Ouvreur pour le Stade. Annulation offerte comme marge. | Double aimant au niveau 2 : avec sept couleurs, l'Aimant vide deux véhicules. Plan du gardien et la Navette avant la Zone. Sobriété pour la Vieille ville et l'heure de pointe à 4 places. |
| **Ce qu'il fait** | Il prend les rues riches en bus, sert la couleur de la barrière tôt, garde sa + Place pour l'heure de pointe. | Il lit les garages trois voitures à l'avance, garde une place libre, parie une place dans les grilles étroites. |
| **Sa main à la fin** | Gros porteurs, Voyage en famille, Ouvreur, Annulation offerte. | Jour de marché, Double aimant, Plan du gardien, Navette du personnel, Sobriété. |

Aucune relique commune : la distance de main vaut 1. Avec le catalogue du plan, les deux mains auraient eu au moins Gros porteurs, Covoiturage et Sobriété en commun.

---

## 6. Ce que le modèle en dit

### 6.1 Le plan et la proposition

2 000 Tournées par catalogue et par politique, sur les niveaux mesurés, garages réservés à la Zone (`outils/resultats_modele.txt`).

| Catalogue | Politique | Réussite | Reliques tenues | V1 : distance de main | V1 : paires sous 0,25 | V2 : même ensemble de lignes | V3 : lignes effectives | V6 : la plus prise quand proposée |
|---|---|---|---|---|---|---|---|---|
| **Le plan** | glouton | 49,0 % | 3,8 | 0,09 | 64 % | 100 % | 1,8 | Gros porteurs 94 % |
| | **mixte** | 64,1 % | 5,0 | **0,13** | 61 % | **100 %** | 1,5 | Gros porteurs 87 % |
| | **prudent** | 63,1 % | 3,0 | **0,48** | 21 % | **56 %** | 1,4 | Deuxième souffle 96 % |
| | hasard | 57,3 % | 4,9 | 0,24 | 34 % | 100 % | 2,0 | Rotation 41 % |
| **La proposition** | glouton | 48,4 % | 4,3 | 0,51 | 9 % | 9 % | 2,9 | Gros porteurs 91 % |
| | **mixte** | 59,5 % | 5,8 | **0,55** | 4 % | **10 %** | 2,9 | Gros porteurs 85 % |
| | **prudent** | 57,6 % | 2,8 | **0,81** | 1 % | **9 %** | 7,0 | Deuxième souffle 87 % |
| | hasard | 54,2 % | 6,6 | 0,67 | 1 % | 5 % | 5,0 | Sobriété 40 % |

(modèle, sur des niveaux mesurés)

- **V1 et V2 passent largement** pour les deux politiques visées. Le plan échoue : la politique mixte finit chaque run gagnée avec le même ensemble de lignes.
- **V3 passe pour la prudente (7,0), pas tout à fait pour la mixte (2,9).** Les deux reliques Sobres sont dans chaque sac : « sobre » devient la ligne principale d'une run gagnée sur deux. Si la mesure de l'étape 3 le confirme, on retire Rotation des communes pour l'ajouter à une ligne, ou on ne compte que les lignes de quartier.
- **V6 échoue, dans le plan comme dans la proposition.** Avec deux reliques par offre, la meilleure dans son contexte gagne presque toujours. Ce sont des réglages de prix et de plafonds, sur des tickets que le modèle estime : ils se règlent à l'étape 3, sur les tickets comptés dans les parties (B10).
- **La réussite baisse un peu** (59,5 % au lieu de 64,1 % pour la mixte) : le Deuxième souffle limité et la marge unique. La bande se règle de toute façon tirage compris.

### 6.2 Les autres versions essayées

| Version (politique mixte) | V1 | V2 | V6 | Ce qu'elle montre |
|---|---|---|---|---|
| Les mêmes 16 reliques dans **un sac unique** | 0,57 | 12 % | Covoiturage 82 % | Le sac qui suit le décor ne sert pas tant V1 que l'histoire : le décor annonce ce qu'on construira. Les deux passent ; je garde le sac du décor pour sa lisibilité (question 22). |
| **Les garages de la rampe partout** | 0,54 | 8 % | Navette 97 % | La Navette devient le choix évident (§4.6). |
| **La correspondance entre toutes les reliques** | 0,55 | 10 % | Covoiturage 87 % | Le partenaire universel (§5.1) : la variété ne bouge pas, mais une relique commune devient le choix évident. |
| **Une marge générale plus Billets séparés** | 0,58 | 11 % | Gros porteurs 84 % | La variété est la même ; la réussite monte de 59,5 % à 62,2 %. |

### 6.3 La sensibilité aux estimations

Avec une part de départs en cascade de 0,10 ou 0,30 au lieu de 0,20, et avec la valeur des outils doublée ou mise à zéro, la proposition garde **V1 entre 0,51 et 0,83** et **V2 entre 6 % et 14 %** ; le plan reste entre 0,09 et 0,56, et entre 51 % et 100 % (modèle, 1 000 Tournées par réglage, `outils/resultats_modele.txt`). **La conclusion ne dépend pas de ces estimations.**

### 6.4 Les limites du modèle

- **Les bots ne choisissent rien.** Les politiques sont des règles simples ; un humain lit le décor et planifie.
- **Les tickets des reliques de style sont estimés** : la part des départs en cascade, des véhicules repartis en deux coups, des niveaux tenus au par.
- **Les outils sont comptés pour un humain** [estimation : 1 à 2 points de réussite dans leur quartier] ; pour les bots, ils ne valent rien.
- **Le kiosque est simplifié** : une relique parmi deux, achetée si elle vaut quelque chose ; les prix ne sont pas joués.
- **Les tickets de base et la monnaie ne sont pas comptés** : la variété ne dépend que de ce qu'on tient.

---

## 7. Ce qui avance dans les étapes

### 7.1 La règle : la variété arrive avec la méta, et l'étape 3 la tient entière

- Le compteur des « 15 runs » démarre à l'étape 2, avec le Dépôt et les kilomètres. Guillaume y joue ses 10 Tournées de test.
- Le plan dit qu'on peut **s'arrêter après l'étape 3** : elle donne « déjà une Tournée complète » (§8 du plan). La variété doit donc y être entière, et se mesurer dès l'étape 3. Elle ne peut pas attendre l'étape 4b.

### 7.2 Le catalogue, étape par étape

| Étape | Le décor (tiré) | La main : ce qui change la façon de jouer | La main : ce qui rapporte | Le sac d'une run |
|---|---|---|---|---|
| **1** | – (les quartiers dès l'étape 1, si question 21 c) | 4 cartes : Place de secours, Une couleur de moins, Un point de patience, Rue chargée | – | 3 cartes parmi 4 |
| **2** | **6 quartiers, 3 par run** (question 21) | la réserve (3ᵉ bonus parmi Aimant, Mélanger, Grue) ; 2 marges (Annulation offerte, Deuxième souffle) ; sonde, ticket de reprise ; 5 pièces du Dépôt ; le rodage | les tickets et leurs primes | 2 marges, le kiosque |
| **3** | + l'heure de pointe (environ 6 règles), 3 allures, le pari et 2 contrats | **+ 5 outils de ligne**, la Place de dépannage : **3 marges, 5 outils** | **+ 5 reliques de ligne, 3 de style, la correspondance** | **10 à 12 reliques sur 16** |
| **4a** | + 5 panneaux | + 2 pièces lourdes | les galons, le multiplicateur | idem |
| **4b** | + le quartier Arrêt de car, si la 1.0 met le banc dans le mode infini | + l'outil du banc ; 2 profils | + la relique du banc, 2 de style (*Place nette*, *Effet domino*, MB15), entrées par les missions | 12 à 14 reliques sur 20 ou 21 |
| **7** | | | les cartes dorées par paire (MB17), si Guillaume veut des combinaisons nommées | |

**Ce que le décor offre à lui seul, à l'étape 3** : 120 décors ordonnés (calcul : 6 × 5 × 4) et environ 6 règles d'heure de pointe, soit environ 720 départs annoncés. Deux runs de suite tombent sur les mêmes trois quartiers une fois sur 20 (calcul).

### 7.3 Ce que je propose d'avancer

| Élément | Aujourd'hui | Proposé | Pourquoi | Coût |
|---|---|---|---|---|
| Les six quartiers | étape 3 | **étape 2** (question 21) | Le décor est l'objet de jeu le moins cher : des paramètres, une icône, une ligne. Il change ce qu'on voit sans toucher au solveur. | S : des jeux de paramètres, la relecture du livré (B2), un décalage de bande par quartier, 12 clés de texte |
| Les lignes et le sac du décor | 4 ou 5 reliques de gain, étape 3 | **5 lignes, étape 3** (question 22) | C'est ce qui fait suivre le décor à la main. | S par relique (B12) ; 9 reliques nouvelles, 18 clés |
| La correspondance | étape 7 | **étape 3**, une règle unique (question 23) | La synergie réelle, sans une carte par paire. | S : un compteur sur le journal de run ; 1 clé |
| La Mascotte | une relique de gain de départ | **une relique de ligne au choix, parmi les quartiers tirés** | Un profil léger dès l'étape 3 (question 25). | rien de plus |

### 7.4 Ce qui reste où il est

- **Les profils de départ restent à l'étape 4b** (Q18, décidée). Un profil change la valeur des objets ; avec les lignes, chaque profil serait « une ligne de départ ». Mais chacun demande sa calibration (moins de 5 points d'écart avec l'Omnibus). La Mascotte en tient lieu à l'étape 3 (question 25).
- **Les missions restent à l'étape 4b.** Elles ajoutent au tirage la ligne du banc et deux reliques de style : de 16 à 20 ou 21 reliques. Le sac d'une run grandit d'autant, et la variété se remesure.
- **La boîte à gants reste à l'étape 4b, et doit passer V1.** Elle pousse la run suivante vers la même relique : la distance de main baisse. Gemini fait la même remarque (`gemini/v1_propositions.md`, §6). Sa règle « pas deux fois de suite la même » limite l'effet ; on le mesure avec elle.

---

## 8. Ce que ça change au plan

Le plan est révisé le 30/11/2026 :
- **§1** : la réponse à la condition de Guillaume, et les trois questions à décider (21, 22, 23).
- **§5.12** : les quartiers, avec les garages réservés à la Zone, le décalage de bande par quartier et les mesures du §4.
- **§5.13** : les reliques de ligne et de style, le sac du décor, la correspondance, les plafonds.
- **§5.14** : une marge à la fois, Billets séparés compris ; le Deuxième souffle limité à un quartier.
- **§7** : les quartiers à l'étape 2 si Guillaume le veut ; à l'étape 3, les lignes, la correspondance et les critères de variété des bots ; à l'étape 4b, la boîte à gants mesurée ; à l'étape 7, les cartes dorées.
- **§8** : le risque « les runs se ressemblent ».
- **§9.3** : les questions 21 à 25.
- **§10** : les verdicts de C8 et C15.

`../meta/proposition.md` renvoie ici (§1 et question 2 du §9). Le Dépôt, le car, l'affluence et le reste de la méta ne changent pas.

---

## 9. Les risques et leurs parades

| Risque | Ce qui arriverait | Parade | Où |
|---|---|---|---|
| **Une relique de ligne paie partout.** | Elle devient le choix évident. | V4 ≥ 2, compté sur les niveaux livrés avant d'écrire la relique ; les garages réservés à la Zone. | §4.6, étape 3 |
| **Les marges s'empilent.** | Une run qui tire Place de dépannage et Billets séparés pour la Gare s'achète un quartier. | Une marge à la fois, levée comprise ; la bande réglée avec le tirage. | §5.4, étape 3 |
| **Le décor change la difficulté.** | Une run « Marché, Gare, Zone » est plus dure de 14 points qu'une run « Vieille ville, Zone, Stade ». | Un décalage de bande par quartier, mesuré ; chaque quartier à ± 5 points du témoin. | §4.2, étape 2 ou 3 |
| **Les textes.** | 9 reliques, une règle et 6 quartiers : environ 30 clés, 180 lignes en six langues. | Une ligne par règle, le lexique du jeu (rue, bus, groupe, barrière, garage, couleur). Deux fois moins que les 30 objets de Gemini. | toutes |
| **L'écran en portrait.** | La main devient illisible. | Les reliques en icônes ; l'étiquette « +1 Gros porteurs » au gain ; « Correspondance +2 » quand deux reliques paient le même départ. | étape 3 |
| **La Tournée du jour.** | Une relique qui toucherait la génération donnerait des niveaux différents selon les choix. | Aucune relique de ligne ne touche la génération : les outils agissent après elle, et le sac suit le décor du jour, fixé par la date. Le décalage de bande dépend du quartier, pas des choix. | étape 5 |
| **Les bots ne jouent pas les outils.** | La Grue à bus, le Double aimant, Supporters et le Plan du gardien n'ont pas de valeur mesurée. | Les lire sur les Tournées de Guillaume ; les plafonner. | étape 3 |
| **Une levée casse la preuve.** | Un niveau aux groupes séparés deviendrait perdu. | Toujours prouver à nouveau, et regénérer en cas d'échec (B2) ; aucun cas sur 8 000. | étape 3 |
| **La boîte à gants refait la même run.** | La distance de main baisse. | Pas deux fois la même relique ; V1 mesurée avec elle. | étape 4b |
| **Le modèle se trompe sur les tickets.** | Les parts de cascades et de rotation sont estimées. | Les compter sur les parties des bots dès que B10 existe. La conclusion tient quand on les change (§6.3). | étape 3 |
| **« Sobre » écrase les lignes.** | V3 à 2,9 pour la politique mixte. | Retirer une relique Sobre des communes si l'étape 3 le confirme. | §6.1 |

---

## 10. Les relectures de Gemini

### 10.1 L'appel 1 : ses propositions, et ce que j'en garde

Gemini a reçu le catalogue et les contraintes du jeu, rien d'autre (`gemini/v1_propositions.md`).

| Sa proposition | Verdict | Raison |
|---|---|---|
| Cinq mesures : archétypes, distance visuelle, divergence tactique, super-additivité, pivot | **En partie** | La distance et la super-additivité deviennent V1 et V5. La divergence tactique demande des bots spécialisés qui n'existent pas. Le pivot est couvert par V4, qui se mesure sur les niveaux livrés. |
| Les **Itinéraires**, objets (a) qui orientent les rues suivantes, un actif à la fois | **Écartés** | Le générateur recale : ils changent l'aspect sans aider. Et ils font dépendre les rues des choix, contre la Tournée du jour. Le sac du décor fait le même travail sans toucher à la génération. |
| **Badge de péage** (une barrière demande un départ de moins), **Clé de barrière** | **Écartés** | Lever les barrières n'aide pas le bot (§4.4). |
| **Billet individuel** (des groupes séparés), avec sa mise en garde sur la preuve | **Retenu**, en Billets séparés | Sa crainte ne s'est pas vérifiée sur 8 000 niveaux ; la re-preuve reste dans le code. |
| **Rétroviseur de dépôt** (voir tout le garage) | **Retenu**, en Plan du gardien | Le nom est pris par T17. |
| **Double électroaimant**, **Grue poids lourd** | **Retenus**, en Double aimant et Grue à bus | |
| **Plan de ville** (3 rues et leur par avant de choisir) | **Écarté** | Il faut générer les rues pour connaître leur par : pas de fil en WASM, plusieurs dixièmes de seconde sur téléphone (§5.10 du plan). |
| **Banc pliable** (un banc sur chaque rue) | **Plus tard** | C'est la relique « banc partout » du plan (§5.17), à mesurer comme +1 place. |
| **Balance de pari**, **Stationnement alterné**, **Sonde embarquée**, **Bourse de fret**, **Peinture fraîche**, **Rétro-compteur**, **Borne horodateur**, **Chronotachygraphe**, **Prime de terminus**, **Mégaphone de quai**, **Réservoir auxiliaire** | **Écartés pour l'étape 3** | Ils ne tiennent pas au décor (V4) ou ajoutent de la marge partout. Certains peuvent entrer par les missions (étape 4b). |
| 30 à 34 objets pour la sortie | **Écarté** | 16 reliques suffisent si la valeur dépend du décor (§2.4) ; le coût en textes double. |
| 5 profils, dont 2 dès la run 1 | **Écarté** | Q18 est décidée ; la Mascotte en tient lieu (question 25). |
| Correspondances conçues dès la création des objets, avec un badge d'école | **Retenu**, sous la forme de la règle unique | |
| La boîte à gants fait baisser la variété | **Retenu** | V1 mesurée avec elle à l'étape 4b. |
| 1 Itinéraire, 1 Marge et 3 reliques visibles au plus | **En partie** | Une marge à la fois, oui. Pas d'emplacements limités pour les autres : le sac du décor borne déjà la main. |
| Repères de catalogue (*Balatro* 150 Jokers, *Slay the Spire* environ 70 cartes par personnage…) | **Non utilisés** | Gemini dit lui-même que plusieurs chiffres sont incertains ; aucun choix n'en dépend. |

### 10.2 L'appel 2 : sa critique de ce document

Voir `gemini/v2_critique.md`. Les points J1 et suivants sont jugés ci-dessous.

(à compléter après l'appel 2)

---

## 11. Les questions fermées pour Guillaume

Elles prennent la suite des questions du plan : 21 à 25. Ma recommandation est en gras.

21. **Les quartiers, à quelle étape ?**
    - (a) **À l'étape 2, avec la méta : les six quartiers, les garages réservés à la Zone, un décalage de bande par quartier.**
    - (b) À l'étape 3, comme prévu.
    - (c) Dès l'étape 1, la Tournée nue.

    *Pourquoi (a)* : le compteur des 15 runs démarre à l'étape 2. Le décor ne coûte presque rien, et ses écarts de difficulté se corrigent par la bande (§4.2). (c) mêlerait deux réglages à l'étape 1 : la bande sur Guillaume et l'écart entre quartiers.
22. **Les reliques de l'étape 3 : des lignes, ou le catalogue du plan ?**
    - (a) **Cinq lignes de deux reliques, une par quartier, et six reliques communes ; le sac d'une run suit son décor.**
    - (b) Les mêmes reliques, dans un sac unique pour toutes les runs.
    - (c) Le plan : 4 ou 5 reliques de gain en deux écoles, 3 marges.

    *Pourquoi (a)* : (a) et (b) passent V1 et V2 ; (c) donne la même main à presque chaque run (distance 0,13, modèle). Je préfère (a) à (b) pour la lisibilité : le décor annoncé à l'accueil dit ce qu'on pourra construire.
23. **Les correspondances, quand et sous quelle forme ?**
    - (a) **À l'étape 3, une règle unique : un départ qui fait payer deux reliques de ligne rapporte 2 tickets de plus, 6 au plus par niveau.**
    - (b) À l'étape 7, des cartes dorées par paire (MB17), comme prévu.
    - (c) Les deux : la règle à l'étape 3, quelques cartes dorées nommées à l'étape 7.

    *Pourquoi (a)* : une ligne de texte au lieu de six à huit cartes, et les paires possibles changent avec le décor. (c) reste ouverte si Guillaume veut des combinaisons nommées.
24. **Les marges, avec les lignes ?**
    - (a) **Une marge à la fois, Billets séparés compris ; le Deuxième souffle ne vaut que pour le quartier où on le prend.**
    - (b) Une marge générale, plus Billets séparés à côté.
    - (c) Le Deuxième souffle pour toute la run, comme dans le plan.

    *Pourquoi (a)* : Billets séparés et une place de plus se renforcent (+21,3 au lieu de +18,5, mesuré + calcul) ; (b) fait monter la réussite de 2,7 points sans plus de variété (modèle). (c) tire un 4ᵉ klaxon dans la run (+16,6, mesuré + calcul).
25. **Les profils de départ** (Q18, décidée : étape 4b) :
    - (a) **Ils restent à l'étape 4b. À l'étape 3, la Mascotte devient « une relique de ligne au choix, parmi les quartiers tirés » et sert de profil léger.**
    - (b) Deux profils avancent à l'étape 3, avec les lignes.
    - (c) Ils avancent à l'étape 4a.

    *Pourquoi (a)* : la décision tient, et la Mascotte donne déjà un départ qui suit le décor. Un profil demande sa calibration.

---

## 12. Les sources

### 12.1 Les sources internes

- `../plan.md` : §4.2, §4.3, §5.1, §5.8 à §5.17, §7, §8, §9, §10.
- `../faisabilite.md` : les familles (a), (b), (c) (§2) ; les briques B2, B10, B12 (§7).
- `../meta/proposition.md` : T1 à T23 ; §9, question 2 ; §10, lignes 20, 21 et 29.
- `../meta/mesures.md` : la méthode, la valeur d'un joker (§6), la rampe 7 + 5i.
- `../meta/recherche_ludique.md` (MB15, MB17), `../meta/gemini/m2_elements_ludiques.md` (M2-1, M2-2, M2-3), `../recherche_claude.md` (C8, C9, C15), `../recherche_gemini.md` (G5, G8, G12). Un relevé de leurs objets et synergies a été fait pour cette étude ; ses éléments utiles sont cités où ils servent.
- `../brief.md` : les règles du jeu (le garage montre la couleur de sa prochaine voiture).

### 12.2 Gemini

- `gemini/v1_propositions.md` : propositions d'objets, d'archétypes et de mesures (appel 1, 30/11/2026).
- `gemini/v2_critique.md` : critique de ce document (appel 2, 30/11/2026).
- Les deux appels utilisent le modèle `gemini-4-neon-high`, en bac à sable, avec du texte de jeu seulement.

### 12.3 Pas de recherche externe nouvelle

Les recherches existantes suffisaient : il manquait le choix et l'ordre, pas des sources. Les chiffres de catalogue cités par Gemini (*Balatro*, *Slay the Spire*, *Luck be a Landlord*) ne sont pas vérifiés et ne portent aucun choix.

---

## Annexe : la méthode

- **L'exemple des bots** : `outils/etude_variete.rs`, sur la v0.3.2.
  - Les niveaux : `endless_params(7 + 5(i − 1), Difficile)`, bande 0,70–0,80, `tier` 0, comme `../meta/mesures.md`.
  - Les quartiers posent leurs paramètres sur la rampe :
    - Écoles : part de véhicules longs + 0,15 (0,6 au plus), 90 % de bus ;
    - Vieille ville : une colonne et une rangée de moins ;
    - Zone d'activités : 2 garages d'au moins 3 voitures, ni groupe ni barrière ;
    - Gare : au moins une couleur groupée, pas de barrière ;
    - Marché : 7 couleurs, moitié moins de véhicules longs ;
    - Stade : au moins une barrière, pas de groupe.

    Le nombre de véhicules est recalculé pour garder la densité ; au plus deux mécaniques par niveau.
  - Les graines : celles de `../meta/mesures.md` (`0x7041_0000_0000_0000 ^ (run << 16) ^ i`), les mêmes dans tous les quartiers. Les parties : la graine du niveau combinée à une étiquette par variante.
  - Les variantes : le niveau ; + 1 place (le même `LevelDef`, 6 ouvertes) ; sans barrières (`gen::without_barriers`) ; groupes séparés (`gen::without_groups`) ; ces deux-là avec + 1 place. `difficulty(niveau, 200, graine)` à chaque fois : 200 parties de chaque bot, la preuve à 300 000 nœuds, la marge.
  - Le temps : 33 min pour 400 runs, 10 min pour les 200 runs « purs », sur 10 fils d'une machine très chargée par d'autres travaux. Ce n'est pas une mesure de vitesse.
- **La recomposition** : `outils/analyse_variete.py`. Réussite de run exacte, niveau par niveau, avec le taux mesuré (l'estimateur naïf, dont le biais est négligeable à 200 parties, `../meta/mesures.md`, §1.3). Le pardon limité à un quartier se calcule par une machine à états (défaites, pardon restant).
- **Le modèle** : `outils/modele_variete.py`. Pour chaque Tournée : un décor tiré, une run mesurée tirée parmi 400, 7 récompenses de 2 reliques et une option sûre (5 tickets, ou un bonus compté 2 points pour la politique prudente), 2 kiosques d'une relique parmi deux. Une relique prend effet au niveau suivant. Les valeurs :
  - les tickets des reliques de ligne, comptés sur les niveaux mesurés du décor ;
  - ceux du style, estimés : 20 % des départs en cascade, 30 % des véhicules repartis en deux coups, la moitié des niveaux au par ;
  - les marges, par leur effet mesuré sur la réussite ;
  - les outils, pour un humain : 1 à 2 points [estimation].
- **La sensibilité** : `outils/sensibilite.py`.
