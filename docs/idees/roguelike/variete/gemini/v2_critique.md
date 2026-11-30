# Gemini, appel 2 : critique de la proposition (30/11/2026)

Modèle : `gemini-4-neon-high`, en bac à sable. Gemini a reçu la proposition telle que commitée dans `f668d69` (56 Ko), précédée d’une demande de critique en six points ; « Guillaume » y était remplacé par « le joueur ». La réponse est gardée telle quelle, sauf la numérotation : ses points K1 à K18 deviennent **J1 à J18**, car K1 à K15 désignent déjà la critique de la méta (`../../meta/gemini/critique_proposition.md`). Ils sont jugés dans `../proposition.md`, §10.2.

---

La démarche est solide sur la méthode (poser la mesure avant le catalogue, tester au bot avant de coder), mais **la proposition a trois failles structurelles majeures** : sa mesure principale valide en réalité le tirage du décor plutôt que les choix du joueur, sa mécanique de synergie (*Correspondance*) est mathématiquement cassée sur près de la moitié des paires à cause des règles de quartiers, et ses 5 reliques de gain ne changent presque aucun clic sur le plateau.

Voici la critique point par point.

---

## 1. La mesure de la variété (§2)

### J1 — V1 et V2 mesurent le tirage des quartiers, pas les choix du joueur
C'est le plus gros biais de l'étude. Avec 6 quartiers dont 3 tirés par run (5 avec ligne, 1 sans ligne) et un sac qui suit le décor, calculons ce qu'obtiendrait **un joueur automate sans aucun libre arbitre**, qui recevrait automatiquement les lignes de ses quartiers tirés :
- Deux runs indépendantes qui tirent 3 quartiers parmi 6 ont une distance de Jaccard exacte (sur leurs quartiers *à ligne*) de **0,635 en moyenne**, avec seulement **5 %** de paires sous 0,25 (les cas où les 3 quartiers sont identiques).
- Comme il existe $\binom{6}{3} = 20$ ensembles de lignes équiprobables, le plus fréquent n'apparaît que **5 %** du temps (V2 ≤ 25 % garanti).

Or, au §6.1, la politique *mixte* obtient **V1 = 0,55** et **V2 = 10 %** : elle fait **moins bien** que le tirage pur du décor (tiré vers le bas par les reliques communes). Les seuils V1 ≥ 0,5 et V2 ≤ 25 % sont donc **achetés mécaniquement par le tirage de 3 quartiers sur 6**, et ne prouvent pas que le joueur combine des objets différemment.

**À changer :** ajouter une mesure **V1 conditionnelle** : la distance de main moyenne entre deux runs **ayant exactement le même décor** (les 3 mêmes quartiers). Si deux runs « Écoles, Gare, Stade » finissent avec la même main (V1 conditionnelle < 0,35), le catalogue ne crée pas de combinaisons, il ne fait que recopier la carte.

### J2 — V1 confond « variété comptable » et « variété à l'œil »
Le §3 pose une excellente distinction entre *ce qui change la façon de jouer* et *ce qui ne change que ce qui rapporte*, puis le §2.3 l'oublie totalement : V1 donne le même poids à un outil actif et à un compteur de tickets passif. Deux mains `{Gros porteurs, Voyage en famille}` et `{Navette, Jour de marché}` scorent **1,0** en V1, alors que ni l'une ni l'autre ne change un seul coup joué sur le plateau (voir J17).

**À changer :** dédoubler V1 en **V1-globale** et **V1-jeu** (calculée uniquement sur les outils, marges, bonus de réserve et pièces qui modifient les coups). Exiger un seuil sur V1-jeu (ex. ≥ 0,45) et un minimum d'objets « de jeu » actifs par run.

