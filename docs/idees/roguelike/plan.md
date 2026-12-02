# Plan : *Bouchon !* en mode roguelike

Révisé le 30/11/2026 : méta verticale (voir meta/proposition.md), puis variété des Tournées (voir variete/proposition.md : §5.12 à §5.14, §7, questions 21 à 25).

Ce document dit vers où emmener *Bouchon !* après la 1.0, et dans quel ordre. Il tranche entre les deux recherches et s'appuie sur l'étude de faisabilité. Il est écrit pour Guillaume, qui décide.

**Comment lire les renvois.**
- **C1 à C24** désignent les idées de `recherche_claude.md`, et **G1 à G21** celles de `recherche_gemini.md`. Les deux fichiers sont dans ce dossier.
- Attention : `docs/v1.0.md` cite aussi « C1 » et « C16 ». Ce sont les numéros d'une recherche plus ancienne (`docs/idees/recherche_claude.md`). Ici, C et G renvoient toujours aux fichiers du dossier `roguelike/`.
- **B1 à B16** sont les briques de code de `faisabilite.md`, §7.
- **[1], [2]…** renvoient aux sources du §11.
- **T1 à T23** sont les éléments de la méta, détaillés dans `meta/proposition.md`. Les mesures de la méta sont dans `meta/mesures.md`, son économie dans `meta/economie.md`.
- **Les chiffres mesurés** viennent de `faisabilite.md`. Ils ont été pris sur la **v0.3.1**, sur un Mac M1 Max. **L'étape 0 les a refaits le 01/12/2026 sur la v0.9.0**, le code de la 1.0, avec le banc, Mélanger et la Grue (`etape0/rapport.md`) : ils tiennent, sauf au 7ᵉ niveau, qui a maintenant un banc. Le 02/12/2026, Guillaume a décidé de retirer ce banc de la Tournée tant que le quartier Arrêt de car n'existe pas (§5.17). Les chiffres de la v0.9.0 sont donnés quand ils changent.
- **(calcul)** signale un chiffre que j'ai calculé moi-même. Les durées de jeu sont des **hypothèses** : rien dans le dépôt ne les mesure.

---

## 1. En bref

- **La direction : la Tournée.** C'est une **run**, c'est-à-dire une partie longue, faite ici de 8 niveaux générés, qu'on gagne ou qu'on perd en entier. Elle a trois quartiers et dure environ 15 à 20 minutes (hypothèse).
  - On a **3 points de patience** pour toute la run. Une défaite en coûte un.
  - Entre deux niveaux, **on choisit** : une récompense, puis une rue.
  - On emporte **une réserve de bonus qui n'appartient qu'à la run** et qui meurt avec elle.
- **Le hasard reste entre les niveaux.** Chaque niveau est visible en entier avant le premier coup. Il est prouvé gagnable sans aucun bonus, comme aujourd'hui.
- **La variante, plus tard : la Tournée du jour.** La même tournée pour tous, ce jour-là. Elle se construit sur le défi du jour de la 1.0.
- **La première étape jouable : la Tournée nue** (taille M).
  - 8 niveaux, 3 points de patience, une carte à choisir parmi trois entre deux niveaux, une sauvegarde entre deux niveaux.
  - Pas de bonus ni d'indice pendant la run.
  - Aucune ligne du moteur ni du solveur ne change.
  - Elle teste la structure, la durée et la difficulté. Elle ne teste pas encore l'usage des bonus : c'est l'étape 2.
- **Ce qui est décidé.**
  - La run est un mode à part. Elle ne touche ni la campagne, ni le mode infini, ni le défi du jour.
  - La promesse « gagnable sans rien » reste la règle. Seul un « passage obligé », bien plus tard, la change, et il le dit à l'écran.
  - La difficulté se règle par la **bande visée** du générateur, c'est-à-dire le taux de victoire qu'il vise pour son joueur simulé. Elle ne se règle pas par les modificateurs (§4.3).
  - La **méta-progression**, ce qui reste d'une run à l'autre, **rend le joueur plus fort, dans sa poche**. Chaque run rapporte des kilomètres, même perdue. Au **Dépôt**, ils achètent 8 pièces à prix fixes. Le **car** en emporte deux, plus une par panneau d'affluence posé. Le détail est dans `meta/proposition.md` (§5.16).
  - La run a sa propre sauvegarde, sous une clé à part.
- **Ce que Guillaume a décidé le 29/11/2026** (§9) :
  1. une seule Tournée, réglée sur lui, que les panneaux d'affluence durcissent ;
  2. environ deux runs gagnées sur trois ;
  3. après une défaite, on paie un point et on rejoue le niveau ; « Reprendre là » devient un ticket du kiosque.
- **Ce que Guillaume a décidé le 30/11/2026** (§9) : les deux runs sur trois valent au front d'affluence (Q13) ; la méta est resserrée, à condition que chaque run ait l'air différente (Q14) ; les profils de départ viennent à l'étape 4b (Q18).
- **La réponse à sa condition** (`variete/proposition.md`) : les reliques suivent le décor et demandent des coups. Chaque quartier a sa ligne de deux reliques, dont une relique de gain à condition de jeu ; le sac d'une run contient les reliques communes et les lignes de ses quartiers ; une règle unique, la liaison, paie deux reliques qui se croisent sur un même départ (§5.12 à §5.14).
- **Ce que Guillaume a décidé le 30/11/2026 sur la variété** (§9.3) :
  1. les quartiers dès l'étape 2, avec la méta (question 21) ;
  2. des lignes de reliques à l'étape 3, avec un sac qui suit le décor (question 22) ;
  3. la liaison des reliques dès l'étape 3, sous la forme d'une règle unique (question 23) ;
  4. une seule marge à la fois, et le Deuxième souffle limité au quartier où on le prend (question 24) ;
  5. la Mascotte donne le choix entre deux reliques de ligne tirées parmi les quartiers de la run (question 25).
- **Ce que Guillaume a décidé le 02/12/2026, après l'étape 0** : pas de banc dans la Tournée tant que le quartier Arrêt de car n'existe pas (§5.17).

---

## 2. Le roguelike en 10 minutes

### 2.1 D'où vient le mot

- ***Rogue*** (1980) est un jeu d'exploration de donjon, dessiné en caractères. Ses héritiers ont donné un genre : les **roguelikes**.
- **Ses auteurs ne voulaient pas punir.** Michael Toy et Glenn Wichman voulaient que les décisions comptent. Pour Wichman, la mort permanente est un cas de **persistance des conséquences** : ce qui est fait ne se défait pas [1].
- **L'interprétation de Berlin** est une définition écrite en 2008 par des développeurs de roguelikes [2]. Elle liste neuf facteurs « de forte valeur » :
  - un monde généré au hasard ;
  - la mort permanente ;
  - le tour par tour (le temps n'avance que si l'on joue) ;
  - une grille ;
  - un seul mode de jeu ;
  - de la complexité ;
  - la gestion de ressources rares ;
  - le combat ;
  - l'exploration.

  Elle en liste six « de faible valeur », comme l'affichage en caractères. Elle sert à comprendre le genre, pas à juger les jeux.
- ***Bouchon !* face à Berlin.**
  - Il coche déjà la grille, le tour par tour, le mode unique, la complexité et une ressource rare : les places d'attente.
  - Le mode infini apporte la génération.
  - Il lui manque surtout **la persistance des conséquences**. Aujourd'hui, perdre un niveau ne coûte rien. C'est le cœur de ce plan.
  - Il n'a ni combat ni exploration, et c'est très bien ainsi.

### 2.2 Le vocabulaire de base

| Mot | Définition | Exemple |
|---|---|---|
| **Run** | Une partie entière, du départ à la victoire ou à la défaite. Chaque run est différente. | Une montée de la tour dans *Slay the Spire*. |
| **Mort permanente** | Perdre arrête la run. On recommence depuis le début. | *Rogue*. |
| **Roguelite** | Un jeu à runs où quelque chose reste d'une run à l'autre. Le mot s'est répandu vers 2013. | *Rogue Legacy*, *Hades*. |
| **Méta-progression** | Ce qui reste entre deux runs. Elle est **verticale** si l'on devient plus fort, **horizontale** si l'on a plus de choses à essayer. | *Hades* a les deux. |
| **Draft** (tirage) | Choisir une option parmi quelques-unes, puis recommencer plus loin. | *Archero* propose une capacité parmi trois [11]. |
| **Relique** | Un objet gardé jusqu'à la fin de la run, qui change une règle ou un gain. | |
| **Synergie** | Deux choix qui valent plus ensemble que séparés. | Une relique qui paie les bus, et une rue pleine de bus. |
| **Économie de run** | Une monnaie qui ne vit que dans la run. Elle sert de mesure commune à des choix différents. | |
| **Palier** | Un réglage de difficulté choisi par le joueur, souvent ouvert en gagnant. | Le Pacte de *Hades* [16]. |
| **Graine** | Le nombre qui fixe tous les tirages. Même graine, même run. | Le défi du jour de *Spelunky* [17]. |

Quelques mots propres à *Bouchon !* reviennent souvent :
- le **par** : le plus petit nombre de places occupées en même temps qui suffit pour gagner, calculé par le solveur ;
- la **marge** : les places ouvertes moins le par ;
- l'**anticipateur** : le joueur simulé qui essaie chaque coup et regarde deux coups plus loin ;
- le **glouton** : le joueur simulé qui joue le coup qui paraît le meilleur tout de suite, sans regarder plus loin. Une **politique gloutonne** de choix, de même, prend l'option qui rapporte le plus tout de suite ;
- la **bande visée** (`look`) : le taux de victoire de l'anticipateur que le générateur cherche à atteindre ;
- un **pic** : un niveau plus dur que ses voisins. La campagne en place un tous les 5 niveaux, suivi d'une respiration : c'est sa courbe « en dents de scie » ;
- la **frise** : sur la feuille de défaite, la ligne qui montre jusqu'à quel coup la partie restait gagnable. « Reprendre là » y ramène.

### 2.3 Le hasard d'entrée et le hasard de sortie

- **Le principe.** Keith Burgun distingue deux hasards [3].
  - Le **hasard d'entrée** arrive *avant* la décision et l'informe : une carte générée, trois offres posées face visible.
  - Le **hasard de sortie** arrive *entre* la décision et son effet : un dé qui décide si le coup touche.
  - Pour Burgun, le second n'apporte pas de profondeur à un jeu de stratégie. Il brouille le lien entre le choix et son résultat, donc l'apprentissage.
- **Le contre-exemple : *Blue Prince*.** C'est un puzzle dont les pièces sont tirées au hasard. Mark Brown y a trouvé le code d'un coffre, puis a attendu trois ou quatre runs avant de revoir la pièce du coffre [4]. Le tirage bloquait ce qu'il avait compris.
- **Pour *Bouchon !*** : du hasard d'entrée entre les niveaux, aucun hasard de sortie dans un niveau.

### 2.4 Des décisions qui pèsent

- **Le principe.** Pour Sid Meier, une décision est intéressante si [5] :
  - elle coûte quelque chose ;
  - elle dépend de la situation ;
  - elle laisse s'exprimer un style ;
  - elle pèse sur la suite ;
  - le joueur a assez d'information pour la prendre ;
  - le jeu montre ce qu'elle a produit.
- **Aujourd'hui**, les décisions de *Bouchon !* vivent dans un seul niveau. Une run ajoute des décisions qui durent : un bonus dépensé ici manquera là.
- **Une jauge unique et basse.** Dans *Into the Breach*, le réseau électrique des villes est la vie de toute la run : 7 points au plus [6]. Les robots se réparent après chaque combat. Seules les villes comptent, et chaque point pèse.
- **L'annulation dosée.** *Into the Breach* limite l'annulation : on peut défaire un déplacement, et remettre un tour à zéro, mais pas à volonté. Un critique y voit un juste milieu entre aucune annulation et une annulation illimitée [7]. (La règle exacte, une remise à zéro par combat, vient de la connaissance du jeu, pas de la source.)

### 2.5 Le risque choisi

- **Le principe.** Le joueur accepte une difficulté de plus contre une récompense. Le risque n'est plus subi : il devient une décision.
- **Exemple : *868-HACK*** (Michael Brough). Sur une grille de 6×6, chaque mur cache une ressource. Il affiche le nombre d'ennemis qui apparaîtront si on l'ouvre [8]. On parie sur soi.
- **Exemple : *Slay the Spire*.** Le chemin choisi sur la carte ajoute du risque, de la récompense et de la planification. Son concepteur dit avoir repris l'idée de *FTL* [9]. Une étude de 20 000 runs montre que les runs gagnées prennent des chemins plus incertains, surtout dans les deux derniers actes [10].

### 2.6 Le tirage, les synergies, l'économie de run

- **Choisir parmi trois donne du contrôle.** *Archero*, un jeu mobile, propose une capacité parmi trois à chaque palier. Une salle y dure moins d'une minute, ce qui va bien au téléphone [11].
- **Deux options suffisent.** *Mini Metro*, un jeu de réseau de transport, propose chaque fin de semaine deux améliorations, à moitié tirées au hasard [12].
- **Le sac limite la malchance.** Les *Tetris* récents tirent leurs pièces par sacs de sept. Il ne peut jamais y avoir plus de 12 pièces entre deux barres [13].
- **La rareté crée le drame.** Les auteurs de *Let's! Revolution!*, un démineur devenu roguelike, ont placé leur boutique entre les niveaux au lieu de la laisser ouverte. Ils disent que la rareté a ajouté du drame [14].
- **Une économie de run** donne une mesure commune à des choix différents : une relique, un bonus, un point de vie.

### 2.7 Les paliers de difficulté

- **Le principe.** Greg Kasavin (*Hades*) explique que la difficulté brutale du genre s'oppose à ce qui le rend rejouable [15]. *Hades* sépare donc les deux :
  - un **mode Dieu** rend le héros un peu plus résistant à chaque mort : 20 % au départ, puis 2 % de plus par mort, jusqu'à 80 % [15] ;
  - le **Pacte**, ouvert après la première victoire, laisse le joueur ajouter ses propres contraintes, contre des récompenses rares [16].
- *Slay the Spire* a une échelle fixe de 20 paliers, ouverts un à un en gagnant (connaissance du jeu, sans lien).
- **Pour *Bouchon !*** : des contraintes à composer, dans le vocabulaire du jeu (§5.15). Pas une échelle numérotée copiée.

### 2.8 La graine partagée

- **Le principe.** Une graine tirée de la date donne à tous la même partie.
- **Exemple : *Spelunky*.** Dans son défi du jour, tout le monde joue le même monde, une seule fois. Mike Rose a fini par voir le reste du jeu comme un entraînement [17].
- **Ce que *Bouchon !* peut faire de mieux.** Un joueur a cherché une graine impossible de *Slay the Spire* parmi plusieurs milliards. Il n'en a trouvé aucune [18]. *Bouchon !*, lui, **prouve** chaque niveau.

### 2.9 Ce qui rend une run creuse ou frustrante

| Défaut | Exemple | Parade dans ce plan |
|---|---|---|
| La solution bloquée derrière un tirage | *Blue Prince* [4] | Aucun tirage dans un niveau. |
| Devoir deviner | *Let's! Revolution!* a chassé les situations à pile ou face [14]. | L'information reste parfaite. |
| Un boss qui change les règles | Le boss final de *FTL* apportait trop de mécaniques nouvelles. *Into the Breach* a voulu une fin qui demande des compétences déjà pratiquées [19]. | L'heure de pointe est annoncée et n'utilise que des mécaniques connues (§5.9). |
| La puissance qui remplace l'adresse | Critique répandue de la méta-progression (surtout des forums : pas une source). | La méta rend plus fort, mais le car la plafonne, et la moitié des pièces paie le beau jeu (§5.16). |
| Une run trop longue pour le téléphone | Une salle d'*Archero* dure moins d'une minute [11]. | 8 niveaux, une pause possible à tout moment. |
| Un mot qui ment | Dans *Word Play*, « vies » est devenu « coups » : perdre une vie pour un mot juste n'avait pas de sens [20]. | Des noms qui disent ce qu'ils font : patience, tickets, rues. |
| Des règles peu claires | Justin Ma (*Into the Breach*) sacrifie une bonne idée si elle n'est pas claire, et préfère l'animation au texte [21]. | Une icône et une ligne par règle. |

### 2.10 Les jeux déterministes qui ont pris une structure de run

| Jeu | Ce qui est fixe et visible | Où vit le hasard | La leçon pour *Bouchon !* |
|---|---|---|---|
| *Into the Breach* (2018) [6] [19] [27] | Les attaques ennemies sont annoncées avant le tour. | Les missions, les récompenses. | Une jauge de run unique. Une seule annulation forte. Une fin sur des compétences connues. |
| *Hoplite* (mobile) [22] | Tour par tour, déterministe : les ennemis répondent de façon prévisible. | Les étages générés. | Un sanctuaire par étage : se soigner ou prendre un pouvoir. Un puzzle déterministe tient une run sur téléphone. |
| *Desktop Dungeons* [23] | Ses énigmes sont petites, sans chance, souvent visibles d'emblée. | Les donjons du mode principal. | Les énigmes servent de tutoriels avancés et ouvrent les yeux sur de nouvelles façons de jouer. |
| *868-HACK* [8] | Une grille de 6×6, des coûts affichés. | Les étages. | Le pari sur soi, chiffré à l'avance. |
| *Mini Metro* [12] | Les règles du réseau. | Les stations, les améliorations proposées. | Un jeu de transport tient une structure de run. Deux options suffisent. |
| *Dorfromantik* [24] | Les tuiles posées. | L'ordre des tuiles. | Les quêtes sont posées sur le plateau comme des demandes, sans punir qui joue pour le plaisir. |
| *Puzzle Rush* (Chess.com) [25] | Chaque problème d'échecs a une solution. | L'ordre des problèmes. | Cinq minutes, des problèmes de plus en plus durs, trois erreurs permises. |
| *Good Sudoku* [26] | Les règles du sudoku. | Les grilles. | Chaque indice ajoute un outil à la boîte du joueur. Le savoir est la vraie progression. |
| *Word Play* [20] | Les règles d'orthographe. | Les lettres. | Des manches spéciales à contrainte lisible (« un mot de six lettres »). |
| *Let's! Revolution!* [14] | La logique du démineur. | Les labyrinthes. | Jamais de choix à l'aveugle. La boutique entre les niveaux. |
| *Spelunky*, défi du jour [17] | La graine du jour. | Rien, ce jour-là. | Une tentative « officielle » donne du poids. |
| *Blue Prince* [4] | Les énigmes. | Le tirage des pièces. | Contre-exemple : ne jamais mettre la solution derrière un tirage. |

---

## 3. Ce que « roguelike » veut dire pour *Bouchon !*

### 3.1 La définition

**Une Tournée est une suite de 8 niveaux générés. Une même réserve passe de l'un à l'autre : la patience, les bonus, les tickets. On choisit ses rues et ses outils entre les niveaux. Une défaite coûte, sans tout effacer. Chaque niveau reste prouvé gagnable sans rien.**

*Bouchon !* a déjà ce qui manque à beaucoup de roguelikes :
- un générateur rapide, déterministe, réglable ;
- un solveur exact, qui prouve chaque niveau ;
- des joueurs simulés, qui mesurent la difficulté ;
- une défaite expliquée, avec une frise qui montre jusqu'où la partie restait gagnable.

Il lui manque trois choses : **une conséquence qui dure, des choix entre les niveaux, et des ressources qui comptent.** La Tournée les apporte.

### 3.2 Les règles de la Tournée, sous sa forme complète

C'est la Tournée telle qu'elle sera après l'étape 4a du plan (§7). La première étape n'en garde qu'une partie.

- **Longueur.** 8 niveaux en trois quartiers : 3, 3, puis 2 niveaux. Le 3ᵉ et le 6ᵉ niveau sont des **pics**. Le 8ᵉ est l'**heure de pointe**, annoncée dès l'accueil (C3).
- **Patience.** 3 points pour toute la run (C10, G9). Une défaite ou un abandon en coûte un. À zéro, la run s'arrête.
- **Réserve.** La run a ses propres bonus, par exemple 2 Annuler, 1 + Place et un troisième tiré au départ (C11, G6). La réserve de la campagne n'y entre pas. Ce qui reste à la fin est perdu.
- **Après chaque niveau gagné.**
  - Un **relevé** de quelques secondes montre les places occupées coup par coup, avec la ligne du par (C21, G20).
  - On choisit **une récompense parmi trois** : une relique, un bonus ou des tickets (C7).
  - On choisit **une rue parmi deux** pour le niveau suivant (C2, G2). Chaque rue montre sa taille, ses mécaniques, son **allure** (fluide, dense ou bouchée) et sa récompense (C13).
- **Avant chaque niveau**, on peut **parier** une ou deux places, jamais sous le par, contre des tickets (C12, G10).
- **Les tickets** (C5) se dépensent au **kiosque**, entre deux quartiers (C6, G7) : bonus, relique, point de patience, sonde (C14). On peut y revendre un bonus.
- **Les quartiers** ont chacun une règle lisible : beaucoup de bus, une couleur en groupes, deux garages… (C15, G12).
- **Les panneaux d'affluence** durcissent la run, au choix du joueur (C19).
- **Le car**, à l'accueil, emporte des pièces achetées au Dépôt : 2 places, plus une par panneau posé, deux au plus (T11, §5.16).
- **Le bilan** réunit les huit relevés et fait tourner le compteur de kilomètres, la monnaie du Dépôt (T10). Les étoiles de la Boutique sont une question ouverte (§9, question 6).

### 3.3 Pourquoi cette direction

- **Les deux chercheurs convergent sur l'essentiel.** Ils ont travaillé séparément et arrivent aux mêmes piliers :

  | Pilier | Claude | Gemini |
  |---|---|---|
  | Le hasard entre les niveaux, jamais dedans | §1.6 | Tension 1 |
  | « Prouvé sans rien » par défaut ; « avec ta poche » seulement pour un niveau à outil | §1.6, C18 | Tension 2, G6 |
  | Une run courte, en trois blocs, finie par un pic annoncé | C1, C3 | G1, G12 |
  | 3 points de patience, liés à la frise | C10 | G9 |
  | Une réserve de bonus qui meurt avec la run | C11 | G6, Tension 3 |
  | Deux niveaux au choix | C2 | G2 |
  | Le pari sur soi | C12 | G10 |
  | Une monnaie et une boutique de run | C5, C6 | G7 |
  | Des paliers choisis | C19 | G15 |
  | Une méta-progression qui reste d'une run à l'autre | C20 | G16 |
  | La courbe d'occupation après le niveau | C21 | G20 |
  | La run du jour | C16 | G14 |

  Les deux chercheurs proposaient une méta **horizontale** : plus de choix, pas plus de force. Guillaume a demandé l'inverse, le 29/11/2026 : récupérer des choses qui permettent d'aller plus loin. La méta devient donc **verticale et bornée** : le Dépôt et le car, puis des options (les profils, les missions). Onze recherches de plus ont été menées pour la concevoir (`meta/`).

- **La faisabilité est bonne.** Presque tout tient dans les deux familles de modificateurs qui ne coûtent rien à la preuve (§4.2). Le gros du travail est dans l'application, pas dans le moteur.
- **Elle répond au joueur.** Il trouve le jeu facile et n'utilise jamais ses bonus. Dans la Tournée, perdre coûte ; les bonus n'appartiennent qu'à la run ; aucune étoile n'est perdue en s'en servant ; et il choisit lui-même sa difficulté.
- **Ce que j'ai pris à chacun.**
  - À Claude : la structure, le tableau des promesses de résolubilité, la sonde, les reliques de gain, l'axe instructif sourcé.
  - À Gemini : les contrats à risque, la trousse fermée, l'autopsie de la défaite, et une remarque juste. Aujourd'hui, le jeu *punit* l'usage des bonus : + Place et l'Aimant font perdre ★★ et ★★★.
- **Ce que j'ai laissé.** Le concept B de Gemini ajoute au concept A des profils (G16), une marge reportée (G4), des synergies qui changent la physique du plateau (G8) et des prolongations (G3). Il apporte plus de règles, et plusieurs sortent du modèle du solveur (§4.5). J'en garde la feuille de route à deux voies (G2) et l'atelier (G7). Les profils (G16) et les prolongations (G3) reviennent avec la méta, à l'étape 4b, sous la forme des profils de départ (T19) et du Service de nuit (T22).

### 3.4 Une Tournée, minute par minute

Un téléphone, en portrait. Les durées sont des hypothèses (1,5 à 2,5 minutes par niveau). Tout ce qui est décrit existe après l'étape 4, sauf la fiche du bilan, qui vient à l'étape 6.

*Cette visite date d'avant la révision des reliques du 30/11/2026 (§5.13) : Gros porteurs et Rotation y gardent leurs anciennes règles, et sortent hors de leur quartier.*