### J3 — V3 est un artefact de taille de main, et V6 échoue déjà dans la proposition
- **V3 (lignes effectives ≥ 3)** : la politique *prudente* obtient **7,0** alors qu'il n'y a que 5 lignes de quartier (+ 2 écoles). C'est un pur artefact statistique : elle ne tient que 2,8 reliques (surtout des marges), donc sa « ligne principale » s'éparpille au hasard. Inversement, *mixte* échoue à 2,9 à cause des 2 reliques Sobres présentes dans tous les sacs.
- **V6 (≤ 75 %)** : la proposition **échoue** sur son propre garde-fou (**91 %** en glouton, **85 %** en mixte pour *Gros porteurs*, **87 %** en prudent pour *Deuxième souffle*), et le §6.1 balaie l'échec d'un revers de main (« réglages de prix à l'étape 3 »). Or il y a une **tension structurelle entre V4 et V6** : plus une relique vaut 3× plus dans son quartier (V4 ≥ 2), plus elle écrase automatiquement toute relique commune ou hors-quartier mise en face d'elle dans une offre à 2 choix.

**À changer :** remplacer V3 par l'entropie des *archétypes de jeu* (ou par V1 conditionnelle, plus lisible), et traiter l'échec de V6 comme un défaut de structure des offres (ex. opposer deux reliques de valeur comparable dans le tirage, ou abaisser *Gros porteurs* dès maintenant).

### J4 — V4 ne mesure pas la valeur au moment où la carte est proposée
V4 compare le gain *par niveau* dans le quartier vs ailleurs. Mais dans une run ordonnée de 8 niveaux (3 + 3 + 2), une relique de ligne proposée **après** son quartier a une valeur de 0 (pour *Navette*, *Jour de marché*) ou très faible. V4 surestime donc l'utilité réelle des lignes en cours de run.

**À changer :** évaluer V4 sur les **niveaux restants** au moment de l'offre, et non sur la moyenne plate du quartier.

---

## 2. Les lignes (§5)

### J5 — Bug structurel : la Correspondance est impossible sur 3 à 4 paires de lignes sur 10 (dont les deux exemples du texte)
Vérifions les 10 paires possibles entre les 5 reliques de gain avec les règles du §4.1, du §4.7 et de l'Annexe (*garages réservés à la Zone* ; *Zone = ni groupe ni barrière* ; *Gare = pas de barrière* ; *Stade = pas de groupe* ; *Marché = seul quartier à 7 couleurs*) :

| Paire de lignes | Peut-elle déclencher la Correspondance ? |
|---|---|
| **Navette + Voyage en famille** *(exemple du §5.1 !)* | **Non (0 %)** : la Zone n'a pas de groupes, les autres quartiers n'ont pas de garages. |
| **Navette + Ouvreur** *(exemple du §5.5 !)* | **Non (0 %)** : la Zone n'a pas de barrières, les autres quartiers n'ont pas de garages. |
| **Navette + Jour de marché** | **Non (0 %)** : la Zone n'a pas 7 couleurs, le Marché n'a pas de garages. |
| **Navette + Gros porteurs** | **Quasi 0 %** (je ne suis pas sûr si un garage peut sortir un bus, mais le §4.1 parle de « voitures de garage » : si ce ne sont que des voitures, c'est **0 %** aussi). |
| **Voyage en famille + Ouvreur** | **0 % en Gare et 0 % au Stade** : ne peut arriver que par accident dans un 3ᵉ quartier si la rampe y met *à la fois* un groupe et une barrière (rare). |
| **Jour de marché + Ouvreur** | **0 % au Stade** : uniquement au Marché quand la rampe y met une barrière (~0,4/niveau). |
| **Jour de marché + Voyage en famille** | **0 % en Gare** : uniquement au Marché si la rampe y ajoute des groupes. |
| **Jour de marché + Gros porteurs** | **0 % aux Écoles** : uniquement au Marché (1,4 bus/niveau) si le bus est le *premier* de sa couleur. |
| **Gros porteurs + Voyage en famille** | **Oui** (Gare et Écoles). |
| **Gros porteurs + Ouvreur** | **Oui** (Stade et Écoles). |

Résultat : **la Navette n'a aucune Correspondance fonctionnelle** (sauf éventuellement 1 niveau d'heure de pointe), les deux exemples vendus au §5.1 et §5.5 sont **impossibles**, et seules **2 paires sur 10** marchent franchement.

**À changer :** si tu veux garder une règle unique de Correspondance, il faut **soit** autoriser les mécaniques à se croiser légèrement dans les quartiers (ex. la Zone garde quelques groupes ou barrières, mais alors les quartiers perdent en pureté), **soit** — bien meilleure piste — définir les reliques de ligne sur des **conditions compatibles entre elles** (ex. *premier départ d'une couleur*, *véhicule long*, *départ qui vide un emplacement/un garage*, *départ en cascade*) qui sont **fréquentes** dans leur quartier mais **possibles** dans les autres.

### J6 — La ligne Gare s'auto-détruit, et Billets séparés efface son quartier
En Gare, la relique de gain (*Voyage en famille*) paie **1 ticket par groupe**, et l'outil (*Billets séparés*) **supprime tous les groupes** ! Prendre les deux reliques d'une même ligne réduit littéralement la première à **0 ticket**. De plus :
- La formulation *« dans le quartier suivant »* est un piège temporel : si la Gare est en Q1, l'outil ne sert jamais en Gare ; si on le tire en niveau 4 (déjà en Gare), il s'applique à Q3 (qui n'est pas la Gare !).
- Supprimer les groupes efface l'identité du quartier au lieu de faire jouer *avec*.

**À changer :** remplacer *Billets séparés* par un outil qui **aide sans effacer les groupes** et reste compatible avec *Voyage en famille* — par exemple, en post-génération avec re-preuve : *« les groupes de 3 passent à 2 (et 1 solo) »* (allège la contrainte, garde les groupes pour *Voyage en famille*, et n'ajoute aucun verbe (c)), ou un outil sur bonus (*« l'Aimant / le Mélange sépare le groupe en tête »*).

### J7 — Faiblesses, dominances et angles morts ligne par ligne
- **Écoles — Gros porteurs (dominant) et Grue à bus (faible et mal datée)** :
  - *Gros porteurs* atteint son plafond de 5 à chaque niveau d'Écoles (7,2 bus) ET paie encore ~2,5 tickets/niveau ailleurs → d'où son taux de prise de 85–91 %.
  - *Grue à bus* dit *« une Grue de plus au début du quartier des Écoles »* : elle est **impossible à déclencher** si Écoles est le Q1 (sauf Mascotte), **carte morte** dès le niveau 2 si Écoles est Q1, et ne donne qu'une **unique charge** sur toute la run (contre des effets permanents pour *Double aimant* ou *Supporters*). En plus, afficher deux types de Grues différentes en portrait nuit à la lisibilité.
- **Stade — Ouvreur (faible) et Supporters (redondant et tardif)** :
  - Le Stade n'a qu'**une barrière par niveau** (§4.1) → *Ouvreur* plafonne à **3 tickets/niveau** même dans son propre quartier, contre **5** pour les 4 autres lignes (soit pas mieux qu'une relique commune !).
  - *Supporters* arrive *après* qu'on a déjà réussi à lever la barrière et fait doublon avec *Annulation offerte* et *Feuille de route*.
- **Marché — Jour de marché (binaire) et Double aimant (hors thème, dominant et piégeux)** :
  - *Jour de marché* vaut 5 au Marché et **0 partout ailleurs** : zéro nuance.
  - *Double aimant* est **hors sujet** (il est fort dans *tous* les quartiers, pas seulement au Marché), **non mesuré** (doubler un bonus est énorme) et **carte morte** si le joueur n'a pas tiré l'Aimant parmi son 3ᵉ bonus de réserve (§7.2 : *« 3ᵉ bonus parmi Aimant, Mélanger, Grue »*) !
- **Zone — Plan du gardien (bon design, mais risque UX portrait)** :
  - Excellente idée de jeu, mais morte 5 niveaux sur 8 si les garages sont en Zone uniquement, et afficher 3 voitures suivantes par garage sur deux garages en écran portrait risque de surcharger le plateau.
- **Vieille ville — Le trou de 50 % des runs** :
  - La Vieille ville tombe dans **1 run sur 2** (3/6). À chaque fois, le sac tombe de 12 à 10 reliques et le joueur perd une ligne et 2 paires de Correspondance potentielles.

**À changer :**
1. Donner une vraie ligne à la **Vieille ville** (ex. gain sur les grilles serrées / rotation rapide — y déplacer *Rotation* qui déséquilibre déjà V3 au §6.1 ! — et un outil d'information ou de bonus lié aux grilles compactes, comme une Sonde gratuite ou un Mélanger ciblé).
2. Conditionner l'apparition de *Double aimant* (ou lui faire *octroyer* 1 Aimant, ou le limiter à un quartier / 1 fois par niveau).
3. Passer *Ouvreur* à **4 ou 5 tickets** (ou déclenché aussi par les véhicules libérés derrière la barrière).
4. Remplacer le déclenchement « au début du quartier » de *Grue à bus* par un effet durable (ex. « la Grue recharge 1 fois au premier bus bloqué », ou un effet actif sur toute la run).

### J8 — « Le sac suit le décor » réduit trop l'espace de choix
Faisons le compte exact :
- Le sac contient 10 reliques (avec Vieille ville, 50 % des runs) ou 12 reliques (sans).
- Comme 3 à 4 reliques sont des **marges exclusives** (on n'en tient qu'une), le vivier combinable hors marges n'est que de **7 à 9 reliques** !
- Sur une run, on voit jusqu'à **18 cartes** (7 récompenses × 2 + 2 kiosques × 2) et *mixte* en garde **5,8** (soit ~4,8 hors marges, **55 % à 70 % de tout le vivier combinable**).
- Le §2.4 affirmait pourtant qu'il faut *« au moins deux fois plus de reliques dans le sac que de reliques tenues »*. Ce ratio n'est **pas respecté** sur les reliques combinables, et le §6.2 montre lui-même que le sac unique fait légèrement mieux en V1 (0,57 vs 0,55) et en V6 (82 % vs 85 %).

**À changer :** garder la lisibilité du décor sans étouffer le sac : (1) ajouter la ligne **Vieille ville** (+2 reliques au sac dans 50 % des runs), (2) ajouter **2 à 3 reliques/outils transversaux** (pas seulement des compteurs Sobres/Convois) pour viser **14 à 15 reliques au sac** (11–12 hors marges), et (3) **retirer du tirage** les reliques d'un quartier déjà terminé.

### J9 — La règle unique de Correspondance ne suffit pas à créer des combinaisons ressenties
Même une fois le bug de J5 réparé, une règle qui dit « +2 tickets (max 6) quand deux reliques de ligne paient en même temps » reste **purement comptable**. Elle ne change ni les règles du tour ni l'aspect du plateau. Je ne recommande pas pour autant des *cartes dorées* à tirer au kiosque (trop de RNG dans une run de 8 niveaux), mais des **synergies d'effet** :
- soit la Correspondance accorde un **effet tactique** au bout de X déclenchements (ex. 1 charge de bonus gratuite, ou une Sonde) en plus ou à la place des tickets ;
- soit chaque ligne est pensée pour que son **outil** alimente la **relique de gain** d'un *autre* quartier (synergies croisées outil × gain, pas seulement gain × gain).

---

## 3. Les mesures des bots (§4) et les limites du modèle (§6)

### J10 — Deux zones floues entre « mesuré » et « modélisé »
1. **L'« entre-deux » (garages en Zone uniquement, reste de la rampe inchangé) n'est pas mesuré.** Le §4.7 le reconnaît honnêtement à la fin (*« [estimation : entre les deux tableaux] »*), mais le §6.1 présente ensuite les taux de réussite du modèle (`59,5 %`, `57,6 %`) comme *« (modèle, sur des niveaux mesurés) »*. Enlever les garages des 5 autres quartiers change la mécanique secondaire que le générateur y place (puisque la limite est à 2 mécaniques/niveau) : on ne connaît donc ni la vraie difficulté ni le vrai taux de groupes/barrières de cet entre-deux.
2. **La Correspondance dans le modèle n'est ni mesurée ni documentée.** L'Annexe ne dit pas comment `modele_variete.py` calcule les tickets de Correspondance, et le §9 précise que B10 (le comptage des départs) n'existe pas encore. Je ne suis pas sûr de ce que fait exactement le script, mais il y a un vrai risque qu'il **estime** la Correspondance sans détecter les incompatibilités de J5 (ce qui expliquerait pourquoi elles n'ont pas sauté aux yeux dans les sorties du modèle).

**À changer :** lancer la mesure bot de l'entre-deux exact (garages en Zone + décalages de bande) avant de figer les chiffres du §6, et documenter explicitement le calcul des correspondances dans §6.4 et l'Annexe.

### J11 — Double standard sur les bots et angle mort sur la variance de difficulté
- **Les barrières (§4.4) vs Plan du gardien (§5.2) :** écarter tout outil sur les barrières parce que l'anticipateur 2 coups perd `0,000 à −0,015` sans barrières (elles le protégeaient des leurres !) tout en gardant *Plan du gardien* où le bot gagne aussi `0,000` est un **double standard**. Retirer *toutes* les barrières à la génération n'a rien à voir avec un outil qui laisse un *humain* ouvrir une barrière au moment qu'il choisit.
- **La dispersion de la bande (§4.2) :** le tableau montre que seulement **46 % à 56 %** des niveaux tombent dans la bande `± 0,05` ! Près d'un niveau sur deux est donc hors bande. Recomposer la run sur la moyenne masque des **pics de difficulté** bien plus violents que l'écart de `± 0,03` entre quartiers.
- **Essais indépendants sur niveau déterministe :** si un humain rejoue le *même* niveau après un klaxon, sa 2ᵉ tentative n'est pas indépendante (il a vu le piège) ; s'il rejoue un nouveau niveau, la précision du modèle change. Ce point n'est pas discuté.

**À changer :** reporter les quantiles (p10 / p90) de difficulté par quartier au §4.2, préciser ce que fait un klaxon (même graine ou nouvelle graine) et réserver le verdict sur les outils de barrière au playtest humain.

### J12 — Limite critique absente du §6.4 : une économie fantôme sans prix
Le §6.4 mentionne en passant que *« les prix ne sont pas joués »* et que *« la monnaie n'est pas comptée »*, sans en tirer la conséquence : **dans le modèle, les tickets ne servent à rien !** Ils ne débloquent aucun achat au kiosque et n'ont aucun rendement décroissant. La politique *mixte* maximise une utilité linéaire arbitraire (`1 pt de réussite = 2 tickets`) qui n'a aucun lien avec le vrai coût d'opportunité (ne pas pouvoir acheter au kiosque si on a 0 relique de gain, ou gaspiller ses tickets au Q3 quand il n'y a plus de kiosque). De plus, l'analyse de sensibilité (§6.3) ne fait pas varier ce taux `1 pt = 2 tickets`, ni la présence de l'Aimant pour *Double aimant*.

**À changer :** intégrer dans `modele_variete.py` le solde de tickets réel, les prix des 2 kiosques (achat impossible sans tickets), et tester la sensibilité au ratio tickets/survie (ex. 1:1, 1:2, 1:4).

---

## 4. Les marges (§5.4 et question 24)

### J13 — L'empilement est mal borné : on bloque un petit cumul et on laisse passer les gros
1. **Un empilement non borné reste ouvert :** la règle « une marge à la fois » empêche *Place de dépannage + Billets séparés* (gain mesuré : **+2,7 pts** au §6.2), mais laisse librement empiler **Place de dépannage + Double aimant + Supporters + Grue à bus + pièces du Dépôt (*Feuille de route*, *Klaxon d'or*, *Rodage*)**. Dire que les outils sont « bornés par la réserve » est faux pour *Double aimant* : il ne rajoute pas une charge, il **multiplie par 2 l'efficacité de chaque charge d'Aimant** gagnée via la réserve ou le Dépôt !
2. **Durée floue des marges :** le texte précise que *Deuxième souffle* vaut pour un quartier et *Billets séparés* pour « le quartier suivant », mais ne dit jamais clairement si *Place de dépannage* et *Annulation offerte* durent **un quartier** ou **toute la run** (le §4.3 mesure +1 place sur *un* quartier seulement : +9,4 à +16,8 pts ; sur 8 niveaux entiers, ce serait bien plus fort qu'un 4ᵉ klaxon !). Si *Place de dépannage* dure toute la run, personne ne la sacrifiera jamais pour un *Billets séparés* valable 2 ou 3 niveaux.

**À changer :**
- Fixer et écrire noir sur blanc la durée exacte de chaque marge (idéalement **toutes calibrées sur 1 quartier**, ou toutes permanentes à valeur équivalente — jamais un mélange déséquilibré).
- Borner explicitement les multiplicateurs de bonus (*Double aimant* : 1 fois par niveau ou 1 quartier) et vérifier l'empilement avec *Feuille de route* / *Klaxon d'or* / *Rodage*.

---

## 5. Ce qui avance dans les étapes (§7) et les questions fermées (§11)

### J14 — Verdict sur chacune des 5 recommandations (Q21 à Q25)
- **Q21 — Recommandation (a) : oui, sous condition.** Avancer les 6 quartiers à l'étape 2 est malin pour les 10 runs de test, **à condition** de faire avant la mesure bot de l'entre-deux + décalages de bande (J10). Attention aussi : retirer les garages de 5 quartiers dès l'étape 2 *avant* d'introduire la *Navette* à l'étape 3 appauvrit temporairement les plateaux de l'étape 2.
- **Q22 — Recommandation (a) : non en l'état.** Le sac strict du décor avec seulement 10–12 reliques (7–9 hors marges) est trop étroit et génère des cartes mortes post-quartier (J8, J16). Il faut une option **(a')** : sac du décor + ligne Vieille ville + filtrage des quartiers déjà passés (ou sac pondéré à 14–15 cartes).
- **Q23 — Recommandation (a) : non en l'état.** Avancer la Correspondance à l'étape 3 n'a de sens qu'une fois les incompatibilités de J5 corrigées et son impact rendu visible en jeu (J9). Sinon, on livre une règle qui ne se déclenche jamais sur les runs contenant la Zone.
- **Q24 — Recommandation (a) : question mal découpée.** Elle mélange deux sujets indépendants : (1) limiter *Deuxième souffle* à un quartier (oui évident, sinon c'est le 4ᵉ klaxon interdit) ; (2) mettre *Billets séparés* dans l'emplacement de marge (à séparer, et même sans objet si l'outil est refondu selon J6).
- **Q25 — Recommandation (a) : danger sur la Mascotte « au choix » !** Permettre au joueur de **choisir** librement sa relique de ligne de départ parmi ses 3 quartiers va : (1) faire chuter V1 et V2 (le joueur prendra toujours *Gros porteurs* dès qu'Écoles est tiré), (2) rendre la Mascotte obligatoire sur le car au Dépôt, et (3) doper la puissance de départ (une relique de ligne active dès le niveau 1). Ce n'est pas simulé dans le modèle.

**À changer :** scinder Q24 en deux ; pour Q25, limiter la Mascotte à **1 relique de ligne tirée au sort** (ou un choix entre 2 tirées au sort, hors *Gros porteurs* surpuissant) et la mesurer au modèle.

### J15 — Trois questions fermées manquantes au §11
1. **La règle des garages hors Zone d'activités :** elle est glissée dans Q21 (a) sans choix propre. Si le joueur vote Q21 (b) (« quartiers à l'étape 3 »), la décision sur les garages n'est plus tranchée. Il faut une question dédiée (garages partout vs Zone uniquement vs présents à faible taux ailleurs pour sauver la Correspondance).
2. **La temporalité des offres de ligne et le statut de la Vieille ville :** une relique d'un quartier terminé peut-elle encore apparaître ? La Vieille ville reste-t-elle sans ligne (50 % des runs à sac réduit) ou en reçoit-elle une ?
3. **La place des tickets dans la run :** la synergie entre objets doit-elle payer uniquement en tickets (économie du kiosque) ou aussi en effets de jeu/bonus ?

---

## 6. Trois risques que la proposition ne voit pas

### J16 — Risque 1 : Les « cartes mortes temporelles » sur une run très courte (3 + 3 + 2 niveaux)
Ce risque n'apparaît pas au §9. Une Tournée n'a que 8 niveaux et 7 récompenses (fin de N1 à N7) :
- Une relique du **Quartier 1** offerte à la fin de N2 ne sert que sur **1 seul niveau** (N3) ; offerte à partir de N3, son quartier est **déjà fini**.
- Une relique du **Quartier 3** offerte en N1 ou N2 est **inutile pendant 5 à 6 niveaux**, puis ne s'active que sur les **2 derniers niveaux** (N7–N8), soit 10 tickets maximum à un moment où il n'y a probablement plus de kiosque pour les dépenser !

Sur un format aussi court, mélanger dans un même sac les lignes de Q1, Q2 et Q3 du début à la fin détruit le rythme de construction d'un build : la moitié des offres arrivent trop tôt ou trop tard.

**Parade :** ne proposer une relique de quartier que **pendant son quartier (jusqu'à l'avant-dernier niveau) ou dans le quartier qui le précède immédiatement**, et veiller à ce que chaque relique de ligne garde un intérêt minimal (ou une Correspondance active) en dehors de son quartier.

### J17 — Risque 2 : L'illusion de variété « comptable » (le piège du « tout part à la victoire »)
Le §4.6 lâche une phrase lourde de conséquences : *« une relique qui paie un bus parti plein paie autant de fois qu'il y a de bus, puisque tout part à la victoire. »*
C'est vrai pour les **5 reliques de gain de ligne** : sur tout niveau gagné, tous les bus partent pleins, tous les groupes montent, toutes les barrières s'ouvrent, toutes les voitures de garage sortent et les 7 couleurs font un premier départ. **Aucune de ces 5 reliques ne demande au joueur de modifier un seul coup !** Elles comptent mécaniquement le plateau livré.
Or le joueur a accepté la méta courte à condition que *« chaque partie ait l'air différente, grâce aux différents objets combinés différemment »*. Si 5 objets de ligne sur 10 + la règle de Correspondance sont des compteurs passifs qui se déclenchent tout seuls pendant qu'on résout le puzzle à l'identique, la variété mesurée sur papier (V1 = 0,55) sera ressentie comme factice manette en main.

**Parade :** attacher les reliques de ligne à une **condition de jeu non triviale** (sans nouveau verbe (c)) : ex. *bus parti avant le milieu du niveau / en cascade*, *barrière ouverte dans les X premiers coups*, *deux voitures du même garage sorties d'affilée*, *couleur vidée sans utiliser plus de 3 places*. Le joueur se met alors vraiment à jouer le plateau autrement pour déclencher sa relique.

### J18 — Risque 3 : L'économie de tickets sans exutoire en fin de run (et le mur du premier kiosque)
Neuf reliques sur seize + la Correspondance produisent des tickets, pour une run qui ne comporte que **2 kiosques** et aucune simulation de prix (§6.4). Deux écueils symétriques guettent :
- **Excès de tickets en Q2–Q3 :** dès que le joueur a de quoi vider le 2ᵉ kiosque, chaque ticket supplémentaire (et donc toute relique de gain ou Correspondance au Q3) vaut **zéro** pour gagner la run.
- **Pénurie de tickets au 1ᵉʳ kiosque :** si les prix sont calibrés pour quelqu'un qui a pris une relique de gain en Q1, alors un joueur qui privilégie les outils/marges arrive les poches vides au kiosque — ce qui force tout le monde à prendre une relique de gain en Q1 et ruine la variété des ouvertures.

**Parade :** calibrer la courbe exacte de tickets (entrées par niveau vs prix des 2 kiosques) dans le modèle dès maintenant, et prévoir un **puits à tickets utile jusqu'au niveau 8** (ex. acheter des charges de bonus ou un *Détour* de relance au kiosque, ou un dernier kiosque avant l'heure de pointe).