**Au départ** : 3 points de patience (trois klaxons en haut de l'écran) ; réserve de 2 Annuler, 1 + Place et 1 Grue ; 0 ticket. Quartiers tirés : Gare, Zone d'activités, Écoles. Heure de pointe annoncée : « 4 places ouvertes, une couleur en groupes ».

| Temps | Écran | Ce qu'on voit et ce qu'on fait | La décision |
|---|---|---|---|
| 0:00–0:40 | Accueil | En haut, la règle de l'heure de pointe. Dessous, les klaxons et la réserve. On pose un panneau d'affluence : **Embouteillage** (les rues prennent une allure de plus). Le car passe de 2 à 3 places : on y met la Dépanneuse, le Sursis de pointe et le Klaxon d'or (§5.16). | Quel panneau ? Quelles pièces ? |
| 0:40–2:20 | Niveau 1, Gare, fluide | Pas de carrefour au premier niveau. Une couleur voyage en groupes. Le bandeau affiche une marge de 2. On parie une place. On gagne sans dépasser le par. | Parier ? |
| 2:20–2:40 | Relevé, récompense | La courbe reste sous la ligne dorée du par. 3 de base, +2 pour le par, +1 sans annulation, +3 pour le pari : 9 tickets. Trois cartes en colonne : la relique **Gros porteurs**, 1 Annuler, ou 5 tickets. On prend Gros porteurs. | Une relique, un bonus, ou des tickets ? |
| 2:40–2:55 | Carrefour | Deux rues, l'une au-dessus de l'autre : 6×7 fluide (+3 tickets) ; 6×8 dense, riche en bus (+6). Avec Gros porteurs, on prend la dense. | La synergie, ou la sécurité ? |
| 2:55–5:00 | Niveau 2, dense | Un faux pas à 4 places sur 5. On annule : il reste 1 Annuler. Victoire, sans tenir le par. | Annuler tout de suite, ou chercher une issue ? |
| 5:00–5:20 | Récompense | On prend 5 tickets. Pas de carrefour : le niveau suivant est le pic du quartier. | |
| 5:20–7:40 | Niveau 3, pic | Bouchon : −1 patience. La frise montre que la partie était encore gagnable trois coups plus tôt. La Dépanneuse ouvre une place pour le second essai. On rejoue le niveau et on gagne. | Où ai-je raté ? La frise le montre. |
| 7:40–8:30 | Kiosque | Une vingtaine de tickets (les montants sont à régler). Un point de patience ou la relique **Rotation** ? On reprend le point. | Patience, ou relique ? |
| 8:30–10:20 | Niveau 4, Zone d'activités | Deux garages. La marge vaut 1 : pas de pari. Victoire au par. | |
| 10:20–12:20 | Niveau 5, bouchée | On a choisi la rue bouchée pour ses 8 tickets. Victoire de justesse, sans bonus. | Risquer la rue bouchée ? |
| 12:20–14:40 | Niveau 6, pic | À deux départs de la fin, 4 places prises sur 5. On ouvre la + Place au bon moment : pas de point perdu. | Dépenser + Place maintenant, ou la garder pour l'heure de pointe ? |
| 14:40–15:20 | Kiosque | On achète une **sonde**. | |
| 15:20–16:50 | Niveau 7, Écoles, fluide | Beaucoup de bus : Gros porteurs paie. | |
| 16:50–19:20 | Niveau 8, heure de pointe | 4 places, une couleur en groupes, 7×9. À mi-partie, un doute : la sonde répond « encore gagnable ». Un bus enfoui bloque la couleur de tête : la Grue le sort. Victoire. | Sonder maintenant, ou plus tard ? |
| 19:20–20:00 | Bilan | Huit courbes, un point perdu puis racheté. Le compteur tourne : 120 km (100 km, multipliés par 1,2 pour l'affluence 2). Première victoire à cette affluence : un galon, et 100 km de prime. Une fiche facultative : « La marge d'un tampon ». | Que lui acheter au Dépôt ? |

**Ce que le joueur a fait de ses bonus.** Il a annulé une fois, ouvert sa + Place au moment critique, sorti un bus avec la Grue, et acheté une sonde. Chaque bonus a été une décision. C'est le comportement qui manque aujourd'hui.

### 3.5 La variante : la Tournée du jour

- **L'idée** (C16, G14). Une graine tirée de la date donne à tous la même Tournée courte : 5 niveaux, une réserve fixe, les mêmes rues et les mêmes tirages.
- **Le socle existe.** Le défi du jour de la 1.0 aura déjà la graine de date, le même niveau en natif et en WASM, une archive et un texte de partage. Sa conception doit permettre une run du jour (`docs/v1.0.md`, §2.4).
- **Le premier essai est l'essai officiel.** Le défi du jour de la 1.0 donne des essais illimités et note la réussite au premier essai. La Tournée du jour fait de même. Les essais suivants sont de l'entraînement. Cela remplace l'« essai unique » de C16 et G14, sans contredire la 1.0.
- **Elle vient à l'étape 5** (§7).

---

## 4. Les quatre tensions et nos réponses

### 4.1 Le hasard : entre les niveaux, jamais dedans

**La réponse.** Le hasard vit entre les niveaux. C'est du hasard d'entrée : on le voit avant de décider [3]. Il décide :
- les rues proposées au carrefour ;
- les récompenses et les reliques tirées ;
- le stock du kiosque ;
- la règle des quartiers et celle de l'heure de pointe.

Une fois la rue choisie, le niveau est généré, puis montré en entier. Il n'y a aucune file cachée et aucun tirage en cours de partie.

**Ce qu'on perdrait avec du hasard dans le niveau** (file cachée, arrivées tirées) :
- **La mesure.** Les joueurs simulés lisent toute la file. Avec une file cachée, la preuve ne coûte rien, mais la calibration devient un chantier L (`faisabilite.md`, §2c).
- **La garantie.** Elle deviendrait « gagnable avec le recul ». La chance entrerait dans le résultat.
- **La défaite expliquée.** « Il fallait savoir ce qui venait » serait injuste.
- **Le par et la 3ᵉ étoile**, qui supposent qu'on peut tout lire.

**Ce qu'on perd avec du hasard entre les niveaux** : une run peut tomber sur de mauvaises offres. Les parades :
- toujours une option sûre (des tickets) ;
- un tirage en sac (C7), qui évite les longues séries sans la relique voulue ;
- deux rues au choix, pas une.

**Le déterminisme est déjà prouvé** (mesuré, v0.3.1). 200 niveaux générés avec des paramètres de run donnent la même empreinte en natif et en WASM. Trois pièges sont à éviter dans le code de run : `macroquad::rand`, semé par l'horloge ; l'ordre d'un `HashMap` ; `sin` ou `powf` dans les paramètres (`faisabilite.md`, §4).

**Un point pour la 1.0 : Mélanger.** `docs/v1.0.md` hésite entre une permutation tirée au hasard et une permutation choisie. Tirée au hasard et appliquée sans aperçu, ce serait du hasard de sortie au milieu d'un niveau. Je recommande la permutation choisie, ou au moins un aperçu avant de valider (§9, question 11).

### 4.2 La garantie de résolubilité : « prouvé sans rien »

`faisabilite.md` (§2) range les modificateurs en trois familles, (a), (b) et (c). J'y ajoute deux cas : la morsure jusqu'au par (a′) et l'outil obligé. L'étude a mesuré deux faits décisifs :
- une contrainte passée au générateur **avant** la génération change le genre du niveau, presque pas sa difficulté ;
- une contrainte posée **après** la génération mord fort, mais il faut prouver à nouveau le niveau.

| Famille | Exemples dans la Tournée | Promesse | Coût pour la preuve |
|---|---|---|---|
| **(a) Avant la génération** | quartiers, allures, heure de pointe, « une couleur de moins », panneau Embouteillage | prouvé sans rien, avec la règle | aucun |
| **(a′) Morsure après coup, jusqu'au par** | pari des places, panneau Travaux | prouvé sans rien, avec la morsure | aucun (voir plus bas) |
| **(b) Marge** | réserve de run, place de dépannage, patience, tickets, sonde | prouvé sans rien ; ce qu'on porte est en plus | aucun ; l'indice et la frise restent justes |
| **(c) Verbe nouveau** | marche arrière ; le banc, s'il est ajouté à un niveau qui ne l'avait pas | prouvé sans rien, si le verbe est facultatif | M s'il est facultatif ; L si le solveur doit le jouer |
| **Outil obligé** (plus tard) | un niveau qui exige + Place (C18, G6) | **gagnable avec ce que tu as en poche** | M pour + Place ; L pour l'Aimant |

**Pourquoi le pari ne coûte rien.** Le par est le pic d'occupation d'une solution trouvée par le solveur (`compute_par`, `src/gen.rs:583`). Un test vérifie que chaque niveau se gagne avec seulement `par` places (`src/gen.rs:1484-1488`). Fermer des places **jusqu'au par** laisse donc une solution connue. En dessous, il faut une nouvelle preuve, et elle échoue souvent : en Expert, une place fermée après coup a rendu 72 niveaux sur 80 ingagnables (mesuré, v0.3.1). On ne descend donc jamais sous le par.

**La promesse de la Tournée, en une phrase.** Chaque niveau est prouvé gagnable avec son genre, sa difficulté et ses morsures, avec les seules places ouvertes, et sans aucun bonus.

**Une conséquence utile.** Une défaite ne vient jamais d'un niveau impossible. Elle vient toujours d'un coup du joueur, et la frise peut le montrer.

**Deux points de vigilance.**
- **Le générateur abandonne un garage en silence** quand la grille est pleine : 4 % à 28 % des niveaux selon les réglages (mesuré, v0.3.1). Une règle annoncée (« deux garages ») doit donc être relue sur le niveau livré. S'il ne l'a pas, on regénère avec la graine suivante (brique B2).
- **Mélanger et la Grue sont relus par le solveur** (vérifié à l'étape 0, sur la v0.9.0). `Model::from_state` relit la couleur de chaque véhicule (`src/solver.rs:458`) et les places occupées. Sur 3 000 niveaux aux réglages de la run, les 26 295 solutions trouvées après une Grue ou un Mélanger se rejouent et gagnent dans le moteur. L'indice, la frise et la sonde resteront justes après ces bonus (`etape0/rapport.md`, §4).

### 4.3 La difficulté : la bande visée, et la mesure du joueur

**Trois faits mesurés** (`faisabilite.md`, v0.3.1 ; refaits sur la v0.9.0, `etape0/rapport.md`, §2) :
1. **Le générateur recale la difficulté.** Avec une place ouverte de moins avant génération, l'anticipateur ne perd que 0,06 en Difficile et 0,04 en Expert (v0.9.0 : 0,07 et 0,04). La run doit donc fixer **elle-même** la bande visée. Le générateur la suit à peu près : 0,77 obtenu pour une bande de 0,75 à 0,85.
2. **Avec les taux du mode infini, une run est presque ingagnable.** Sur 10 niveaux à une seule vie, l'anticipateur réussit 0,3 % de ses runs en Difficile et 0 % en Expert (v0.9.0 : les mêmes).
3. **Une place de plus pèse énormément.** Avec +1 place ouverte, l'anticipateur passe de 0,59 à 0,81 en Difficile, et de 0,34 à 0,71 en Expert (v0.9.0 : 0,59 à 0,82, et 0,33 à 0,70). Sur 10 niveaux à 2 échecs permis, sa réussite de run passe de 4 % à 48 % en Difficile (v0.9.0 : 3,9 % à 48,8 %).

**Le calcul de la run** (calcul ; même méthode que `faisabilite.md`, §3, qui donne 0,74 pour 8 niveaux, 2 échecs et 50 %). Chaque niveau est gagné avec la probabilité p. Un échec fait rejouer le même niveau depuis le début.

| p par niveau | 0 échec permis | 1 | **2 (3 points)** | 3 |
|---|---|---|---|---|
| 0,70 | 6 % | 20 % | 38 % | 57 % |
| 0,75 | 10 % | 30 % | 53 % | 71 % |
| 0,80 | 17 % | 44 % | **68 %** | 84 % |
| 0,85 | 27 % | 60 % | 82 % | 93 % |
| 0,90 | 43 % | 78 % | 93 % | 98 % |
| 0,95 | 66 % | 93 % | 99 % | 100 % |

Pour 8 niveaux à 2 échecs permis : une run sur deux demande p ≈ 0,74 ; deux sur trois, p ≈ 0,80 ; quatre sur cinq, p ≈ 0,84 (calcul).

**Ce tableau vaut pour les bots, pas tel quel pour un humain.** Il suppose que chaque essai est indépendant. C'est vrai pour l'anticipateur. Ce ne l'est pas pour Guillaume : quand il rejoue un niveau, il a vu la frise et connaît le piège. Son second essai réussit plus souvent que le premier. Pour lui, ces chiffres sont donc des **bornes basses** de la réussite de run. Ce qui compte, c'est la part de runs qu'il perd vraiment (étape 1).

**Le joueur n'est pas l'anticipateur.** Avec la v0.1, des niveaux où l'anticipateur gagnait 0,9 à 1,0 ont été jugés « très faciles » par Guillaume (`docs/levels.md`). Les bots donnent donc **un ordre** entre les réglages, pas une prédiction. La conséquence pour le plan :
- la bande de 0,70 à 0,80 n'est qu'un **point de départ** pour les bots ;
- le levier est `look` ;
- l'étape 1 mesure le **taux de victoire de Guillaume par niveau**, au premier et au second essai, sur son téléphone, puis règle la bande sur lui.

**Pourquoi le taux par niveau, et pas la part de runs gagnées.** Sur 10 runs, la part de runs gagnées a un écart type de 15 points ; à 95 %, l'intervalle fait ±29 points (calcul). Les mêmes 10 runs donnent plus de 80 premiers essais : le taux par niveau se connaît alors à ±9 points à 95 % (calcul). Pour repasser du niveau à la run, on calcule niveau par niveau : la formule à taux unique du tableau ci-dessus surestime la run de 6 à 8 points, parce que les niveaux ne sont pas tous aussi durs (`meta/mesures.md`, §2.2).

**La cible, avec une méta qui rend plus fort.** Les deux runs sur trois valent **au front** : l'affluence la plus haute où Guillaume les tient. À l'affluence 0, la Tournée part vers 60 % et finit vers 70 % quand le car est plein. La bande ne lit jamais le Dépôt. Voir `meta/proposition.md`, §4, et la question 1 du §9.

**« Reprendre là » coûte un point et un ticket** (Q3, décidée le 29/11/2026). Après une défaite, on paie un point et on rejoue le niveau depuis le début ; le tableau s'applique tel quel. Avec un ticket de reprise, acheté au kiosque, un second essai part du dernier état gagnable et réussit bien plus souvent : il faut simuler l'anticipateur depuis la frise pour le chiffrer (brique B10).

**Pourquoi les bonus serviraient enfin.** Quatre conditions, réunies seulement dans une run :
1. **Perdre coûte** un point de patience. Aujourd'hui, Recommencer est gratuit.
2. **La réserve meurt avec la run.** Garder un bonus « au cas où » ne rapporte rien. Le bilan ne compte **pas** les bonus restants dans le score : sinon, on récompenserait la thésaurisation. (Le concept de Claude les comptait, §3.1 de sa recherche ; c'est contraire à C11.)
3. **Les niveaux sont plus serrés que ceux de la campagne.** La marge passe du niveau à la poche du joueur.
4. **Un bonus ne coûte aucune étoile.** Dans la campagne, + Place et l'Aimant font perdre ★★ et ★★★ (remarque de Gemini, Tension 3). La run ne donne pas d'étoile par niveau.

Et on **mesure** l'usage : nombre de bonus utilisés par run, part de la réserve inutilisée (étape 2).

### 4.4 La coexistence avec le reste du jeu

| Système | Ce qui se passe dans la Tournée | Appui dans `faisabilite.md` |
|---|---|---|
| **Campagne** | Intacte. La Tournée a son propre `PlayKind::Run` et n'appelle jamais `campaign_won` ni `set_done`. | §6 |
| **Mode infini** | Intact. Ses paramètres (`endless_params`) sont figés par ses tests. La run a sa propre fonction de paramètres et ses propres graines. | §6 |
| **Défi du jour** (1.0) | Intact. La Tournée du jour réutilise sa graine de date et sa version figée du générateur. | §4 |
| **Banc** (1.0) | Une mécanique de niveau. Le mode infini l'a depuis la v0.5.0 ; la Tournée l'utilise comme genre de rue (§5.17). | |
| **Étoiles** | Aucune étoile par niveau : `endless_won` en crédite à chaque victoire, il ne faut pas l'appeler. En fin de run, deux options (§9, question 6) : 1 à 3 étoiles au porte-monnaie seulement, par une nouvelle fonction publique (`add_stars` est privée), ou aucune étoile, les kilomètres étant la monnaie de la Tournée. Jamais au total qui ouvre l'Expert et les chapitres. | §6 |
| **Méta de la Tournée** | Une clé de sauvegarde à part, `bouchon_meta_v1` : kilomètres, pièces achetées, galons, records. Les kilomètres s'écrivent avec la clôture de la run, dans la même écriture. | §4 |
| **Boutique** | Inchangée. Des prouesses de run (`Feat`) peuvent ouvrir des cosmétiques. Le kiosque est autre chose : il vend contre des tickets, qui ne sortent pas de la run. | §5, §6 |
| **Bonus** | La réserve de la campagne n'entre pas dans la run. `record_win` n'est pas appelé : pas de bonus global gagné, pas de seuil de déblocage avancé. | §6 |
| **Aides** | Recommencer et abandonner coûtent un point. L'indice disparaît ; la sonde le remplace. « Reprendre là » devient une ressource. Le bouton de secours puise dans la réserve de run. Le compteur d'échecs ne passe pas d'un essai à l'autre. | §6 |
| **Sauvegarde** | Une clé à part, `bouchon_run_v1`. On y garde le niveau en cours lui-même (`LevelDef`, environ 1,3 Ko) et les choix proposés : une mise à jour du générateur ne change pas une run en cours, et fermer l'appli ne retire pas le tirage. La pénalité d'une défaite s'écrit au moment où elle est constatée. | §4 |
| **Interruption** | Entre deux niveaux d'abord (B7). Puis au coup près, par un journal d'actions rejoué dans le moteur (B8), écrit après chaque coup : rien ne garantit qu'Android laisse tourner une image après la pause. | §4 |
| **Menu** | La colonne est pleine. La ligne « Mode infini » se coupe en deux boutons : « Infini » et « Tournée ». | §5 |

### 4.5 Les chiffres des chercheurs, vérifiés

| Chiffre | Où | Verdict |
|---|---|---|
| +1 place : 0,59 → 0,81 (Difficile), 0,34 → 0,71 (Expert) | C9 | Exact (`faisabilite.md`, §2). |
| Réussite de run de 4 % à 48 % avec +1 place partout | C9 | Exact (§3, 10 niveaux, 2 échecs). |
| Une place fermée après coup : 0,53 → 0,21 | C12 | Exact (§2), sur les 61 niveaux sur 80 restés gagnables. |
| 0,77 obtenu pour une bande de 0,75 à 0,85 ; « un niveau sur deux » dans la bande ± 0,05 | C13 | Exact : 45 sur 80 (§2). |
| 4 niveaux sur 80 « inconnus » à 200 000 nœuds | C18 | Exact (§2c). |
| Garages perdus : 4 % à 28 % | C3 | Exact (§1). |
| 46 %, 62 %, 91 %, 98 % de runs gagnées (9 niveaux, 2 échecs) | Claude §1.6 | Calcul de Claude, absent de `faisabilite.md`. Je le retrouve à l'identique. |
| 1,5 à 2,5 min par niveau ; 20 à 25 min par run | C1, C4 | Hypothèse, présentée comme telle. |
| « Le par est une borne haute atteignable » | C12 | Exact : vérifié dans le code (`src/gen.rs:583` et `:1484`). |
| Générateur et solveur « en ≤ 63 ms » | Gemini §2 | Chiffre du brief (mode infini, ordinateur). Dépassé : 70,5 ms au pire en Difficile, 136 ms en réglages extrêmes, et 0,3 à 1,4 s estimés sur un téléphone d'entrée de gamme. |
| Générer les deux rues d'avance, « en arrière-plan » | G2 | Contredit : il n'y a pas de fil en WASM ; `faisabilite.md` le déconseille (§1). |
| « Génération < 100 ms sur mobile » | Gemini, jalon 1 | Contredit : le niveau courant est estimé à 0,05 à 0,3 s sur téléphone. À mesurer (étape 0). |
| Le banc = « +1 octet d'état », modélisation « simple à moyenne » | Gemini, Tension 2 ; G5 | Contredit : 4 à 6 bits de clé, `feasible` sur deux couleurs, `is_stuck` change, bots : L (§2c). Sans objet après la 1.0, qui le construit. |
| Anticipateur à 0,25–0,35 par niveau en haut palier | Gemini, Tension 3 ; G15 | Sans source. (calcul) À 0,30 par niveau, 8 niveaux et 2 échecs permis, l'anticipateur gagne 0,2 % de ses runs, et 1,8 % avec 5 échecs. Écarté comme cible. |
| Niveau à outil avec l'Aimant : « moyen » | G6 | Contredit : + Place est S–M, l'Aimant L (§2c). |
| Le cône de chantier = « une barrière k = 1 sur une place » | G4 | Faux dans le modèle : les barrières coupent des voies, pas des places. C'est un objet nouveau. |
| Le Puriste : « 6 quais » | G16 | À risque : au-delà de 5 places ouvertes, les bandes ne sont pas calibrées, et 49 % à 73 % des niveaux ratent leur cible (§1). |
| Palier 1 : « départ à 4 quais » | G15 | Ne mord pas s'il est appliqué avant la génération (−0,06 / −0,04). Il doit passer par la bande ou par une morsure après coup. |

Trois idées de Gemini cassent une hypothèse du modèle (`faisabilite.md`, §2 et §1) :
- **Départ anticipé** (G5) : la file vaut la somme des capacités. Un véhicule parti avec un siège vide laisse un passager sans siège : la défaite est certaine.
- **Place temporaire** (G8, « Grand format ») : `feasible` suppose que les places ne font que se remplir. Une place qui se referme sort de ce cadre.
- **Cône de chantier** (G4) : un objet nouveau à faire entrer dans l'état et la clé du solveur.

---

## 5. Le contenu de la run

Chaque élément donne ses numéros d'idée, sa règle en 2 à 4 phrases, son effet sur le solveur et le générateur, et l'étape du plan (§7) où il entre.

### 5.1 La structure : 8 niveaux en trois quartiers (C1, G1)

- **Règle.** Une Tournée compte 8 niveaux : un quartier de 3, un de 3, puis un de 2. Les niveaux 3 et 6 sont des pics ; le niveau 8 est l'heure de pointe. Le kiosque ouvre entre deux quartiers. La Tournée se met en pause à tout moment.
- **Pourquoi 8.** Le calcul de `faisabilite.md` couvre 8 niveaux. Claude en proposait 9, Gemini 7. Avec 8 niveaux et 1,5 à 2,5 minutes par niveau, une Tournée dure 15 à 20 minutes, choix compris (hypothèse).
- **La forme des niveaux.** Elle suit la rampe du mode infini Difficile, avec 5 places ouvertes et 2 cadenassées, comme le défi du jour de la 1.0. Le niveau i de la Tournée (i de 1 à 8) prend la grille, les couleurs et les véhicules du niveau **7 + 5(i − 1)** de cette rampe, soit du 7ᵉ au 42ᵉ.
  - **Pourquoi pas 6 + 5i**, la première version de ce plan. Dans la rampe, tout niveau 6, 11, 16… est une **respiration** : une couleur de moins, une densité et une tension plus basses. Avec 6 + 5i, les 8 niveaux seraient des respirations. À bande égale, la run se gagne alors 67,9 % du temps au lieu de 48,4 % (mesuré, `meta/mesures.md`, §2.4).
  - **La bande seule ne fixe donc pas la difficulté** : elle se choisit avec la rampe. La difficulté vient surtout de la bande visée de la run.
- **Solveur et générateur.** Chaque profondeur reçoit ses paramètres, avec une bande visée fixée par la run. Le pic a `tier` 1, l'heure de pointe `tier` 2. Une fonction publique construit ces paramètres, sans toucher à `endless_params` (B2). Elle retire le banc que la rampe pose au 7ᵉ niveau (§5.17, décidé le 02/12/2026). La graine d'un niveau dérive de la graine de run et de son index. Rien ne change dans le solveur.
- **Étape** : 1.

### 5.2 La patience (C10, G9)

- **Règle.** La Tournée a 3 points de patience, montrés par trois klaxons. Une défaite ou un abandon en coûte un, et fait rejouer le même niveau depuis le début. À zéro, la run s'arrête et le bilan s'affiche. Le kiosque peut rendre un point, 4 au plus.
- **Pourquoi.** Trois erreurs, c'est le format de *Puzzle Rush* [25]. Une jauge basse et unique, c'est le réseau d'*Into the Breach* [6].
- **Solveur et générateur.** Rien. Comme chaque niveau est gagnable sans rien, un joueur parfait ne perd jamais de patience.
- **Étape** : 1.

### 5.3 Les aides pendant la run

- **Règle.** Recommencer coûte un point. L'indice gradué disparaît. « Reprendre là » est retiré à l'étape 1. Il revient à l'étape 2 comme **ticket de reprise**, vendu au kiosque : on paie le point de patience, et on repart du dernier état gagnable au lieu du début. Le bouton « Rejouer » après une victoire est masqué.
- **Pourquoi.** Sans cela, les aides gratuites contournent toute sanction (`faisabilite.md`, §6). Et le ticket de reprise garde la boucle « je vois mon erreur, je la corrige » de G9, à un prix.
- **Solveur et générateur.** Rien : « Reprendre là » utilise déjà `solve_state`. Brique B4 (S).
- **Étape** : 1, puis 2 pour le ticket de reprise.

### 5.4 La réserve de run (C11, G6, G11)

- **Règle.** La run part avec sa propre réserve, par exemple 2 Annuler, 1 + Place et un troisième bonus tiré au départ (Aimant, Mélanger ou Grue). Annuler n'est plus illimité : chaque annulation prend une charge. La réserve de la campagne n'y entre pas. Ce qui reste à la fin est perdu, et n'entre pas dans le score.
- **Pourquoi.** « Ce qui ne se garde pas se dépense » (C11). Une annulation rare rend chaque usage réfléchi, comme l'annulation limitée d'*Into the Breach* [7].
- **Solveur et générateur.** Rien pour + Place et l'Aimant : l'état après usage est représentable, donc l'indice et la frise restent justes (`faisabilite.md`, §2b). Mélanger et Grue : à vérifier (§4.2). Le travail est dans l'interface : `play.rs` lit la réserve globale à 13 endroits en v0.3.1, sans doute plus avec cinq bonus (brique B5, M).
- **Étape** : 2.

### 5.5 Les tickets (C5)

- **Règle.** Chaque niveau gagné rapporte des tickets : 3 de base, +2 si l'occupation n'a jamais dépassé le par, +1 sans aucune annulation, +3 par place pariée. Trois primes au plus, toujours les mêmes, affichées à la fin du niveau. Les tickets ne sortent pas de la run. Les montants sont à régler par simulation.
- **Pourquoi.** Une monnaie donne une mesure commune à une relique, un bonus et un point de patience. Et le savoir-faire de la 3ᵉ étoile (tenir le par) paie enfin à chaque niveau.
- **Solveur et générateur.** Rien : les primes se calculent sur ce que le jeu mesure déjà (l'occupation coup par coup, les annulations).
- **Étape** : 2.

### 5.6 Le kiosque (C6, G7)

- **Règle.** Entre deux quartiers, un kiosque propose cinq articles au plus : des bonus, une relique parmi deux, un point de patience, une sonde, un ticket de reprise. On peut y **revendre** un bonus inutilisé, pour quelques tickets. Le stock vient de la graine. Au dernier kiosque seulement, il peut proposer, une fois et cher, une place ouverte pour le dernier quartier.
- **Pourquoi.** La boutique entre les niveaux crée la rareté [14]. La revente chiffre le prix de la thésaurisation.
- **Pourquoi pas une place pour toute la run**, comme le disait la première version. Achetée au départ, elle porte la run de 60 % à 93 % ; au premier kiosque, à 82 % ; pour le dernier quartier seulement, à 69 % (calcul, `meta/economie.md`, §2.4). Elle achetait la run.
- **Le ticket de reprise reste ici, et seulement ici** (Q3, décidée) : le Dépôt n'en vend pas.
- **Solveur et générateur.** Rien. L'écran de la Boutique se réutilise, à condition de lui passer le porte-monnaie à lire (`faisabilite.md`, §5).
- **Étape** : 2.

### 5.7 La sonde (C14)

- **Règle.** Un objet rare du kiosque. On le touche en cours de partie : il répond « encore gagnable », « perdu » ou « incertain ». Une sonde au plus par kiosque.
- **Pourquoi.** Le solveur devient un objet de jeu. L'information a un prix, donc son usage devient une décision : quand le doute vaut-il une sonde ?
- **Solveur et générateur.** Un appel à `solve_state` avec un budget proche de celui de la frise (50 000 nœuds). Si le budget s'épuise, la réponse est « incertain ». Rien ne change dans la preuve.
- **Étape** : 2.

### 5.8 La carte entre deux niveaux (C7, G5)

- **Règle.** Après chaque niveau gagné, on choisit une carte parmi trois. À l'étape 1, quatre cartes seulement :
  - **Place de secours** : une place cadenassée s'ouvre pour le niveau suivant (b). C'est la seule vraie aide.
  - **Une couleur de moins** (a), avec une bande relevée d'environ 0,1. Sans cela, le générateur recalerait la difficulté.
  - **Un point de patience** (b).
  - **Rue chargée** : un niveau plus dur (bande plus basse, bandeau « difficile ») contre des points (a).

  À l'étape 2, les cartes deviennent des reliques, des bonus ou des tickets, tirées d'un **sac** : chaque relique sort une fois avant qu'une autre ne ressorte. Une option sûre (des tickets) est toujours là.
- **Pourquoi.** Choisir parmi trois donne du contrôle [11]. Le sac évite les longues malchances [13].
- **Solveur et générateur.** Rien. Le tirage dépend de la graine et de l'index. Pour sauter les reliques déjà possédées sans casser le déterminisme, on parcourt le sac dans un ordre fixe.
- **Étape** : 1 (4 cartes), 2 (le sac).

### 5.9 L'heure de pointe annoncée (C3, G12)

- **Règle.** Le 8ᵉ niveau a une règle, tirée au début de la run et affichée tout du long : « 4 places ouvertes », « deux couleurs en groupes », « barrière à 2 départs »… Elle n'utilise que des mécaniques que le joueur connaît. On prépare sa run en fonction d'elle.
- **Pourquoi.** C'est la leçon de *FTL* et d'*Into the Breach* : une fin qui demande des compétences déjà pratiquées [19]. Annoncer donne du sens aux choix d'avant [5].
- **Solveur et générateur.** Les paramètres d'un gros pic, plus la règle. La règle « au plus 2 mécaniques par niveau » reste. On relit le niveau livré ; s'il n'a pas la règle, on regénère. On le génère pendant le dernier kiosque, pour avoir le temps sur téléphone.
- **Étape** : 3.

### 5.10 Le carrefour et les allures (C2, G2, C13)

- **Règle.** Avant chaque niveau, sauf le premier, les pics et l'heure de pointe, deux rues s'offrent. Chaque rue est une carte : la taille de la grille, le nombre de couleurs, les icônes des mécaniques, l'**allure** et la récompense. L'allure dit la difficulté : fluide, dense ou bouchée. Plus elle est chargée, plus elle rapporte.
- **Pourquoi.** C'est du hasard d'entrée [3]. Choisir sa route est une compétence [9] [10]. Deux options suffisent [12] et gardent le choix rapide sur téléphone. Ce n'est pas une carte de nœuds : on choisit un parking décrit par ses paramètres.
- **Solveur et générateur.** On montre les deux cartes, puis on génère seulement la rue choisie, derrière une transition. Il ne faut pas générer les deux d'avance (pas de fil en WASM ; plusieurs dixièmes de seconde estimés sur téléphone). L'allure fixe la bande visée (par exemple 0,85, 0,75 et 0,65, à régler). L'étiquette reste qualitative : le générateur ne tombe dans la bande ± 0,05 qu'une fois sur deux. La graine d'une rue dépend de sa case (profondeur, rue), pas du chemin : c'est la base de la Tournée du jour.
- **Étape** : 3. (La carte « Rue chargée » de l'étape 1 en est l'avant-goût.)

### 5.11 Le pari des places et les contrats (C12, G10)

- **Règle.** Avant un niveau, on peut fermer une ou deux places ouvertes, pour ce niveau seulement. Chaque place pariée rapporte 3 tickets si l'on gagne. Le jeu affiche la marge et ne propose jamais de descendre sous le par. Deux **contrats** s'y ajoutent, repris de G10 : « tenir le par » et « sans bonus ».
- **Pourquoi.** Le risque choisi : le joueur fort se met lui-même en difficulté [8]. Et la morsure est réelle : une place fermée après coup fait tomber l'anticipateur de 0,53 à 0,21 en Difficile (mesuré, v0.3.1).
- **Solveur et générateur.** Rien jusqu'au par (§4.2). Ouvrir une + Place pendant un pari annule la prime : on reste libre de se sauver. Avec 4 places ouvertes, le par vaut souvent 4 selon Claude (non mesuré) : le pari n'est alors pas proposé.
- **Étape** : 3.

### 5.12 Les quartiers (C15, G12)

*Révisés le 30/11/2026 avec l'étude de la variété (`variete/proposition.md`), pour la condition de Guillaume (Q14) : chaque Tournée doit avoir l'air différente, grâce aux objets combinés différemment. Les chiffres viennent des bots, sur la v0.3.2 : trois mesures, plus de 120 000 mesures de niveaux, recomposées en runs.*

- **Règle.** Chaque quartier a un caractère, annoncé à son entrée par une icône et une ligne : Écoles (beaucoup de bus), Vieille ville (grilles étroites), Zone d'activités (deux garages), Gare (une couleur en groupes), Marché (sept couleurs, peu de véhicules longs), Stade (une barrière). Trois quartiers sont tirés par run et annoncés à l'accueil.
  - **Les garages sont réservés à la Zone d'activités**, qui garde les groupes et la barrière de la rampe. Ailleurs, la rampe sans garages. Sans cela, la relique de garage paierait dans tous les quartiers, et plusieurs paires de reliques ne pourraient jamais se lier (`variete/proposition.md`, §4.6 à §4.8).
  - **Chaque quartier porte sa ligne de reliques** (§5.13).
  - **Chaque quartier a un décalage de bande**, réglé une fois, pour rester à ± 5 points de réussite de run du témoin.
- **Ce qu'ils changent** (mesuré, garages réservés à la Zone) :
  - **ce qu'on voit** : 7,8 bus par niveau aux Écoles contre 2,7 dans la rampe ; 11 groupes en Gare contre 4,2 ; 7 couleurs et 26 voitures au Marché ; 40 cases en Vieille ville contre 54 ; 1,9 garage en Zone, aucun ailleurs. Le par, lui, ne bouge presque pas (4,1 à 4,3) ;
  - **un peu la difficulté** : le générateur recale, mais pas tout. À bande égale, une run faite d'un seul quartier va de 45,7 % (Gare) à 59,7 % (Vieille ville), pour 54,0 % au témoin. Sur une vraie Tournée, trois quartiers se compensent : de 43,5 % à 60,6 % selon le décor, écart type 3,5 points (mesuré + calcul). Sur la v0.9.0, avec le banc au 7ᵉ niveau : de 39,6 % (Marché) à 57,2 % (Stade) pour un seul quartier, et de 38,6 % à 59,5 % selon le décor, écart type 4,1 points (`etape0/rapport.md`, §6) ; le banc durcit surtout le 7ᵉ niveau des quartiers à groupes. D'où le décalage de bande.
- **Pourquoi.** Des manches à contrainte lisible, comme dans *Word Play* [20]. Le décor est l'objet de jeu le moins cher : des paramètres, une icône, une ligne. Avec 120 décors ordonnés et l'heure de pointe, deux runs de suite tombent sur les mêmes quartiers une fois sur 20 (calcul).
- **Solveur et générateur.** Des jeux de paramètres. On relit le niveau livré : 3,5 % des garages de la Zone sont perdus en silence (mesuré), et l'on regénère (B2). Aucun niveau de secours sur 42 560 générés. Rien dans le solveur.
- **Étape** : **2** (question 21, décidée le 30/11/2026).

### 5.13 Les reliques de ligne et de style (C8, G8, MB15, MB17)

- **Le principe : les reliques suivent le décor, et demandent des coups.** Chaque quartier a sa **ligne** : une **relique de gain**, qui paie un geste propre au quartier sous une **condition de jeu**, et un **outil**, qui change ce qu'on y fait. **Le sac d'une run** contient les cinq reliques communes et les lignes de ses trois quartiers : 11 reliques sur 17. **Une relique de ligne n'est proposée que pendant son quartier ou celui d'avant.** Le décor annoncé à l'accueil dit donc ce qu'on pourra construire.
- **Les lignes** :

  | Quartier | Relique de gain | Outil |
  |---|---|---|
  | Écoles | **Gros porteurs** : un bus qui part plein dans une cascade rapporte 1 ticket | **Grue à bus** : au début de chaque niveau des Écoles, une Grue offerte, qui ne soulève qu'un bus |
  | Gare | **Voyage en famille** : un véhicule qui part avec deux groupes ou plus à bord rapporte 2 tickets | **Billets de groupe** : dans le quartier en cours ou le suivant, les groupes de 3 voyagent en 2 + 1 ; c'est une marge (§5.14) |
  | Stade | **Ouvreur** : lever une barrière avant que la moitié de la file soit montée rapporte 4 tickets | **Supporters** : lever une barrière recharge 1 Annuler, une fois par quartier, 3 au plus en réserve |
  | Zone d'activités | **Navette du personnel** : la dernière voiture d'un garage, si elle part avant la mi-file, rapporte 3 tickets | **Plan du gardien** : chaque garage montre ses trois prochaines voitures, au lieu d'une |
  | Marché | **Jour de marché** : dans un niveau à 7 couleurs, le premier départ de chaque couleur, avant la mi-file, rapporte 1 ticket | **Double aimant** : au début de chaque niveau du Marché, un Aimant offert, qui fait monter deux couleurs |
  | Vieille ville | **Rotation** : dans la Vieille ville, un véhicule reparti au plus 2 coups après s'être garé rapporte 1 ticket | **Plan de quartier** : une sonde offerte au début de chaque niveau de la Vieille ville |

  Les bonus offerts disparaissent à la fin du niveau.
- **Les reliques communes.** **Sobriété** (la prime du par passe de 2 à 4) pour les Sobres, **Covoiturage** (+1 ticket par départ en cascade) pour les Convois, et les trois marges (§5.14). Gros porteurs quitte les Convois pour les Écoles, Rotation quitte les Sobres pour la Vieille ville. La **prime de convoi** reste une règle de base : dans une même cascade, chaque véhicule après le premier rapporte 1 ticket, 3 au plus par cascade et 6 au plus par niveau.
- **La liaison**, une règle unique (les correspondances de reliques de MB17, en une ligne) : **un départ qui fait payer deux reliques de ligne rapporte 2 tickets de plus**, 6 au plus par niveau. Un bus qui part en cascade et emporte deux groupes, avec Gros porteurs et Voyage en famille, en est une. Elle s'appelle « liaison » pour ne pas se confondre avec le panneau Correspondances (§5.15). Les cartes dorées par paire (MB17) restent à l'étape 7 (question 23).
- **Les plafonds.** Une relique de ligne paie au plus 5 tickets par niveau, une relique commune au plus 3. Aucune ne vise mieux que le par. Une petite étiquette « +1 Gros porteurs » s'affiche au moment du gain, « Liaison +2 » quand deux reliques paient le même départ. Un repère montre la mi-file.
- **Pourquoi.**
  - Les quatre reliques de gain de la première version payaient à peu près la même chose dans chaque run, et comptaient le plateau livré : à la victoire, tous les bus partent. On finissait presque chaque run avec la même main : distance de main 0,12 entre deux runs qui se suivent, 0,12 aussi entre deux runs au même décor, le même ensemble de reliques dans 100 % des runs gagnées (modèle, politique mixte).
  - Compté sur le plateau livré, une relique de ligne rapporte 2,2 à 3,3 fois plus dans son quartier qu'ailleurs, ou ne paie que là (mesuré ; une borne haute, à cause des conditions de jeu). La main suit donc le décor : distance de main 0,63, 0,48 à décor égal, et le même ensemble de lignes dans 5 % des runs gagnées (modèle). Ces conclusions tiennent quand on change les estimations du modèle.
  - 7 paires de reliques de ligne sur 10 peuvent payer un même départ, donc se lier (mesuré + calcul pour la présence des mécaniques, les règles pour le départ) ; lesquelles dépend du décor.
  - Le choix évident n'est pas réglé : la relique la plus forte du moment est prise à environ 90 % quand elle est proposée, ici comme avec la première version (modèle). Il se règle sur des tickets comptés dans les parties (étape 3).
- **Solveur et générateur.** Rien pour les reliques de gain : elles se calculent sur l'historique des coups. Les outils sont de la famille (b) : Billets de groupe coupe les groupes d'un niveau déjà prouvé, et le niveau est prouvé à nouveau (3 669 sur 3 669 l'ont été, mesuré ; 3 494 sur 3 494 sur la v0.9.0) ; le Plan du gardien et le Plan de quartier ne sont que des informations ; la Grue à bus et le Double aimant reposent sur des bonus dont l'état est à vérifier à l'étape 0 (§4.2). Une levée des barrières a été écartée : elle n'aide pas le bot (−0,015 à 0,000 par niveau, mesuré). Aucune relique ne touche la génération : la Tournée du jour reste la même pour tous.
- **Étape** : 3.

### 5.14 Les reliques de marge (C9, G7)

- **Règle.** Elles ajoutent une possibilité sans en retirer. **Une seule active à la fois.** Chacune a sa durée :
  - **Place de dépannage** : une place cadenassée s'ouvre pour le quartier en cours ou le suivant ;
  - **Annulation offerte** : la première annulation de chaque niveau ne prend pas de charge, toute la run ;
  - **Deuxième souffle** : une défaite ne coûte pas de patience, une fois, **dans le quartier où on le prend** ;
  - **Billets de groupe**, l'outil de la Gare (§5.13) : le quartier en cours ou le suivant.

  Les autres outils de ligne ne sont pas des marges : ils donnent un bonus d'un niveau dans leur quartier, rechargent un Annuler par quartier, ou ne sont qu'une information. Deuxième souffle quitte le sac si le car emporte un Sursis du Dépôt : deux pardons ne se cumulent pas (MD16).
- **Pourquoi.**
  - La monotonie protège la preuve : un niveau gagnable sans elle reste gagnable avec elle. Mais +1 place pèse énormément (§4.3) : elle doit être rare et limitée. Sur un quartier entier, elle vaut de +7,8 points de réussite de run (Gare) à +16,0 (Stade) : sa valeur dépend du décor (mesuré + calcul ; +7,0 à +15,9 sur la v0.9.0).
  - **Billets de groupe compte comme une marge** parce que les deux se renforcent : sur un quartier de Gare, avec une place de plus, ils valent +21,6 points au lieu de +18,1 pour la somme (mesuré + calcul ; +19,9 au lieu de +16,6 sur la v0.9.0).
  - **Le Deuxième souffle pour toute la run valait un klaxon** : +16,0 à +16,6 points (mesuré + calcul ; +15,6 sur la v0.9.0), le 4ᵉ klaxon que la question 16 écarte. Limité à un quartier, il vaut +9 à +12.
- **Solveur et générateur.** Rien : la place s'ouvre après la génération, et le modèle connaît les places ouvertes en cours de partie. Billets de groupe : voir le §5.13.
- **Étape** : 1 (Place de secours, comme carte), 2 (Annulation offerte, Deuxième souffle), 3 (Place de dépannage, Billets de groupe). La règle des marges est la question 24, décidée le 30/11/2026.

### 5.15 Les panneaux d'affluence (C19, G15)

- **Règle.** Avant une run, on pose des panneaux qui la durcissent. Chacun vaut des points ; leur somme donne l'**affluence**. Cinq panneaux pour commencer :
  - **Travaux** (3) : une place fermée après la génération, sur **3 rues seulement**, une par quartier (les niveaux 2, 5 et 7). Si la marge y manque, on regénère avec la graine suivante, comme pour un garage perdu (B2). Avec le pari, les places fermées ne descendent jamais sous le par ;
  - **Embouteillage** (2) : toutes les rues prennent une allure de plus ;
  - **Patience courte** (3) : 2 points au lieu de 3 ;
  - **Kiosque cher** (1) : chaque article coûte 3 tickets de plus, et la revente est fermée ;
  - **Correspondances** (1) : deux couleurs groupées de plus partout.

  L'affluence va de 0 à 10. Le record se garde par affluence. **Chaque panneau posé ajoute une place au car**, deux au plus (§5.16).
- **Pourquoi ces corrections.**
  - **Travaux sur chaque niveau** retirait environ 35 points de réussite de run (calcul, `meta/economie.md`, §2.5), loin des 5 à 20 visés. Sur 3 rues, environ 20 [estimation].
  - **Patience courte** retire 19,9 points (mesuré + calcul, `meta/proposition.md`, §4.4) : c'est plus que ses 2 points ne valaient.
  - **Kiosque cher et Correspondances**, à 1 point, retiraient 2 à 4 points [estimation] : moins qu'une place de car. Renforcés, environ 6,6 et 4,9 [estimation].
  - **La règle** : un panneau doit toujours coûter plus que la place qu'il ouvre. Vérifié pour Embouteillage et Patience courte sur les parties mesurées ; à mesurer pour les trois autres (étape 4a).
- **Pourquoi.** Le joueur qui trouve le jeu facile choisit lui-même où il souffre, comme avec le Pacte de *Hades* [16]. Je préfère ces panneaux à l'échelle de 12 paliers de G15 : celle-ci reprend une échelle numérotée connue, et ses cibles (0,25 à 0,35) ne sont pas tenables (§4.5).
- **Solveur et générateur.** Travaux est une morsure jusqu'au par. Embouteillage déplace la bande. Correspondances change le genre : le générateur recale, d'où son petit poids. Il faut relire chaque niveau livré et simuler les combinaisons avec les bots (5 panneaux : 32 combinaisons).
- **Étape** : 4a.

### 5.16 Ce qui reste d'une run à l'autre : la méta verticale (C20, G17, G16)

La première version de ce plan disait : « rien ne rend le joueur plus fort de façon permanente ». Guillaume a demandé l'inverse le 29/11/2026. Voici la méta retenue, en bref ; le détail, les chiffres et les sources sont dans `meta/proposition.md`.

- **La monnaie : les kilomètres** (T10). Chaque run en rapporte, même perdue : 5, 10 puis 15 km par niveau gagné selon le quartier, 25 au terminus. Une run gagnée en rapporte 100, une run perdue environ 30 (calcul). L'affluence multiplie le gain par 1 + 0,1 × A. Rien ne se convertit : les tickets et les bonus restants meurent avec la run.
- **Le Dépôt : 8 pièces à prix fixes**, 1 320 km en tout, complet vers la 15ᵉ run, soit environ 4 heures (modèle de `meta/proposition.md`).
  - **Des filets** : la Dépanneuse (après une défaite, une place s'ouvre pour rejouer le niveau, une fois par run ; +5,3 points de réussite, mesuré ; +5,4 sur la v0.9.0) et le Sursis de pointe (la première défaite à l'heure de pointe ne coûte pas de klaxon ; +5,1, mesuré + calcul).
  - **Des pièces qui paient le beau jeu** : la Feuille de route (tenir le par recharge un Annuler), le Klaxon d'or (une cascade de trois départs recharge un Aimant), la Mascotte (une relique de départ au choix).
  - **Un choix** : le Détour, une relance par run des cartes, des rues ou du kiosque.
  - **Le matériel lourd**, ouvert par les galons : le Sursis du dernier quartier (à partir de l'affluence 4) et la seconde Dépanneuse (à partir de l'affluence 6).
- **Le car : 2 places, plus une par panneau posé**, deux au plus (T11). Chaque pièce prend une place. Avec deux places, la Tournée de base ne dépasse pas 69,5 % pour le bot (modèle). Trois places porteraient la base vers 75 % : trois pièces valent +14,9 points (mesuré + calcul). La méta pleine du test, elle, gagne 99 % des runs (mesuré ; 98,2 % sur la v0.9.0).
- **Les galons** (T15) : la première victoire à une affluence coud un galon et paie 50 km par point gagné sur son record. Les galons A3 et A5 ouvrent le matériel lourd.
- **Le rodage des bonus** (T9) : au 5ᵉ usage utile, un bonus change pour de bon. Annuler défait 2 coups, l'Aimant fait monter un groupe, la + Place ne fait plus perdre la prime du par.
- **Le Rétroviseur** (T17) : la position où l'on a perdu se rejoue hors run, sans enjeu.
- **La Tournée nue** (T13) : tout se décroche ; un record nu. La Tournée du jour est toujours nue.
- **La V2, à l'étape 4b** : deux profils de départ en plus de l'Omnibus (la Navette des écoles, le Car du marché), des missions qui ajoutent des reliques au tirage, la boîte à gants (une relique gardée pour la run suivante), un Album simple, le Service de nuit (4 arrêts après la victoire).
- **Ce qui reste aussi** : un record par affluence ; des reliques et des quartiers qui entrent au tirage, au fil des missions.
- **Pourquoi.** Guillaume veut récupérer de quoi aller plus loin. La force vit dans la poche du joueur, après la génération : la preuve reste gratuite, et le générateur ne la recale pas. Le car la plafonne, pour tenir les deux runs sur trois. Et la moitié des pièces paie le beau jeu : un joueur qui trouve le jeu facile y gagne autre chose qu'une assurance.
- **Ce qu'il ressentira.** Les premières runs, la Tournée devient plus facile : de 60 % vers 2/3. Puis elle ne bouge plus à l'affluence 0 ; les pièces nouvelles ne servent ensemble que s'il pose des panneaux. Il va donc plus loin en affluence : le front du bot passe d'A0 à A2, celui d'un joueur qui apprend de ses défaites vers A4 (modèle). Au-delà, c'est l'adresse.
- **Solveur et générateur.** Rien : tout est de la famille (b) ou de l'économie de run. La bande ne lit jamais le Dépôt. Un état de méta sous sa propre clé (B13).
- **Étape** : 2 (les kilomètres, le car à 2 places, cinq pièces, le rodage, le Rétroviseur), 3 (la Mascotte), 4a (les panneaux, les places en plus, les galons, le matériel lourd), 4b (la V2).

### 5.17 Le banc dans la Tournée (C9, G5, G16, G21 réinterprétés)

Les chercheurs ont écrit avant `docs/v1.0.md`. Ils faisaient du banc une relique (C9), un outil tiré (G5), un profil de départ (G16) ou une mini-run (G21). Après la 1.0, le banc est **une mécanique de niveau**, celle du chapitre 3. Le solveur le jouera et le générateur ne garde que les niveaux où il fait gagner au moins une place sur le par.

- **Règle proposée.** Le banc entre dans la Tournée comme **genre de rue** : un quartier « Arrêt de car », où les niveaux ont un banc. Plus tard, après mesure, une relique rare « banc partout » peut l'ajouter à des niveaux générés sans lui.
- **Solveur et générateur.**
  - En genre de rue : rien de plus que la v0.5.0, qui a mis le banc dans le mode infini (`docs/idees/banc.md`, §4, question 2). Le quartier pose `GenParams::bench` sur ses niveaux. Le générateur ne garde un banc que s'il fait gagner une place sur le par ; sinon, le niveau sort sans banc. Il faut donc relire le niveau livré et regénérer, comme pour un garage perdu (B2).
  - **Le banc dans la rampe de la Tournée** (v0.5.0, `src/gen.rs`, `endless_mechanics`). En Difficile, le mode infini met le banc à partir du niveau 30, un niveau sur trois. Le premier niveau à banc est le 31, puisque le 30 est un gros pic ; suivent le 34, le 37, le 40… La Tournée prend les niveaux 7, 12, 17, 22, 27, 32, 37 et 42 de cette rampe (§5.1). Les trois derniers (32, 37, 42) sont dans la zone du banc, mais **seul le 37, le 7ᵉ niveau de la Tournée, est un niveau à banc**. Il y garde ses groupes et perd son garage.
  - **Décidé par Guillaume le 02/12/2026 : pas de banc dans la Tournée tant que le quartier Arrêt de car n'existe pas.** Les paramètres de la run retirent le banc de ce 7ᵉ niveau (B2) : il redevient celui de la v0.4.2, avec ses groupes et son garage [à vérifier en codant B2]. Avant ce quartier, une Tournée n'a donc aucun niveau à banc. Ensuite, un quartier qui pose sa mécanique sur un niveau à banc doit compter le banc parmi les deux mécaniques permises (§5.12).
  - **Remesuré à l'étape 0** (v0.9.0, `etape0/rapport.md`, §1 et §6) : le 7ᵉ niveau a un banc dans 374 cas sur 375. Il garde ses groupes et perd son garage. L'anticipateur y gagne 0,655 de ses parties, contre 0,704 en v0.3.2 : c'est le niveau le plus dur de la run, sous la bande visée. La base passe de 49,6 % à 46,6 %. Trois parades étaient possibles : (a) pas de banc sur la rampe de la Tournée tant que le quartier Arrêt de car n'existe pas ; (b) relever d'environ 0,05 la bande des niveaux à banc [estimation] ; (c) garder ce pic et l'annoncer. **Guillaume a choisi (a) le 02/12/2026** : elle ne change rien qu'on n'ait mesuré, et la base attendue redevient 49,6 % [à vérifier en codant B2].
  - En relique : le banc est facultatif, donc la preuve « sans rien » tient. Après la 1.0, le modèle du solveur devrait le connaître, et l'indice et la frise rester justes. C'est une estimation sur du code qui n'existe pas encore, à vérifier à l'étape 0. Et son gain sur un niveau qui n'a pas été fait pour lui n'est pas mesuré. Il faut le mesurer comme +1 place.
- **Étape** : 3 (genre de rue), plus tard (relique). Décision au §9, question 8.

### 5.18 Ce que la Tournée n'aura pas

- **Pas de file cachée**, ni de tirage dans un niveau (§4.1).
- **Pas de carte à nœuds**, ni de noms ou de visuels repris d'un jeu existant. Les mots sont ceux du jeu : patience, tickets, rues, quartiers, kiosque, heure de pointe.
- **Pas de verbe nouveau joué par le solveur** avant l'étape 7.
- **Pas de monétisation**, de publicité, de vies qui reviennent avec le temps, ni d'attente forcée.
- **Pas de grind obligatoire.** Le Dépôt est fini et court ; rien n'oblige à l'acheter ; aucune mission ne paie la simple présence.

---

## 6. L'axe instructif dans le jeu

### 6.1 Ce que la recherche permet de promettre

- **Le transfert lointain est presque nul.** On appelle **transfert** le fait de réutiliser ailleurs ce qu'on a appris. Il est **proche** quand la situation nouvelle ressemble à l'ancienne, **lointain** quand elle en diffère beaucoup [34]. Trois méta-analyses ne trouvent aucune preuve que jouer aux jeux vidéo améliore les capacités cognitives générales [31]. *Bouchon !* ne rendra pas plus intelligent, et ne doit pas le prétendre.
- **Le transfert réfléchi se provoque.** Le transfert « par la route basse » est automatique, entre situations voisines. Le transfert « par la route haute » demande d'abstraire consciemment le principe et de chercher le lien [34]. Il faut donc **nommer** ce que le joueur vient de faire, et le relier à autre chose.
- **Chercher d'abord, comprendre ensuite.** Une méta-analyse de 53 études (Sinha et Kapur, 2021) montre que résoudre un problème avant de recevoir l'explication fait mieux apprendre que l'inverse. On appelle cela l'**échec productif** [32]. La défaite expliquée de *Bouchon !* en fait déjà la moitié : on cherche, on échoue, on voit la cause. Il manque l'explication du principe, en une phrase.
- **Mélanger les situations aide à retenir.** Espacer, mélanger, se tester rendent l'entraînement plus pénible, mais la mémoire meilleure. Les Bjork appellent cela des **difficultés désirables** [33]. La campagne présente chaque mécanique en bloc. Une run mélange tout. Il faut les deux.
- **Les jeux sérieux marchent, sous conditions.** Ils font mieux apprendre que l'enseignement classique (effet de 0,29) et mieux retenir (0,36), sans être plus motivants. L'effet est plus fort avec un complément d'explication et sur plusieurs séances [30].
- **Les bons jeux appliquent de bons principes.** James Paul Gee cite notamment les **aquariums** (un système simplifié, réduit à quelques variables) et l'information donnée **au moment où elle sert** [29].

### 6.2 Ce qu'une run peut apprendre honnêtement

**D'abord, le jeu lui-même, mieux qu'aujourd'hui.** Le joueur apprend seul, par essais. La Tournée peut nommer ce qu'il fait bien :

| Technique | Ce qu'on fait | Comment le jeu la repère |
|---|---|---|
| **Déterrer** | garer un bloqueur pour libérer la couleur de tête | l'autre coup menait à une impasse prouvée |
| **Le plus grand d'abord** | garer la camionnette avant la voiture, pour que les groupes de 3 tombent juste | le générateur repère déjà ces pièges (`gen::fill_traps`) |
| **Ouvrir la barrière** | servir la couleur d'une barrière pour libérer une voie | le générateur repère déjà les leurres (`gen::barred_decoys`) |
| **Garder une place** | traverser un pic sans remplir toutes les places | l'occupation coup par coup |
| **Couper tôt** | reconnaître le coup après lequel tout est perdu | la frise du point de non-retour |

**Ensuite, des raisonnements qui servent ailleurs.** Chaque notion est une **analogie**. *Bouchon !* est déterministe ; les files réelles sont aléatoires. Le jeu doit le dire.

| Dans le jeu | La notion réelle | Ce qu'elle dit | Honnêteté de l'analogie |
|---|---|---|---|
| Le temps qu'un véhicule reste garé | **La loi de Little** [35] | Le nombre moyen d'éléments dans un système vaut leur débit d'arrivée multiplié par leur temps de séjour. Un magasin où entrent 10 clients par heure, qui restent une demi-heure, en contient 5 en moyenne. | Exacte dans le jeu (raisonnement, à vérifier sur le code) : chaque coup gare un véhicule. Si l'on compte l'occupation une fois par coup, « véhicules garés en moyenne » et « coups passés garés en moyenne » sont le même nombre. Le relevé peut le montrer. |
| Les places presque toutes prises | **La marge d'un tampon** (formule de Kingman) [36] | Dans une file d'attente, l'attente croît comme ρ / (1 − ρ), où ρ est le taux d'occupation. Elle explose près de 100 %. | Analogie : la formule vaut pour des arrivées aléatoires. Le jeu montre l'idée (garder de la marge), pas la formule. |
| Le bouchon : places pleines, personne ne monte | **L'interblocage** (conditions de Coffman) [37] | Un système se fige quand quatre conditions tiennent ensemble : ressources exclusives, ressources gardées en attendant, pas de reprise forcée, attente en cercle. | Bonne : chaque place est exclusive ; un véhicule la garde en attendant ses passagers ; on ne peut pas le renvoyer ; la tête attend un véhicule qui attend une place. La marche arrière (plus tard) casserait la 3ᵉ condition. |
| Choisir le véhicule dont la couleur arrive bientôt | **L'algorithme de Bélády** [38] | Quand on connaît toutes les demandes futures, on libère d'abord ce qui servira le plus tard. | Bonne : la file entière est visible, comme la suite des demandes chez Bélády. |
| Les groupes de 2 et 3 dans des véhicules de 4, 6 et 10 | **Le remplissage exact** (sous-somme, rangement) | Choisir des morceaux dont la somme tombe juste. Ranger d'abord les plus gros est une règle classique. | Bonne. |
| Une personne de tête sans véhicule bloque toute la file | **Le blocage en tête de file** [39] | En réseau, un paquet bloqué en tête retient ceux qui pourraient passer derrière lui. | Analogie : la source ne parle que de réseaux. Le banc de la 1.0 joue le rôle d'un contournement. |
| La cause bien avant le bouchon | **Le jeu de la bière** [41] | Un jeu de rôle du MIT, du début des années 1960. Les joueurs accusent la demande ; les oscillations viennent de leurs propres commandes. | Analogie : la frise montre aussi que la cause précède le symptôme. |
| Trouver une solution est dur | **La complexité** [40] | La version généralisée de *Rush Hour* est PSPACE-complète : aucune méthode connue ne la résout vite dans tous les cas. | Exacte pour *Rush Hour* (résultat antérieur, cité par Hearn et Demaine). Le solveur de *Bouchon !* doit sa vitesse à des élagages propres au jeu. |

### 6.3 Comment, sans en faire un jeu éducatif

Cinq dispositifs, du plus léger au plus riche :

| Dispositif | Idées | Ce qu'il fait | Étape |
|---|---|---|---|
| **Le relevé** | C21, G20 | Après chaque niveau, quelques secondes : la courbe des places occupées coup par coup, avec la ligne du par. Une phrase la résume. En fin de run, les huit courbes. | 2 |
| **L'autopsie** | G18 | Sur la feuille de défaite, une ligne nomme le phénomène. Le jeu connaît déjà trois causes : siège perdu, places pleines, aucun coup possible (`Defeat`, `src/logic.rs:516`). L'autopsie leur donne un nom de système. | 6 |
| **Les techniques nommées et le carnet** | C22, G19 | La première fois qu'on réussit une technique du §6.2, elle prend un nom et entre au carnet, avec un petit schéma animé. On ne nomme que des cas nets : l'autre coup menait à une impasse prouvée. | 6 |
| **L'auto-école** | C23, G21 | Une fois par run, une rue facultative propose un tout petit niveau qui isole une technique : un aquarium [29]. On peut y échouer sans perdre de patience. Une carte explique le principe en deux phrases. Puis une variante plus serrée le met à l'épreuve. | 6 |
| **Les fiches « Pour de vrai »** | C24, G19 | En fin de run, une fiche de trois phrases relie ce qui vient de se passer à une notion du §6.2, avec sa source. Une fiche par run, choisie d'après le relevé. | 6 |

**Les règles pour rester léger** (reprises des deux chercheurs) :
- l'expérience précède toujours l'explication ;
- rien ne bloque le jeu : tout se ferme d'un toucher ;
- une notion par run, pas plus ;
- trois phrases au plus, et une source ;
- montrer plutôt que dire : une animation vaut mieux qu'un paragraphe [21] ;
- ni quiz, ni note, ni bonne réponse à donner ;
- des noms en mots du jeu : « Déterrer », pas « exploitation de la contrainte » ;
- dire quand c'est une analogie.

---

## 7. Le plan par étapes après la 1.0

### 7.1 Vue d'ensemble

| Étape | Contenu | Taille | Dépend de | Cible principale des bots | Pour passer à la suite |
|---|---|---|---|---|---|
| **0. Remesurer** | Les mesures de `faisabilite.md` refaites sur la 1.0, et le temps de génération sur le téléphone de Guillaume | S | 1.0 publiée | preuve 100 %, 0 niveau de secours | tableaux refaits ; temps sur téléphone connu |
| **1. La Tournée nue** | 8 niveaux, patience, carte parmi trois, sauvegarde entre niveaux, bilan ; le compteur de kilomètres, rien à acheter | M | 0 | réussite de run de l'anticipateur entre 45 % et 55 % (mesuré : 49,6 % sur la v0.3.2, 46,6 % sur la v0.9.0) | sa durée mesurée ; son taux par niveau, au premier et au second essai |
| **2. Les bonus comptent** | Réserve de run, tickets, kiosque, sonde, ticket de reprise, relevé, reprise au coup près ; le Dépôt, première moitié : car à 2 places, cinq pièces, rodage, Rétroviseur ; les six quartiers (question 21) | M–L | 1 | la réserve ajoute 10 à 25 points ; deux places de car, 12 points au plus ; réserve et pièces simulées ensemble ; chaque quartier à ± 5 points du témoin | Guillaume utilise au moins 2 bonus par run |
| **3. Les choix** | Carrefour et allures, heure de pointe, quartiers, pari et contrats, **reliques en lignes, sac qui suit le décor, liaison**, prime de convoi, banc en genre de rue ; la Mascotte | M | 2 | allures bien séparées ; **la variété : distance de main ≥ 0,5, même ensemble de lignes ≤ 25 %** ; aucune option prise plus de 75 % du temps | il parie une run sur deux ; il prend des allures différentes et des reliques d'au moins 4 lignes |
| **4a. L'affluence et la méta, V1** | Panneaux corrigés, une place de car par panneau, galons, prime de record, multiplicateur, matériel lourd, Tournée nue | M–L | 3 | chaque marche d'affluence fait baisser la réussite, à chaque état du Dépôt ; la base équipée ne dépasse pas 72 % | il joue avec au moins 2 panneaux |
| **4b. La méta, V2** | Deux profils de départ, missions, boîte à gants, Album, Service de nuit | L | 4a | chaque profil à moins de 5 points de l'Omnibus ; 100 % des arrêts de nuit prouvés ; la variété remesurée, boîte à gants comprise | il change de profil d'une run à l'autre |
| **5. La Tournée du jour** | 5 niveaux à graine du jour, premier essai officiel, partage | S–M | 3 et le défi du jour de la 1.0 | même niveau en natif et en WASM, quels que soient les choix | joué sur 5 jours |
| **6. L'instructif** | Autopsie, techniques nommées, carnet, auto-école, fiches | M | 2 et 3 | zéro technique nommée à tort ; chaque technique vue au moins une fois sur 20 runs | il ouvre le carnet sans y être poussé |
| **7. Plus tard** | Verbes nouveaux, passage obligé, annonces, raccourci ; pour la méta : sens interdit, + Place de réserve, nouveaux panneaux, hub dessiné | L | 2 | bandes remesurées avec chaque verbe | au cas par cas |

Les tailles suivent `faisabilite.md` : S, quelques jours ; M, une à deux semaines ; L, plus.

### 7.2 Étape 0 : remesurer sur la 1.0 (S)

- **Pourquoi.** Tous les chiffres de `faisabilite.md` ont été pris sur la v0.3.1. La 1.0 ajoute le banc, Mélanger et la Grue, et change le générateur pour le chapitre 3.
- **Contenu.**
  - Relancer `timing_sweep` et le stress de génération avec des paramètres de run, banc compris.
  - Refaire la table des runs (`faisabilite.md`, §3) et l'effet de +1 place.
  - Compter les lectures de la réserve globale dans `play.rs` (13 en v0.3.1).
  - Vérifier que l'état après la Grue et après Mélanger est représentable par `Model::from_state`.
  - Le banc est dans le mode infini depuis la v0.5.0 : en Difficile, il tombe au 7ᵉ niveau de la Tournée (§5.17). Remesurer avec lui.
  - Un écran de mesure en debug qui chronomètre la génération **sur le téléphone de Guillaume** (une partie de B11). Il remplace l'estimation de 0,05 à 1,4 s.
- **Dépend de** : la 1.0 publiée.
- **Ce qu'on mesure avec les bots, et la cible.**
  - Preuve : 100 % des niveaux prouvés sur 3 000 générations aux réglages de run.
  - Niveaux de secours (étape 3 du générateur) : 0.
  - Génération sur ordinateur : p95 ≤ 50 ms aux réglages de run (référence v0.3.1 : 7 à 48 ms selon la configuration).
- **Pour passer à l'étape 1.** Les tableaux sont refaits. Si le p95 mesuré sur son téléphone dépasse 0,3 s, la génération pendant le niveau précédent (un fil sur Android) entre dans l'étape 1.
- **Fait le 01/12/2026, sur la v0.9.0** (`etape0/rapport.md`) :
  - **preuve** : 100 % des 3 000 niveaux générés aux réglages de run, et des 32 000 niveaux générés pour la base (56 000 mesures) ; **0 niveau de secours**, aucun paramètre assoupli ;
  - **génération sur ordinateur**, un fil, machine au repos (nuit du 02/12, trois passages) : p50 21 ms, **p95 40 ms**, max 53 ms. **La cible de 50 ms est tenue.** Le 01/12, sous forte charge, les temps étaient gonflés (p95 53 à 71 ms) ;
  - **sur téléphone, estimé** : un téléphone d'entrée de gamme est 3,3 à 3,5 fois plus lent sur un fil (Geekbench 6). Soit p50 vers 0,07 s, p95 vers 0,14 s, pire cas vers 0,2 s ; 1,5 fois plus dans le navigateur [estimation]. C'est sous le seuil de 0,3 s : générer derrière une transition suffit sans doute, sans fil à part. L'écran de mesure (B11) n'est pas fait : il passe au début de l'étape 1, et il tranchera ;
  - **la table des runs et l'effet d'une place** : presque les chiffres de la v0.3.1 (§4.3) ;
  - **la base de la Tournée** : 46,6 % au lieu de 49,6 %, à cause du banc au 7ᵉ niveau. Guillaume a décidé le 02/12/2026 de retirer ce banc de la Tournée tant que le quartier Arrêt de car n'existe pas (§5.17) : la base attendue redevient 49,6 % [à vérifier en codant B2] ;
  - **la Grue et Mélanger** : relus par le solveur (§4.2 ; les solutions trouvées sont rejouées dans le moteur, les cas « prouvés perdus » reposent sur la lecture du code) ;
  - **les lectures de la réserve globale** dans `play.rs` : 13 lignes pour 5 bonus. La brique B5 reste M ;
  - **pas refaits** : l'écran sur le téléphone (B11), le balayage des bandes de `meta/mesures.md` (§8).

### 7.3 Étape 1 : la Tournée nue (M) — la plus petite tranche jouable

- **Contenu.**
  - 8 niveaux en trois quartiers, sans règle de quartier (C1, G1).
  - 3 points de patience ; une défaite ou un abandon coûte un point et fait rejouer le niveau (C10, G9).
  - Une carte parmi trois entre deux niveaux, tirée de quatre : Place de secours, Une couleur de moins, Un point de patience, Rue chargée (§5.8).
  - Une bande visée imposée par la run, de 0,70 à 0,80 au départ, avec la rampe 7 + 5i (§5.1), sans le banc qu'elle pose au 7ᵉ niveau (§5.17, décidé le 02/12/2026).
  - Le compteur de kilomètres au bilan (T10) : rien à acheter encore. Le stockage des positions perdues, pour le Rétroviseur (T17).
  - Pendant la run : bonus masqués, indice retiré, « Reprendre là » retiré, « Rejouer » masqué.
  - Une sauvegarde entre deux niveaux, sous sa propre clé, avec le niveau en cours et les cartes proposées.
  - Un bilan : une frise par niveau (celle de la défaite, réutilisée), le score de la Rue chargée.
  - Des compteurs locaux, visibles dans un écran de debug : essais, victoires au premier essai, durée de chaque niveau.
  - Briques : B1, B2, B3, B4, B6 (choix et bilan), B7, B9 en partie, B12 (quatre cartes).
- **Ce qu'elle ne touche pas.** Aucune ligne de `src/logic.rs` ni de `src/solver.rs`. Dans `src/gen.rs`, un seul ajout public (B2).
- **Ce qu'elle teste.** La structure, la durée, la difficulté ressentie et le poids de la patience. **Pas** l'usage des bonus, qui sont masqués : c'est l'étape 2.
- **Dépend de** : l'étape 0.
- **Ce qu'on mesure avec les bots, et la cible.** Un exemple jetable, avec `difficulty()` tel quel, sur 1 000 runs :
  - sans carte, la réussite de run de l'anticipateur est entre 45 % et 55 % (mesuré sur la v0.3.2 : 49,6 %, `meta/mesures.md` ; sur la v0.9.0, avec le banc au 7ᵉ niveau : 46,6 %, `etape0/rapport.md` ; sans lui, comme décidé le 02/12/2026, on attend 49,6 % [à vérifier]) : c'est la seule cible chiffrée de l'étape ;
  - avec des cartes tirées au hasard, la réussite est **à mesurer**. Elle montera : une carte de patience vaut un échec permis de plus, soit environ 69 % à 0,74 par niveau avant toute Place de secours (calcul) ;
  - on vérifie le signe de chaque carte : la Place de secours et le point de patience augmentent la réussite, la Rue chargée la baisse ;
  - 100 % des niveaux prouvés, 0 niveau de secours, et chaque niveau livré a ce que sa carte annonce.
- **Pour passer à l'étape 2** (les parties de Guillaume : au moins 10 Tournées sur son téléphone, sur au moins 3 jours) :
  - la durée médiane d'une Tournée est entre 12 et 22 minutes ;
  - **le critère qui règle la bande est son taux de victoire par niveau**, au premier et au second essai. 10 Tournées en donnent plus de 80 : environ ±9 points à 95 % (calcul). On en tire sa réussite de run par le calcul niveau par niveau ;
  - **la part de Tournées perdues ne juge qu'un réglage grossier** : sur 10 runs, elle a ±29 points à 95 % (calcul). S'il gagne presque toutes ses runs, ou presque aucune, on corrige la bande tout de suite. Le réglage fin se fait sur environ 30 runs, cumulées entre les étapes 1 et 2 ;
  - il a envie d'en refaire une.

### 7.4 Étape 2 : les bonus comptent (M)

- **Contenu.**
  - La réserve de run, avec les cinq bonus de la 1.0, et Annuler en charges (C11, G6, G11).
  - Les tickets et leurs trois primes (C5).
  - Le kiosque entre les quartiers, avec la revente (C6, G7).
  - La sonde (C14) et le ticket de reprise (§5.3).
  - Le tirage en sac, avec toujours une option sûre (C7).
  - Les reliques de marge sans verbe : Annulation offerte, Deuxième souffle, limité au quartier où on le prend (C9, §5.14, question 24).
  - Le relevé après chaque niveau (C21, G20).
  - La reprise au coup près : journal d'actions, écrit après chaque coup (B8).
  - L'outil `genruns` et une fonction de mesure légère, l'anticipateur seul (B10).
  - **La méta, première moitié** (§5.16) : les kilomètres et le Dépôt ; le car à 2 places ; la Dépanneuse, le Détour, la Feuille de route, le Klaxon d'or, le Sursis de pointe ; le rodage des bonus ; la Tournée nue ; le Rétroviseur jouable ; une clé de sauvegarde à part pour la méta.
  - **Les six quartiers** (question 21, décidée le 30/11/2026) : leurs paramètres, les garages réservés à la Zone d'activités, un décalage de bande par quartier, la relecture du niveau livré (§5.12). Le compteur des 15 runs de la méta démarre ici : le décor varie dès le départ.
  - Briques : B5, B8, B10, B12, B13.
- **Dépend de** : l'étape 1.
- **Ce qu'on mesure avec les bots, et la cible.**
  - Les bots ne jouent aucun bonus. + Place se simule en ouvrant une place sur un niveau, ce qui donne une borne haute.
  - Cible : la réserve de départ ajoute **10 à 25 points** de réussite de run à l'anticipateur. Moins, elle ne compte pas ; plus, elle achète la run.
  - **La bande est réglée à nouveau**, réserve comprise, pour que la Tournée nue fasse environ 60 % pour Guillaume.
  - **Réserve et pièces simulées ensemble** : la + Place de la réserve en borne haute, avec la Dépanneuse et le Sursis de pointe. Chacune des deux pièces vaut **+4 à +6 points** (mesuré + calcul sur la v0.3.2 : +5,3 et +5,1). Deux places de car ajoutent **au plus 12 points**.
  - Rejeu du journal : 1 000 parties au hasard, rejouées depuis leur journal, donnent 100 % d'états identiques au moteur. Elles couvrent tous les coups de la 1.0 : l'Aimant, mais aussi le banc, Mélanger et la Grue.
  - La place pour le dernier quartier, achetée au dernier kiosque, ne fait pas dépasser 70 % de réussite.
  - **Si les quartiers sont là** : avec son décalage de bande, chaque quartier reste à ± 5 points de réussite de run du témoin (sans décalage, sur la v0.3.2, garages réservés à la Zone : de −8,3 à +5,7 points, mesuré + calcul, `variete/proposition.md`, §4.8) ; 100 % des niveaux livrés ont la règle de leur quartier.
- **Pour passer à l'étape 3** (10 Tournées) :
  - il utilise en moyenne **au moins 2 bonus par run** (aujourd'hui : aucun) ;
  - moins d'un tiers de la réserve de départ reste inutilisé à la fin d'une run gagnée ;
  - il achète au kiosque dans au moins deux runs sur trois.

  Si les bonus dorment encore, on baisse la bande avant d'ajouter des choix.

### 7.5 Étape 3 : les choix (M)

- **Contenu.**
  - Le carrefour à deux rues, avec trois allures (C2, G2, C13).
  - L'heure de pointe annoncée, générée pendant le dernier kiosque (C3, G12).
  - Les six quartiers sont là depuis l'étape 2 (C15, G12, question 21) : l'étape 3 leur ajoute leurs lignes de reliques.
  - Le pari des places et les deux contrats (C12, G10).
  - **Les reliques, en lignes** (§5.13) : six lignes de deux reliques, une par quartier, à condition de jeu ; deux reliques de style (Sobriété, Covoiturage) ; la prime de convoi. Avec les trois marges (§5.14), 17 reliques, dont 11 au sac d'une run, qui suit son décor. Une relique de ligne n'est proposée que pendant son quartier ou celui d'avant.
  - **La liaison** : un départ qui fait payer deux reliques de ligne rapporte 2 tickets de plus (question 23, décidée).
  - La Place de dépannage et Billets de groupe, une seule marge à la fois (§5.14, question 24).
  - La Mascotte (T5) donne le choix entre deux reliques de ligne tirées parmi les quartiers de la run (question 25, décidée le 30/11/2026) : un profil léger, avant les profils de l'étape 4b.
  - Le banc en genre de rue : le mode infini l'a depuis la v0.5.0 (§5.17).
  - Briques : B10, B11, B12.
- **Dépend de** : l'étape 2 (les rues rapportent des tickets).
- **Ce qu'on mesure avec les bots, et la cible.**
  - **Allures.** Sur 200 niveaux par allure, l'anticipateur moyen est bien ordonné (fluide > dense > bouchée), avec au moins 0,07 d'écart entre deux allures voisines. (Sur un niveau, 40 parties donnent une erreur type d'environ 0,08 ; sur 200 niveaux, la moyenne est précise.)
  - **La variété** (`variete/proposition.md`, §2). Sur 1 000 Tournées simulées par politique, niveaux mesurés par l'anticipateur, tickets comptés sur les parties (B10) :
    - **la distance de main** entre deux Tournées qui se suivent vaut au moins **0,5** en moyenne, et moins de **10 %** des paires sont sous 0,25, pour la politique mixte et la prudente (modèle sur la v0.3.2 : 0,63 et 0,81 ; 0,12 et 0,48 avec les reliques de la première version) ;
    - **à décor égal**, entre deux Tournées qui ont tiré les mêmes quartiers, elle vaut au moins **0,35** : c'est la part qui vient des choix (modèle : 0,48 et 0,74 ; 0,12 et 0,48) ;
    - **sur les seuls outils et marges**, elle vaut au moins **0,45** (modèle : 0,71 et 0,78) ;
    - parmi les Tournées gagnées, **le même ensemble de lignes** revient au plus **25 %** du temps (modèle : 5 % et 8 % ; 100 % et 55 % avec la première version) ;
    - au moins **3 lignes effectives** (modèle : 6,2 et 7,0) ;
    - **chaque relique de ligne rapporte au moins 2 fois plus dans son quartier** qu'ailleurs, compté sur les niveaux livrés (mesuré : 2,2 à 3,3, ou seulement dans son quartier ; une borne haute, à cause des conditions de jeu), et sa condition de jeu est remplie dans une part des événements comptée sur les parties ;
    - la liaison paie dans au moins une paire de chaque ligne (7 paires sur 10 peuvent payer un même départ).
  - **Choix évidents.** Ni la politique gloutonne, qui maximise les tickets, ni la mixte ne prennent une rue, une relique ou une carte plus de 75 % du temps où elle est proposée, ni une école plus de 75 % du temps. (Le modèle de la v0.3.2 ne le tient pas : la relique la plus forte du moment est prise à environ 90 %, avec la première version comme avec la proposition. Ce sont des prix et des plafonds à régler sur les tickets mesurés, et peut-être des offres composées de reliques de valeur proche.)
  - **Les marges.** La bande est réglée à nouveau, tirage compris : la politique prudente, outils comptés en borne haute, ne gagne pas plus que la cible de la Tournée nue.
  - **Billets de groupe.** 100 % des niveaux aux groupes de 3 coupés en 2 + 1 sont prouvés à nouveau ; sinon, on regénère (mesuré sur la v0.3.2 : 3 669 sur 3 669).
  - **Prime de convoi et liaison.** Elles ne dépassent jamais leur plafond de 6 tickets par niveau.
  - **Règles annoncées.** 100 % des heures de pointe et des quartiers livrés ont leur règle, après relecture et regénération.
  - **Pari.** 100 % des niveaux pariés jusqu'au par restent gagnables : c'est garanti, on le vérifie par un test.
- **Pour passer à l'étape 4** (10 Tournées) :
  - il parie dans au moins une run sur deux ;
  - il choisit des allures différentes d'une run à l'autre ;
  - sur ses 10 Tournées, il a pris des reliques d'au moins 4 lignes, et jamais la même ligne principale plus de 3 Tournées de suite ;
  - l'heure de pointe a changé au moins une fois un choix qu'il a fait avant elle.

### 7.6 Étape 4a : l'affluence et la méta, V1 (M–L)

- **Contenu.**
  - Les cinq panneaux d'affluence, corrigés (§5.15).
  - Une place de car par panneau posé, deux au plus (§5.16).
  - Les galons, la prime de record, le multiplicateur d'affluence.
  - Le matériel lourd : le Sursis du dernier quartier, la seconde Dépanneuse.
  - Un record par affluence, et le record nu.
  - Les étoiles de fin de run, si Guillaume les garde (§9, question 6).
  - Brique : B13.
- **Dépend de** : l'étape 3 (les panneaux agissent sur les allures et le pari).
- **Ce qu'on mesure avec les bots, et la cible** (32 combinaisons, 200 runs chacune, aux états du Dépôt) :
  - chaque panneau seul retire **5 à 20 points** de réussite de run ;
  - **chaque marche d'affluence fait baisser la réussite**, à chaque état du Dépôt : un panneau coûte toujours plus que la place qu'il ouvre. Vérifié sur la v0.3.2 pour Embouteillage et Patience courte (`meta/proposition.md`, §4.4) ; à mesurer pour Travaux, Kiosque cher et Correspondances ;
  - **Travaux** : la part des rues où la marge manque, et le temps de regénération sur téléphone ;
  - la base équipée, à l'affluence 0, ne dépasse pas **72 %** ;
  - le front mesuré à chaque état du Dépôt ;
  - au plafond d'affluence, l'anticipateur gagne encore **au moins 2 %** des runs, avec la réserve comptée en borne haute.
- **Pour passer à l'étape 4b** :
  - il joue avec au moins 2 panneaux, et il y perd au moins une run sur trois ;
  - il a acheté sa première pièce dès la 1ʳᵉ ou la 2ᵉ run.

### 7.6 bis Étape 4b : la méta, V2 (L)

- **Contenu.** Deux profils de départ en plus de l'Omnibus (T19), les missions (T18), la boîte à gants (T20), l'Album simple (T21), le Service de nuit borné à 4 arrêts (T22), le tableau des départs complet (T23).
- **Dépend de** : l'étape 4a.
- **Ce qu'on mesure avec les bots, et la cible.**
  - Chaque profil reste à moins de 5 points de réussite de l'Omnibus, réserve en borne haute.
  - Un bot qui poursuit une mission ne perd pas plus de 5 points de réussite.
  - **La variété se remesure** avec les missions, qui ajoutent au tirage la ligne du banc et deux reliques de style (*Place nette*, *Effet domino*, MB15) : de 17 à 21 reliques. **La boîte à gants** ne fait pas tomber la distance de main sous 0,5 : elle pousse la run suivante vers la même relique (`variete/proposition.md`, §7.4).
  - Le Service de nuit : 100 % des arrêts prouvés, aucun niveau de secours jusqu'à la bande 0,55.
- **Pour passer à la suite** : il change de profil d'une run à l'autre ; il prend le Service de nuit après la plupart de ses victoires.

### 7.7 Étape 5 : la Tournée du jour (S–M)

- **Contenu.**
  - 5 niveaux à graine du jour, la même pour tous (C16, G14).
  - Une réserve fixe, sans panneau ni dette. Toujours nue : aucune pièce du Dépôt.
  - Les paramètres d'une rue dépendent de la date, de la profondeur et de la rue, jamais des choix du joueur. Les reliques s'appliquent après la génération.
  - Le premier essai est l'essai officiel ; les suivants sont de l'entraînement, comme pour le défi du jour.
  - Une archive des jours passés et un texte de partage qui ne dévoile rien.
  - Brique : B14, sur le défi du jour de la 1.0.
- **Dépend de** : l'étape 3 (les rues) et le défi du jour de la 1.0. Une version simple, sans carrefour, peut venir juste après l'étape 2.
- **Ce qu'on mesure avec les bots, et la cible.**
  - Sur 60 dates, la même empreinte des niveaux en natif et en WASM.
  - Deux politiques de choix différentes donnent le même niveau pour la même rue : 100 %.
- **Pour passer à la suite** : Guillaume la joue sur 5 jours différents, et le texte de partage ne dévoile rien.

### 7.8 Étape 6 : l'instructif (M)

- **Contenu.** L'autopsie (G18), les techniques nommées et le carnet (C22, G19), l'auto-école (C23, G21), six fiches « Pour de vrai » (C24) : la marge d'un tampon, la loi de Little, l'interblocage, Bélády, le remplissage exact, le jeu de la bière.
- **Dépend de** : l'étape 2 (le relevé) et l'étape 3 (le carrefour, pour la rue d'auto-école).
- **Ce qu'on mesure avec les bots, et la cible.**
  - Techniques : zéro technique nommée à tort. Par construction, on ne nomme que si l'autre coup menait à une impasse prouvée.
  - Sur 1 000 runs de l'anticipateur, chaque technique est reconnue au moins une fois sur 20 runs. Sinon, elle est trop rare pour s'apprendre.
  - Le calcul par coup ne dépasse pas le budget de la frise (50 000 nœuds).
  - Auto-école : sur ses petits niveaux, le glouton échoue au moins une fois sur deux, et l'anticipateur gagne au moins 70 % du temps.
- **Pour passer à la suite.**
  - Guillaume ouvre le carnet sans y être poussé.
  - Il juge les fiches assez courtes.
  - Sa part de niveaux tenus au par monte après l'auto-école (sur 10 runs).

### 7.9 Étape 7 : plus tard (L)

- **Contenu, au cas par cas.**
  - Le Voiturier : la marche arrière facultative (C9, G5), M.
  - Le passage obligé avec + Place (C18, G6), M ; avec l'Aimant, L.
  - Les petites annonces et les imprévus (C17, G13), M à cause des textes.
  - Le raccourci (C4), la dette (C13). Les prolongations (G3) et les profils de départ (G16) sont avancés à l'étape 4b.
  - La relique « banc partout » (§5.17).
  - Pour la méta : le sens interdit, quand le catalogue dépasse 18 reliques ; la + Place de réserve et une troisième pièce lourde, si la mesure le permet ; de nouveaux panneaux ; le hub dessiné (`meta/proposition.md`, §3.4).
  - Les cartes dorées par paire de reliques (MB17), en plus de la liaison de l'étape 3, si Guillaume veut des combinaisons nommées (question 23).
- **Dépend de** : l'étape 2, et la brique B16 pour les verbes.
- **Ce qu'on mesure avec les bots, et la cible.**
  - Chaque passage obligé est prouvé **perdu** sans + Place. On rejette les cas « inconnus » (4 sur 80 en v0.3.1).
  - Les bandes sont remesurées avec chaque verbe.
- **Pour passer** : chaque ajout a sa propre spécification, comme pour la 1.0.

---

## 8. Les risques et leurs parades

| Risque | Ce qui arriverait | Parade | Où |
|---|---|---|---|
| **La Tournée reste trop facile pour Guillaume.** Les bots ne jouent pas comme lui. | Les bonus dorment, rien ne change. | Mesurer son taux par niveau dès l'étape 1, régler `look` sur lui, puis les panneaux. | Étapes 1 et 4 |
| **Elle est trop dure.** Perdre 15 minutes au 8ᵉ niveau. | Découragement. | 3 points, le Deuxième souffle, un bilan qui montre le chemin fait, la pause à tout moment. | Étapes 1 et 2 |
| **La méta banalise la base.** La méta pleine du test gagne 99 % des runs (mesuré). | Les bonus redorment. | Le car : 2 places à l'affluence 0, soit 69,5 % au plus pour le bot (modèle). La bande ne lit jamais le Dépôt. | Étapes 2 et 4a |
| **Un panneau rapporte plus qu'il ne coûte.** | Poser un panneau rendrait la run plus facile. | Une place de car par panneau, pas par point ; Kiosque cher et Correspondances renforcés ; chaque marche mesurée. | Étape 4a |
| **La génération est lente sur téléphone.** | Une attente entre deux niveaux. | La mesurer (étape 0). Générer derrière une transition, ou pendant le niveau précédent sur Android. Jamais deux niveaux d'avance dans le navigateur. | Étapes 0 et 1 |
| **Une règle annoncée manque au niveau** (garage perdu en silence). | Une promesse rompue. | Relire le niveau livré, regénérer avec la graine suivante (B2). | Étapes 1 et 3 |
| **Les contraintes s'empilent** : rue bouchée, pari, panneaux. | Un niveau trop dur, ou un générateur qui assouplit en silence. | Jamais sous le par. Un plafond d'affluence. Les 32 combinaisons simulées. | Étapes 3 et 4 |
| **La thésaurisation persiste.** | Les bonus restent inutilisés. | Une réserve qui meurt, la revente, rien au score, et l'usage mesuré. | Étape 2 |
| **Un choix est toujours le bon.** | Une décision creuse. | La politique gloutonne des bots le repère ; on change son prix ou on le retire. | Étape 3 |
| **Les runs se ressemblent** (la condition de Guillaume, Q14). | La méta courte s'use vite : la même main à chaque run. | Des reliques attachées au décor et à des conditions de jeu, un sac qui suit les quartiers tirés, la liaison ; la distance de main mesurée par le modèle des bots, pour deux politiques, et à décor égal (`variete/proposition.md`, §2). | Étapes 2 et 3 |
| **L'écran est trop chargé en portrait.** | Des erreurs, de la lassitude. | Trois cartes, deux rues, cinq articles au plus, des icônes, une ligne par règle. | Toutes |
| **On contourne la sanction** en tuant l'appli. | La patience devient gratuite. | La pénalité s'écrit au constat de la défaite. Écriture après chaque coup (B8). | Étapes 1 et 2 |
| **Les traductions** : 30 à 60 clés, soit 180 à 360 lignes en six langues. | Du coût et du retard. | Peu de textes, des icônes, les annonces plus tard. | Toutes |
| **Le générateur change pendant une run.** | Un autre niveau à la reprise. | Garder le `LevelDef` en cours et les choix proposés dans la sauvegarde. | Étape 1 |
| **Le banc s'ajoute aux mécaniques d'un quartier.** La v0.5.0 l'a mis dans le mode infini, et il tombe au 7ᵉ niveau de la Tournée. | Trois mécaniques sur un niveau, ou un banc qui ne sert à rien. | Pas de banc dans la Tournée tant que le quartier Arrêt de car n'existe pas (décidé le 02/12/2026) ; ensuite, au plus deux mécaniques, banc compris ; relire le niveau livré et regénérer (§5.17). | Étapes 2 et 3 |
| **Mélanger est tiré au hasard dans la 1.0.** | Du hasard de sortie au milieu d'un niveau. | Une permutation choisie, ou un aperçu avant de valider (§9). | 1.0 (v0.6) |
| **Le ton devient scolaire.** | Le jeu se transforme en leçon. | Les règles du §6.3 : une notion par run, tout se ferme d'un toucher. | Étape 6 |
| **La Tournée ressemble à un jeu précis.** | Le jeu perd son originalité. | Des principes ; pas de carte à nœuds ni d'échelle numérotée ; les mots du jeu. | Toutes |
| **La Tournée du jour diffère selon les choix.** | Le partage ne compare plus rien. | Paramètres fixés par la date, la profondeur et la rue ; reliques après génération ; pas de panneaux. | Étape 5 |
| **Les mesures de la v0.3.1 ne tiennent plus.** | Un plan mal réglé. | L'étape 0, faite le 01/12/2026 sur la v0.9.0 : elles tiennent, sauf le 7ᵉ niveau, qui a un banc (`etape0/rapport.md`) ; ce banc est retiré de la Tournée (décidé le 02/12/2026, §5.17). | Étape 0 |
| **Le plan grossit sans fin.** | Rien ne sort. | Chaque étape est jouable seule. S'arrêter après l'étape 3 donne déjà une Tournée complète. | Toutes |

---

## 9. Les décisions laissées à Guillaume

Chaque question est fermée. Ma recommandation est en gras. **Les questions 1, 2 et 3 ont été décidées par Guillaume le 29/11/2026 ; les questions 13, 14 et 18 le 30/11/2026, puis les questions 21 à 25 le même jour.** La question 2 lui a été reposée sous la forme de la question 13. Le 02/12/2026, il a retiré le banc de la rampe de la Tournée (§5.17) ; la question 8 reste ouverte.

### 9.1 Les questions de la première version

1. **Une seule Tournée, ou une par difficulté ?** — **Décidée le 29/11/2026 : (a).**
   - (a) **Une seule Tournée, réglée sur Guillaume, que les panneaux durcissent.**
   - (b) Une Tournée par difficulté, de Facile à Expert.

   *Pourquoi (a)* : la base est réglée sur sa mesure, et les panneaux font le travail des difficultés. Quatre Tournées, ce sont quatre réglages à mesurer. Les records restent comparables. Avec (a), la forme des niveaux suit le mode infini Difficile (§5.1) ; le choix de difficulté du menu ne s'applique pas à la Tournée.
2. **La Tournée de base se gagne combien de fois ?** — **Décidée le 29/11/2026 : (b).** Reposée sous la forme de la question 13, puisque la méta rend maintenant plus fort, et décidée le 30/11/2026 : au front.
   - (a) Une run sur deux (environ 0,74 par niveau, calcul).
   - (b) **Deux runs sur trois (environ 0,80 par niveau).**
   - (c) Quatre sur cinq (environ 0,84 par niveau).

   *Pourquoi (b)* : la base doit laisser apprendre ; les panneaux servent à souffrir.

   *Attention* : les taux par niveau viennent du calcul pour des essais indépendants. Pour Guillaume, qui rejoue un niveau en connaissant son piège, ce sont des bornes basses (§4.3). Son taux par niveau se mesure au premier et au second essai, et l'on en tire sa réussite de run niveau par niveau.
3. **Après une défaite, que se passe-t-il ?** — **Décidée le 29/11/2026 : (a).**
   - (a) **On paie un point et on rejoue le niveau depuis le début ; « Reprendre là » devient un ticket de reprise, vendu au kiosque à l'étape 2.**
   - (b) On paie un point et on reprend là, toujours.

   *Pourquoi (a)* : le calcul de run s'applique tel quel, et la reprise garde sa valeur à un prix. Avec (b), il faut simuler les bots depuis la frise et serrer davantage les niveaux.
4. **Combien de niveaux ?**
   - (a) **8.**
   - (b) 6.

   *Pourquoi (a)* : le calcul de `faisabilite.md` couvre 8 niveaux, et 15 à 20 minutes tiennent dans une pause. On passe à 6 si la durée médiane dépasse 22 minutes à l'étape 1.
5. **Quand la Tournée s'ouvre-t-elle ?**
   - (a) **Quand les cinq bonus sont débloqués.**
   - (b) Dès le départ.
   - (c) Contre des étoiles.

   *Pourquoi (a)* : la réserve de run suppose qu'on connaît les bonus.
6. **Où vont les étoiles d'une Tournée ?**
   - (a) Au porte-monnaie de la Boutique seulement.
   - (b) Aussi au total qui ouvre l'Expert et les chapitres.
   - (c) **Nulle part : la Tournée ne donne pas d'étoiles ; les kilomètres sont sa monnaie.**

   *Pourquoi (c)*, recommandation changée le 30/11/2026 : avec la méta, un bilan qui distribue des kilomètres et des étoiles se lit mal sur un téléphone (`meta/proposition.md`, §9, question 7). (b) reste écartée : ces seuils mesurent la maîtrise de la campagne.
7. **Une Tournée gagnée compte-t-elle comme une victoire pour les seuils de bonus ?**
   - (a) **Non.**
   - (b) Oui.

   *Pourquoi (a)* : la run a sa réserve, la campagne la sienne.
8. **Le banc dans la Tournée ?**
   - (a) **Comme genre de rue d'abord ; une relique « banc partout » plus tard, après mesure.**
   - (b) Seulement comme genre de rue.
   - (c) Pas de banc dans la Tournée.

   *Pourquoi (a)* : c'est gratuit, puisque la v0.5.0 a mis le banc dans le mode infini (`docs/idees/banc.md`, §4). En Difficile, la rampe de la Tournée n'en donne qu'au 7ᵉ niveau, et Guillaume a décidé le 02/12/2026 de l'y retirer tant que le quartier Arrêt de car n'existe pas (§5.17) : un quartier à banc est le seul moyen d'en faire un décor.
9. **La difficulté au choix : comment ?**
   - (a) **Des panneaux à composer.**
   - (b) Une échelle de paliers numérotés.

   *Pourquoi (a)* : le joueur choisit où il souffre, dans le vocabulaire du jeu. L'échelle ressemble trop à un modèle connu.
10. **La Tournée du jour : combien d'essais ?**
    - (a) **Premier essai officiel, puis entraînement libre, comme le défi du jour.**
    - (b) Un seul essai, verrouillé.

    *Pourquoi (a)* : cohérent avec le défi du jour de la 1.0, et sans frustration si l'on est interrompu.
11. **Mélanger, dans la 1.0 : tiré ou choisi ?** (Question déjà ouverte dans `docs/v1.0.md`, §2.3.)
    - (a) **Choisi, ou au moins montré avant de valider.**
    - (b) Tiré au hasard.

    *Pourquoi (a)* : tiré sans aperçu, c'est du hasard de sortie au milieu d'un niveau.
12. **Le nom « la Tournée » convient-il ?**
    - (a) **Oui, comme nom de travail.**
    - (b) Un autre nom.

### 9.2 Les questions de la méta verticale (30/11/2026)

Le détail, les chiffres et les autres questions sont dans `meta/proposition.md`, §9.

13. **Où valent les deux runs sur trois ?** — **Décidée le 30/11/2026 : (a).** C'est la question 2, reposée : avec une méta qui rend plus fort, « deux sur trois » ne peut tenir partout.
    - (a) **Là où je joue : au front, l'affluence la plus haute où il gagne encore deux fois sur trois. À l'affluence 0, la Tournée finit vers 70 %.**
    - (b) À l'affluence 0, pour toujours. La force achetée ne s'y sentirait presque pas.
    - (c) Dès la 1ʳᵉ run, puis la base devient plus facile sans plafond : 99 % avec la méta pleine du test (mesuré).

    *Pourquoi (a)* : c'est la seule lecture qui tient les deux phrases de sa demande, « aller plus loin » et « deux sur trois ».
14. **Une méta resserrée ou longue ?** — **Décidée le 30/11/2026 : resserrée, si chaque run a l'air différente.**
    - (a) **Resserrée : 8 pièces, complète vers la 15ᵉ run (environ 4 heures). Le front du bot passe d'A0 à A2, celui d'un joueur qui apprend vers A4 ; au-delà, l'adresse.**
    - (b) Longue (`meta/economie.md`) : 31 à 39 runs, un front du bot vers A7, mais un petit panneau y rapporte plus qu'il ne coûte.
    - (c) Resserrée d'abord, puis une troisième pièce lourde si la mesure le permet.

    *Pourquoi (a)* : elle tient les deux runs sur trois sans faille ; (c) reste possible.

    **Réponse de Guillaume le 30/11/2026 : resserrée, à une condition.** Si c'est court, il faut que ce soit rejouable : chaque partie doit avoir l'air différente, grâce aux objets combinés différemment. Le Dépôt resserré est donc accepté, et la variété des runs devient une exigence. Le catalogue actuel la tient mal :
    - 4 ou 5 reliques de gain, qui changent ce qui rapporte, pas la façon de jouer (§5.13) ;
    - une seule relique de marge active à la fois (§5.14) ;
    - les correspondances de reliques à l'étape 7 ; les profils, les missions et la boîte à gants à l'étape 4b.

    Une étude dédiée, la variété des Tournées, dira ce qui doit avancer dans les étapes et comment mesurer que deux runs diffèrent. **Elle est faite** (`variete/proposition.md`) : ses propositions sont aux §5.12 à §5.14 et au §7, ses questions au §9.3.
15. **Comment plafonner ce qu'on emporte ?**
    - (a) **Deux places de car, plus une par panneau posé, deux au plus ; le matériel lourd ne monte qu'à son affluence.**
    - (b) Une charge de 2 points, plus 1 par point d'affluence, avec des pièces qui pèsent.
    - (c) Trois ou quatre places dès l'affluence 0.

    *Pourquoi (a)* : (b) rend les petits panneaux rentables ; (c) porte la base vers 75 % (trois pièces valent +14,9 points, mesuré + calcul).
16. **Un 4ᵉ klaxon au Dépôt ?**
    - (a) **Non : le Sursis, de pointe puis du dernier quartier.**
    - (b) Oui.

    *Pourquoi (a)* : un klaxon vaut +16,7 points d'un coup (mesuré) ; le Sursis, +5,1 puis +9,5 (mesuré + calcul).
17. **Des pièces qui récompensent le beau jeu ?**
    - (a) **Oui : la moitié du Dépôt (Feuille de route, Klaxon d'or, Mascotte, Détour).**
    - (b) Non : seulement des filets, plus faciles à mesurer.

    *Pourquoi (a)* : il trouvait le jeu facile ; une méta d'assurances ne change rien quand on joue bien.
18. **Les profils de départ, quand ?** — **Décidée le 30/11/2026 : (a).** Revue avec l'étude de la variété : la décision tient, et la Mascotte sert de profil léger dès l'étape 3 (question 25).
    - (a) **À l'étape 4b, avec deux profils en plus de l'Omnibus.**
    - (b) Dès l'étape 4a.
    - (c) À l'étape 7.

    *Pourquoi (a)* : six recherches sur huit les proposent, mais chaque profil demande sa calibration.
19. **La Tournée du jour avec le Dépôt ?**
    - (a) **Non : toujours nue.**
    - (b) Avec un équipement standard, le même pour tous.

    *Pourquoi (a)* : plus simple, et c'est une épreuve d'adresse pure.
20. **Le Service de nuit, après une victoire ?**
    - (a) **À l'étape 4b, borné à 4 arrêts.**
    - (b) Plus tard.

    *Pourquoi (a)* : c'est le sens le plus littéral d'« aller plus loin », et il ne risque rien.

### 9.3 Les questions de la variété des Tournées (30/11/2026)

Le détail, les mesures et le modèle sont dans `variete/proposition.md` (§11 pour ces questions, reprises ici mot pour mot). **Les cinq questions ont été décidées le 30/11/2026 : (a) pour toutes.**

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

## 10. Le tri des idées

**Les notes.** Prof. : profondeur des décisions. Lis. : lisibilité en portrait. Orig. : originalité. Joueur : réponse au joueur qui trouve le jeu facile et n'utilise pas ses bonus. Ces quatre notes vont de 1 (faible) à 3 (forte). **Preuve** : G (gratuite), R (redéfinie : « avec ta poche »), C (coûteuse : le modèle du solveur change). **Coût** : S, M, L. **Conv.** : l'idée jumelle de l'autre chercheur.

### Les idées de Claude

| N° | Idée | Prof. | Lis. | Preuve | Coût | Orig. | Joueur | Conv. | Verdict | Raison |
|---|---|---|---|---|---|---|---|---|---|---|
| C1 | La tournée en trois quartiers | 2 | 3 | G | M | 2 | 2 | G1 | **Retenue**, étape 1 | La structure en dents de scie du jeu ; 8 niveaux au lieu de 9, pour coller au calcul. |
| C2 | Le carrefour | 3 | 2 | G | M | 2 | 2 | G2 | **Retenue**, étape 3 | Un choix de route lisible en deux cartes, généré après le choix. |
| C3 | L'heure de pointe annoncée | 3 | 3 | G | S–M | 2 | 2 | G1, G12 | **Retenue**, étape 3 | Donne un but aux choix d'avant, sans règle inconnue. |
| C4 | Le raccourci | 2 | 3 | G | S | 2 | 1 | – | **Plus tard** | Deux longueurs à régler ; utile seulement si les runs sont trop longues. |
| C5 | Les tickets | 2 | 3 | G | S | 2 | 2 | G7 | **Retenue**, étape 2 | La mesure commune des choix ; tenir le par paie enfin. |
| C6 | Le kiosque | 2 | 2 | G | S–M | 2 | 3 | G7 | **Retenue**, étape 2 | La revente chiffre le prix de la thésaurisation. |
| C7 | Le tirage à trois, en sac | 2 | 3 | G | S | 1 | 2 | G5 | **Retenue**, étapes 1 et 2 | Simple, sans tirage mort ; le sac vient avec les reliques. |
| C8 | Les reliques de gain | 3 | 2 | G | S–M | 3 | 2 | G8 | **Retenue**, étape 3, **en lignes** (§5.13, révisé le 30/11/2026) | De la profondeur sans toucher aux règles ni au solveur ; attachées au décor, elles font des runs différentes (`variete/proposition.md`). |
| C9 | Les reliques de marge | 2 | 3 | G ; C pour les verbes | S à M–L | 2 | 2 | G7 | **Retenue en partie** : étapes 1 et 2 ; banc réinterprété (§5.17) ; Voiturier plus tard | Monotones donc sûres, mais à doser : +1 place pèse énormément. |
| C10 | La patience de la foule | 2 | 3 | G | S | 1 | 3 | G9 | **Retenue**, étape 1 | La conséquence qui manque au jeu, dans un format éprouvé. |
| C11 | La réserve de la run | 3 | 3 | G | M | 2 | 3 | G6 | **Retenue**, étape 2 | La réponse directe aux bonus jamais utilisés ; le reste ne compte pas au score. |
| C12 | Le pari des places | 3 | 3 | G | S | 3 | 3 | G10 | **Retenue**, étape 3 | Un risque choisi qui mord vraiment, gratuit pour la preuve jusqu'au par. |
| C13 | Les rues chargées et la dette | 2 | 2 | G | S–M | 2 | 3 | – | **Allures retenues** (étape 3, avant-goût à l'étape 1) ; **dette plus tard** | La bande est le vrai levier ; la dette s'empile et casse la run du jour. |
| C14 | La sonde | 2 | 3 | G | S | 3 | 2 | – | **Retenue**, étape 2 | Le solveur devient un objet de jeu ; elle remplace l'indice gratuit. |
| C15 | Les règles de quartier | 2 | 3 | G | S | 2 | 1 | G12 | **Retenue**, étape 2 (question 21, décidée le 30/11/2026) | Variété gratuite (le générateur recale, mesuré dans `variete/proposition.md`, §4) ; chaque quartier porte sa ligne de reliques. |
| C16 | La tournée du jour | 2 | 3 | G | S–M | 1 | 2 | G14 | **Retenue**, étape 5 (la variante) | Construite sur le défi du jour de la 1.0 ; premier essai officiel. |
| C17 | Les petites annonces | 2 | 2 | G | M | 2 | 1 | G13 | **Plus tard** | Beaucoup de textes à traduire pour une profondeur que le carrefour donne déjà. |
| C18 | Le passage obligé | 3 | 2 | R | M ; L pour l'Aimant | 3 | 3 | G6 | **Plus tard** (étape 7) | La seule idée qui redéfinit la promesse ; la preuve d'insolubilité est à soigner. |
| C19 | Les panneaux d'affluence | 2 | 3 | G | M | 3 | 3 | G15 | **Retenue**, étape 4a, corrigée (§5.15) | Le levier direct pour un joueur qui trouve le jeu facile, dans le vocabulaire du jeu. |
| C20 | Un catalogue qui s'élargit | 1 | 3 | G | S | 2 | 1 | G16 | **Retenue**, étape 4b, dans la méta verticale (§5.16) | Les missions ajoutent des reliques et des quartiers au tirage ; la force, elle, vient du Dépôt. |
| C21 | Le relevé de service | 1 | 3 | G | S–M | 2 | 2 | G20 | **Retenue**, étape 2 | Rend le par visible ; la base de l'axe instructif. |
| C22 | Les techniques nommées | 2 | 2 | G | M | 3 | 2 | G18 | **Retenue**, étape 6 | Le transfert réfléchi ; les faux positifs sont évités par la preuve. |
| C23 | L'auto-école | 2 | 3 | G | M | 2 | 1 | G21 | **Retenue**, étape 6 | Un aquarium facultatif d'une minute ; l'échec productif. |
| C24 | Les fiches « Pour de vrai » | 1 | 3 | G | S + textes | 2 | 1 | G19 | **Retenue**, étape 6 | Nomme un lien que le jeu ne crée pas seul ; une fiche par run. |

### Les idées de Gemini

| N° | Idée | Prof. | Lis. | Preuve | Coût | Orig. | Joueur | Conv. | Verdict | Raison |
|---|---|---|---|---|---|---|---|---|---|---|
| G1 | Le Service en trois tranches | 2 | 3 | G | S | 2 | 2 | C1 | **Retenue**, étape 1, avec C1 | La même structure ; 8 niveaux. |
| G2 | La feuille de route à deux voies | 3 | 2 | G | M | 2 | 2 | C2 | **Retenue**, étape 3, avec C2 | Sans générer les deux rues d'avance. |
| G3 | Les prolongations | 2 | 3 | G | S–M | 1 | 2 | – | **Retenue**, étape 4b, sous la forme du Service de nuit | Bornées à 4 arrêts après la victoire, pour finir ; « aller plus loin » au sens propre. |
| G4 | La marge reportée | 2 | 2 | C | M | 2 | 2 | – | **Écartée** | Le cône sort du modèle et fait boule de neige ; la prime de par fait le même travail. |
| G5 | Le choix d'outillage | 3 | 2 | C pour les verbes | M–L | 2 | 2 | C7, C9 | **En partie** : tirage retenu (étape 1) ; banc réinterprété ; marche arrière plus tard ; Départ anticipé et Voie prioritaire **écartés** | Départ anticipé laisse un passager sans siège ; Voie prioritaire double le banc. |
| G6 | La trousse fermée et les niveaux à outils | 3 | 3 | G (trousse), R (outils) | M | 2 | 3 | C11, C18 | **Trousse retenue** (étape 2) ; **niveaux à outils plus tard** (étape 7) | La même réponse que C11 ; l'outil obligé attend, avec + Place seule. |
| G7 | L'atelier de régulation | 2 | 2 | G | M | 2 | 3 | C6 | **Retenue**, étape 2, avec C6 | La place pour la run est limitée à une ; le banc à 2 sièges est écarté (hors modèle). |
| G8 | Les consignes combinables | 2 | 2 | G ou C | M | 2 | 2 | C8 | **En partie**, étape 3 | Celles qui paient en tickets rejoignent C8 ; la place temporaire sort du modèle. |
| G9 | La patience liée à la frise | 2 | 3 | G | S | 2 | 3 | C10 | **Retenue**, étape 1 ; « Reprendre là » en ticket à l'étape 2 | La même jauge ; la reprise garde sa valeur d'apprentissage, à un prix. |
| G10 | Les contrats à risque | 3 | 3 | G | S | 2 | 3 | C12 | **Retenue**, étape 3, avec C12 | « Tenir le par » et « sans bonus » ; « −1 place », c'est le pari. |
| G11 | L'Annuler rationné et l'aperçu | 2 | 3 | G | S | 2 | 2 | C11 | **Annuler en charges retenu** (étape 2) ; **aperçu plus tard**, pour tout le jeu | L'aperçu d'embarquement sert la campagne autant que la run. |
| G12 | Les incidents de circulation | 2 | 3 | G | S | 2 | 1 | C15, C3 | **Retenue**, étape 3, avec C15 | Les mêmes paramètres ; une règle par quartier. |
| G13 | Les imprévus de régulation | 2 | 2 | G | S ; M avec les textes | 2 | 1 | C17 | **Plus tard** | Comme C17 : des textes à traduire, une profondeur déjà couverte. |
| G14 | Le Service du jour | 2 | 3 | G | S | 1 | 2 | C16 | **Retenue**, étape 5, avec C16 | Premier essai officiel, comme le défi du jour de la 1.0. |
| G15 | Les 12 paliers d'Affluence | 2 | 3 | G | M | 1 | 3 | C19 | **Retenue sous la forme de C19**, étape 4a | L'échelle numérotée est trop proche d'un modèle connu ; ses cibles (0,25 à 0,35) sont intenables. |
| G16 | Les profils de régulateur | 2 | 2 | G | M | 2 | 1 | C20 | **Retenue**, étape 4b, avec deux profils | Six recherches de la méta sur huit les proposent ; le profil « banc » devient un quartier. |
| G17 | Le pont avec la campagne et la sauvegarde | 1 | 3 | G | M | 1 | 1 | – | **Retenue**, étapes 1 et 4a | Une clé de sauvegarde à part ; les étoiles de la Tournée deviennent une question (§9, question 6). |
| G18 | L'autopsie de bouchon | 2 | 3 | G | S | 2 | 2 | C22 | **Retenue**, étape 6 | Le jeu connaît déjà trois causes ; il reste à leur donner un nom de système. |
| G19 | Le carnet de régulation | 1 | 3 | G | S | 2 | 1 | C24 | **Retenue**, étape 6, avec C22 et C24 | Facultatif, ouvert hors partie. |
| G20 | La courbe d'occupation | 2 | 3 | G | S | 2 | 2 | C21 | **Retenue**, étape 2, avec C21 | Le même relevé ; il fait voir le par. |
| G21 | Les cas d'école | 2 | 3 | G | S | 2 | 1 | C23 | **Plus tard** en mini-runs ; l'idée entre dans l'auto-école (étape 6) | Le « banc obligatoire » est déjà le chapitre 3 de la 1.0. |

**Le bilan du tri.** Sur 45 idées :
- 39 retenues, dont 6 en partie (C9, C13, G5, G6, G8, G11) et une sous une autre forme (G15, devenue C19) ;
- 5 pour plus tard (C4, C17, C18, G13, G21) ;
- 1 écartée en entier (G4).

Trois sous-idées sont aussi écartées : le Départ anticipé et la Voie prioritaire (G5), la place temporaire (G8).

**Les idées de la méta.** Les 148 idées des recherches de la méta (MA, MB, MC, MD, M1 à M4) sont triées dans `meta/proposition.md`, §10. La relecture de Gemini (K1 à K15) est jugée au §12 du même fichier.

---

## 11. Les sources

J'ai ouvert chaque lien de la première liste pendant cette étude. Je dis ce que la page soutient dans ce plan. Les paraphrases sont les miennes.

### 11.1 Les sources vérifiées

**Le genre**
- [1] Game Developer, *Rogue co-creator: permadeath was never supposed to be about pain*, 2016 (Toy et Wichman). La mort permanente pour que les décisions comptent ; Wichman dit « consequence persistence ». https://gamedeveloper.com/design/-i-rogue-i-co-creator-permadeath-was-never-supposed-to-be-about-pain-
- [2] RogueBasin, *Berlin Interpretation*, 2008. Les neuf facteurs de forte valeur, les six de faible valeur ; « comprendre », pas « contraindre ». https://www.roguebasin.com/index.php/Berlin_Interpretation

**Le hasard, les décisions, le risque**
- [3] Keith Burgun, *Randomness and Game Design*, Game Developer, 15 octobre 2014. Hasard d'entrée et de sortie. https://www.gamedeveloper.com/design/randomness-and-game-design
- [4] Mark Brown, *Blue Prince: can a random puzzle game work?*, Game Maker's Toolkit, 8 mai 2025. Un code connu, un coffre absent pendant trois ou quatre runs. https://gmtk.substack.com/p/blue-prince-can-a-random-puzzle-game
- [5] Game Developer, *GDC 2012: Sid Meier on how to see games as sets of interesting decisions*. Les six critères d'une décision intéressante. https://www.gamedeveloper.com/design/gdc-2012-sid-meier-on-how-to-see-games-as-sets-of-interesting-decisions
- [8] Wikipédia (anglais), *868-HACK*. Grille de 6×6 ; chaque mur affiche le nombre d'ennemis qu'il libère. https://en.wikipedia.org/wiki/868-HACK
- [9] Game Developer, *Road to the IGF: Mega Crit Games' Slay the Spire*, 2020. Le chemin ajoute risque, récompense et planification ; idée reprise de *FTL*. https://www.gamedeveloper.com/disciplines/road-to-the-igf-mega-crit-games-i-slay-the-spire-i-
- [10] Mahsa Bazzaz et Seth Cooper, *Analysis of Uncertainty in Procedural Maps in Slay the Spire*, FDG 2025. Les runs gagnées ont une entropie de chemin plus élevée (actes 2 et 3), sur 20 000 runs. https://arxiv.org/html/2504.03918v1
- [13] Hard Drop Tetris Wiki, *Bag*. Au plus 12 pièces entre deux barres. https://harddrop.com/wiki/Bag

***Into the Breach* et *FTL***
- [6] Game Developer, *Reimagining failure in strategy game design in Into the Breach*. Le réseau électrique, vie de la run, 7 points au plus ; les robots se réparent. https://www.gamedeveloper.com/design/reimagining-failure-in-strategy-game-design-in-i-into-the-breach-i-
- [7] William Hughes, *Would an "Undo" button ruin Slay The Spire 2?*, The A.V. Club, 20 mars 2026. L'annulation limitée d'*Into the Breach* comme juste milieu. https://www.avclub.com/slay-the-spire-2-mewgenics-roguelikes
- [19] Game Developer, *How Subset Games made the jump from FTL to Into the Breach*, 2018. Le boss de *FTL* trop chargé de nouveautés ; une fin sur des compétences pratiquées ; le joueur décide en cours de run quand lancer la fin. https://gamedeveloper.com/business/how-subset-games-made-the-jump-from-i-ftl-i-to-i-into-the-breach-i-
- [21] Game Developer, *Into the Breach dev on UI design: sacrifice cool ideas for the sake of clarity every time*, 2018. La clarté d'abord ; l'animation plutôt que le texte. https://www.gamedeveloper.com/design/-i-into-the-breach-i-dev-on-ui-design-sacrifice-cool-ideas-for-the-sake-of-clarity-every-time-
- [27] GDC Vault, *'Into the Breach' Design Postmortem*, Matthew Davis, GDC 2019. La page ne donne qu'un résumé : contenu coupé, difficulté, dose de hasard. https://www.gdcvault.com/play/1025772/

**Runs, tirages, mobile**
- [11] Scott Fine, *Finding the Fun: Archero, Part 1 – Gameplay*, Game Developer, 2019. Des salles de moins d'une minute ; une capacité parmi trois. https://gamedeveloper.com/design/finding-the-fun-archero-part-1---gameplay
- [12] Dinosaur Polo Club, *Mini Metro alpha9*, 21 avril 2014. Deux améliorations à moitié tirées au hasard, chaque fin de semaine. https://dinopoloclub.com/2014/04/21/mini-metro-alpha9/
- [14] Highland et Sundstrom, *Postmortem: Prototyping Let's! Revolution!*, Game Developer, 2023. Moins de choix à l'aveugle ; la boutique entre les niveaux, la rareté qui ajoute du drame. https://www.gamedeveloper.com/production/prototyping-i-let-s-revolution-i-transforming-i-minesweeper-i-into-a-turn-based-strategy-roguelike
- [17] Mike Rose, *The understated genius of the Spelunky Daily Challenge*, Game Developer, 29 août 2013. Un essai, le même monde pour tous ; le reste du jeu devient un entraînement. https://www.gamedeveloper.com/design/the-understated-genius-of-the-i-spelunky-i-daily-challenge
- [18] Forgotten Arbiter, *Is Every Game of Slay the Spire Winnable?*, 2020. Plusieurs milliards de graines, aucune prouvée impossible. https://forgottenarbiter.github.io/Is-Every-Seed-Winnable
- [28] GDC Vault, *'Slay the Spire': Metrics Driven Design and Balance*, Anthony Giovannetti, GDC 2019. Le réglage par les données, dès le début. https://gdcvault.com/play/1025731/

***Hades***
- [15] Inverse, entretien avec Greg Kasavin sur le mode Dieu, 2021. Difficulté contre rejouabilité ; 20 % de résistance, +2 % par mort, jusqu'à 80 %. https://inverse.com/gaming/hades-god-mode-interview
- [16] Wikipédia (anglais), *Hades (video game)*. Le Pacte, ouvert après la première victoire ; récompenses rares ; le mode Dieu. https://en.wikipedia.org/wiki/Hades_(video_game)

**Puzzles et jeux déterministes à runs**
- [20] Mark Brown, *How I made Word Play*, Game Maker's Toolkit, 2025. Les manches spéciales ; « vies » devenu « coups ». https://gmtk.substack.com/p/how-i-made-word-play
- [22] Matt Thrower, critique de *Hoplite*, Pocket Gamer, 2014. Tour par tour et déterministe ; un sanctuaire par étage. https://www.pocketgamer.com/hoplite/review/
- [23] QCF Design, *My my, how puzzling…*, 2011. Les énigmes de *Desktop Dungeons*, sans chance, servent de tutoriels avancés. https://www.qcfdesign.com/?p=504
- [24] Game Developer, *Sparking joy through tile placement in idyllic village builder Dorfromantik*, 2021. Les quêtes posées comme des demandes, sans punir. https://www.gamedeveloper.com/disciplines/sparking-joy-through-tile-placement-in-idyllic-village-builder-i-dorfromantik-i-
- [25] Chess.com, *Puzzle Rush: Chess.com's new addictive feature*, 2018. Cinq minutes, de plus en plus dur, trois erreurs. https://www.chess.com/news/view/puzzle-rush-chess-coms-new-addictive-feature
- [26] Brendon Bigley, *Good Sudoku is a roguelike*, 2020. Chaque indice ajoute un outil ; le savoir est la progression. https://medium.com/from-the-aether/good-sudoku-is-a-roguelike-11dcc2e92baa

**Apprendre en jouant**
- [29] James Paul Gee, *Learning by design: games as learning machines*, Game Developer, 2004. Problèmes bien ordonnés, aquariums, information au moment où elle sert. https://gamedeveloper.com/design/learning-by-design-games-as-learning-machines
- [30] Wouters et al., méta-analyse sur les jeux sérieux, *Journal of Educational Psychology* 105(2), 2013. Effets de 0,29 et 0,36, pas plus motivants ; plus forts avec un complément et plusieurs séances. https://research-portal.uu.nl/en/publications/a-meta-analysis-of-the-cognitive-and-motivational-effects-of-seri/
- [31] Sala, Tatlidil et Gobet, *Video game training does not enhance cognitive ability*, *Psychological Bulletin* 144(2), 2018. Aucune preuve d'effet sur les capacités cognitives générales. https://researchonline.lse.ac.uk/id/eprint/102169
- [32] Phys.org, sur la méta-analyse de Sinha et Kapur (2021). 53 études ; chercher avant l'explication fait mieux apprendre ; quatre mécanismes. https://phys.org/news/2021-09-productively-wiser.html
- [33] APS Observer, *Desirable difficulties* (Bjork), 2016. Espacer, mélanger, se tester ; la performance d'entraînement mesure mal l'apprentissage. https://www.psychologicalscience.org/observer/desirable-difficulties
- [34] Wikipédia (anglais), *Transfer of learning*. Transfert proche et lointain ; route basse et route haute ; les stratégies de Perkins et Salomon. https://en.wikipedia.org/wiki/Transfer_of_learning

**Files d'attente, informatique, complexité**
- [35] Wikipédia (anglais), *Little's law*. L = λW ; l'exemple du magasin. https://en.wikipedia.org/wiki/Little%27s_law
- [36] Wikipédia (anglais), *Kingman's formula*. Le terme ρ / (1 − ρ). https://en.wikipedia.org/wiki/Kingman%27s_formula
- [37] Wikipédia (anglais), *Deadlock (computer science)*. Les quatre conditions de Coffman. https://en.wikipedia.org/wiki/Deadlock_(computer_science)
- [38] Wikipédia (anglais), *Page replacement algorithm*. L'algorithme optimal de Bélády. https://en.wikipedia.org/wiki/Page_replacement_algorithm
- [39] Wikipédia (anglais), *Head-of-line blocking*. Seulement en réseau : l'analogie avec la file est la nôtre. https://en.wikipedia.org/wiki/Head-of-line_blocking
- [40] Hearn et Demaine, *PSPACE-completeness of sliding-block puzzles…*, 2002. Le résumé cite la PSPACE-complétude de *Rush Hour* comme un résultat existant, qu'il reprend. https://arxiv.org/abs/cs/0205005
- [41] John Sterman, *The Beer Game*, MIT System Dynamics Group. Jeu du MIT du début des années 1960 ; les joueurs accusent la demande, qui n'a changé qu'une fois. https://web.mit.edu/jsterman/www/SDG/beergame.html

### 11.2 Les sources trouvées mais pas lues en entier

Le lien répond, mais je n'ai pu lire que le titre ou une page d'accueil. Le plan ne s'appuie pas sur elles.
- Les vidéos de Game Maker's Toolkit citées par Gemini. Les titres sont exacts, le contenu n'est pas vérifié :
  - *Roguelikes, Persistency, and Progression* (https://www.youtube.com/watch?v=G9FB5R4wVno). Les « trois piliers » que Gemini lui attribue ne sont donc pas repris.
  - *The Two Types of Random in Game Design* (https://www.youtube.com/watch?v=dwI5b-wRLic). Burgun [3] porte l'idée.
  - *What Makes a Good Puzzle?* (https://www.youtube.com/watch?v=zsjC6fa_YBg).
- Sala et Gobet, *Trends in Cognitive Sciences*, 2019 (https://doi.org/10.1016/j.tics.2018.10.004) : le DOI renvoie chez l'éditeur, page non lue.
- Sala et al., *Collabra: Psychology*, 2019 (https://doi.org/10.1525/collabra.203) : le DOI mène à *Near and Far Transfer in Cognitive Training…* ; page refusée (403).
- Shute et Ventura, *Stealth Assessment*, MIT Press, 2013 (https://doi.org/10.7551/mitpress/9589.001.0001) : le DOI mène au livre ; page refusée (403). Gemini l'attribue à Shute seule. C'est un livre sur l'évaluation intégrée au jeu ; il ne « montre » pas à lui seul ce que Gemini lui fait dire.
- Perkins et Salomon, *Transfer of Learning*, 1992 (https://www.researchgate.net/publication/2402396_Transfer_Of_Learning) : page refusée (403). La distinction route basse / route haute est reprise par [34].
- Le blog de Michael Brough, *Mighty Vision* (https://mightyvision.blogspot.com/) : il existe, mais c'est une page d'accueil. Elle ne soutient pas, à elle seule, l'idée du pari sur soi.
- Tom Francis, *What Works And Why: Betting on yourself in 868-Hack*, Rock Paper Shotgun, 16 août 2018 (https://www.rockpapershotgun.com/2018/08/16/what-works-and-why-betting-on-yourself-in-868-hack/) : repéré par Wikipédia, mais le site refuse l'outil de lecture. C'est sans doute la bonne source pour le pari sur soi ; à lire.
- Les autres sources de Claude que je n'ai pas rouvertes (S8, S15, S16, S22, S25, S27, S29, S33, S34, S36, S37, S41 de sa recherche) : le plan ne s'appuie pas sur elles.

### 11.3 Les liens retirés ou corrigés

| Lien cité | Par | Problème | Ce que j'en fais |
|---|---|---|---|
| https://gdcvault.com/play/1026049/Into-the-Breach-Design | Gemini | Mène à une autre conférence : l'art d'*Afterparty* (Night School Studio). | Corrigé en [27]. La page ne soutient pas l'affirmation de Gemini sur une IA qui « génère des problèmes serrés » ; je m'appuie sur [6], [19], [21]. |
| https://www.gdcvault.com/ | Gemini | Lien vers l'accueil du site, pour la conférence de *Slay the Spire*. Il ne soutient rien. | Corrigé en [28], qui parle du réglage par les données, pas des « 20 niveaux d'Ascension » ni de la « transparence des intentions ». |
| https://www.deconstructoroffun.com/blog/how-do-you-find-and-scale-an-indie-hit-like-balatro | Gemini | Erreur 404. L'article réel (6 octobre 2025) est un entretien sur l'édition du jeu, pas une analyse de ses mécaniques. | Retiré. Les remarques sur *Balatro* ne sont pas reprises. |
| https://www.rockpapershotgun.com/868-hack-review-pc | Gemini | Page inaccessible, et aucune critique de ce nom trouvée. | Remplacé par [8] ; l'article de Tom Francis est signalé au §11.2. |
| https://en.wikipedia.org/wiki/Deadlock#Necessary_conditions | Gemini | Mène à une page d'homonymie. | Corrigé en [37]. |
| https://en.wikipedia.org/wiki/Head-of-line_blocking | Gemini | Ne parle que de réseaux, pas de files de caisse ni de quais. | Gardé en [39], comme analogie signalée. |
| https://arxiv.org/abs/cs/0205005 | Claude | Le résumé cite la PSPACE-complétude de *Rush Hour* comme un résultat antérieur, pas comme le sien. | Gardé en [40], avec cette précision. |
| https://doi.org/10.1037/bul0000139 | Gemini | Sala et al. 2018 ne dit rien du transfert *proche* pour les jeux. | Remplacé par la version lisible [31] ; seule la conclusion sur le transfert lointain est reprise. |



