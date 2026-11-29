# Recherche « Claude » : une direction roguelike pour *Bouchon !*

**En bref.**
- Une **run** est une partie longue, faite de plusieurs niveaux enchaînés, qu'on gagne ou qu'on perd en entier. Pour *Bouchon !*, je propose une run de 9 niveaux en trois quartiers, de 20 à 25 minutes.
- Le hasard reste **entre** les niveaux : quelles rues on vous propose, quelles récompenses, quel kiosque. Chaque niveau reste déterministe et visible en entier avant le premier coup.
- **La garantie.** Chaque niveau d'une run est prouvé gagnable sans rien en poche. Ce que porte le joueur ne lui donne que de la marge. Une run est donc toujours gagnable par un joueur parfait, quels que soient la graine et ses choix.
- **Les bonus prennent du sens** parce qu'ils appartiennent à la run, qu'une défaite coûte de la patience, et qu'ils permettent de prendre des risques payants.
- 24 idées, C1 à C24, en six familles. Cette numérotation est propre à ce document. Les idées de la recherche précédente (`docs/idees/recherche_claude.md`) sont citées par leur nom, pas par leur numéro.
- Deux concepts de run : **« Heure de pointe »** (run complète, 20 à 25 minutes, ou environ 19 avec le raccourci) et **« Le Service du jour »** (5 niveaux à graine du jour, environ 15 minutes, plus instructif).
- Les chiffres mesurés sur le code viennent de `faisabilite.md`, dans ce même dossier. Je m'y appuie sans le refaire.

---

## 1. Synthèse de la recherche

### 1.1 Le vocabulaire, expliqué

- **Roguelike.** Le mot vient de *Rogue* (1980), un jeu d'exploration de donjon en caractères ASCII. Ses auteurs, Michael Toy et Glenn Wichman, voulaient que chaque décision compte. Pour eux, l'essentiel n'était pas la mort elle-même. C'était qu'on ne puisse pas défaire les décisions qui y mènent [S2]. Les numéros [S…] renvoient à la liste des sources, en fin de document.
- **Run.** Une partie entière, du début à la fin ou à la défaite. On en fait beaucoup. Chacune est différente.
- **Mort permanente** (*permadeath*). Perdre fait recommencer la run depuis le début. Wichman préfère parler de **persistance des conséquences** : ce qui est fait reste fait [S2].
- **L'interprétation de Berlin.** C'est une définition écrite en 2008, à une conférence de développeurs de roguelikes à Berlin [S1]. Ce n'est pas une liste à cocher : c'est une échelle. Elle donne neuf facteurs « de forte valeur » :
  - un monde généré au hasard ;
  - la mort permanente ;
  - le tour par tour : le temps n'avance que quand on joue ;
  - une grille ;
  - un seul mode de jeu (on se déplace et on agit dans le même écran) ;
  - de la complexité : plusieurs façons de résoudre un même problème ;
  - la gestion de ressources rares ;
  - le combat (« hack'n'slash ») ;
  - l'exploration et la découverte.

  Et six facteurs « de faible valeur », comme un seul personnage ou l'affichage en ASCII. Les auteurs disent eux-mêmes qu'elle sert à comprendre le genre, pas à juger les jeux.
- ***Bouchon !* face à Berlin.** Le jeu coche déjà la grille, le tour par tour, le mode unique, la complexité et la gestion d'une ressource rare (les places d'attente). Le mode infini apporte la génération au hasard. Il manque surtout **la persistance des conséquences** : aujourd'hui, perdre un niveau ne coûte rien, et on recommence aussitôt. Il n'y a ni combat ni exploration, et c'est très bien ainsi : le jeu est à information parfaite.
- **Roguelite.** Le mot s'est répandu vers 2013, avec *Rogue Legacy*. Il désigne un jeu à runs où quelque chose reste d'une run à l'autre.
- **Méta-progression.** Ce qui reste d'une run à l'autre : des déblocages, des améliorations, des records. Elle peut être de la **puissance** (on devient plus fort) ou de la **variété** (on a plus de choses à essayer).
- **Draft** (tirage). Choisir une carte parmi quelques-unes, puis recommencer plus tard. On construit ainsi son jeu pendant la run.
- **Relique.** Un objet qu'on garde jusqu'à la fin de la run et qui change une règle ou un gain.
- **Synergie.** Deux choix qui valent plus ensemble que séparément. C'est le moteur des runs réussies : on cherche des combinaisons.
- **Économie de run.** Une monnaie qui ne vit que dans la run. Elle donne une mesure commune à des choix différents.
- **Risque choisi.** Le joueur accepte une difficulté de plus contre une récompense. Le risque n'est plus subi : il devient une décision.
- **Hasard d'entrée et hasard de sortie.** Keith Burgun distingue deux hasards [S3] :
  - le **hasard d'entrée** arrive *avant* la décision et l'informe : une carte générée, des cartes posées face visible ;
  - le **hasard de sortie** arrive *entre* la décision et son effet : un jet de dé qui décide si l'attaque touche.

  Pour lui, seul le premier a sa place dans un jeu de stratégie. Le second coupe le lien entre le choix et le résultat.
- **Graine.** Le nombre qui fixe tous les tirages d'une génération. Même graine, même niveau. *Bouchon !* le garantit déjà, en natif comme dans le navigateur.
- **Défi du jour.** Une graine tirée de la date. Tout le monde joue la même chose ce jour-là.
- **Paliers de difficulté.** Des niveaux de difficulté qu'on débloque en gagnant. Dans *Slay the Spire*, chaque palier d'« Ascension » ajoute une contrainte aux précédentes. Dans *Hades*, le joueur compose lui-même ses contraintes, et monter la difficulté donne des récompenses rares [S30].

### 1.2 Pourquoi une run marche

**Les mêmes règles, des situations neuves.** Une run mélange les situations. On ne peut pas mémoriser une solution : il faut comprendre. La recherche sur l'apprentissage va dans ce sens. Mélanger les types d'exercices rend l'entraînement plus pénible, mais la mémoire à long terme meilleure. Les Bjork appellent cela des **difficultés désirables** [S43]. Une run, c'est un entraînement mélangé.

**Des décisions qui durent.** Sid Meier définit un jeu comme une suite de décisions intéressantes [S11]. Une décision est intéressante si :
- elle coûte quelque chose (un compromis) ;
- elle dépend de la situation ;
- elle laisse s'exprimer un style ;
- elle pèse sur la suite ;
- le joueur a assez d'information pour la prendre ;
- le jeu montre clairement ce qu'elle a produit.

Un choix évident, ou fait au hasard, n'est pas intéressant. Dans *Bouchon !* aujourd'hui, presque toutes les décisions vivent dans un seul niveau. Une run ajoute des décisions qui durent : un bonus dépensé maintenant manquera plus tard.

**L'échec qui apprend.** Jesper Juul appelle cela le **paradoxe de l'échec** : nous voulons réussir, et pourtant nous choisissons des jeux où nous allons échouer. Pour lui, échapper à l'échec, souvent en progressant, est un plaisir central du jeu [S37]. Chez Supergiant, Greg Kasavin a voulu que la mort dans *Hades* ne décourage pas : le temps passé ne doit jamais sembler perdu [S27]. Le jeu reste attentif à ce qui s'est passé pendant la run.

**Le risque choisi.** Dans *Slay the Spire*, le chemin sur la carte ajoute du risque, de la récompense et de la planification. Son concepteur, Anthony Giovannetti, dit avoir repris cette idée de *FTL* [S7]. Une étude de 2025 sur des runs de joueurs montre que les runs gagnées ont pris, en moyenne, des chemins plus incertains [S10]. Le risque bien choisi paie.

**La difficulté choisie.** Kasavin explique que la grande difficulté des roguelikes s'oppose à ce qui les rend rejouables. Ce qu'on aime, c'est que chaque run soit différente. Une difficulté brutale empêche d'y arriver [S28]. *Hades* sépare donc les deux : un mode « Dieu » qui rend le héros un peu plus résistant à chaque mort, pour ceux qui en ont besoin, et des contraintes à la carte pour ceux qui veulent plus dur [S28, S30].

**Le hasard qu'on lit avant d'agir.** Terry Cavanagh, dans *Dicey Dungeons*, donne au joueur un équipement fixe qu'il planifie, et des dés au hasard. Quand un personnage était trop aléatoire, il l'a rendu plus prévisible [S25]. La règle est la même que chez Burgun : on planifie avec ce qu'on sait.

**La mesure.** L'équipe de *Slay the Spire* a réglé son jeu sur les données des runs, dès le début [S8]. *Bouchon !* a mieux : des joueurs simulés qui jouent des milliers de parties en quelques secondes.

### 1.3 Ce qui rend une run creuse ou frustrante

- **Le hasard de sortie.** Il casse la planification [S3]. Dans un puzzle, c'est pire : on ne peut plus raisonner.
- **Attendre le bon tirage.** Mark Brown a analysé *Blue Prince*, un puzzle dont les pièces sont tirées au hasard chaque jour. La solution d'une énigme peut rester inutilisable pendant plusieurs jours, faute d'avoir tiré la bonne pièce. Il conclut que le hasard s'y bat souvent contre la résolution, et que le jeu ne respecte pas son temps [S13].
- **Deviner.** Les auteurs de *Let's! Revolution!*, un démineur devenu roguelike, ont chassé les situations où il faut tirer à pile ou face. Pour eux, c'est un choix sans sens et un résultat imprévisible [S20].
- **Un boss qui change les règles.** Matthew Davis le reconnaît : le boss final de *FTL* introduisait trop de choses qu'on ne pouvait pas préparer. Pour *Into the Breach*, l'équipe a voulu une fin qui s'appuie sur ce que le joueur sait déjà [S5].
- **La puissance qui remplace l'adresse.** C'est la critique la plus fréquente de la méta-progression : quand on gagne parce qu'on a « farmé », la victoire perd son sens. Les sources sur ce point sont surtout des forums ; je le note comme une critique répandue, sans en faire une loi.
- **Trop ou pas assez d'annulation.** Sans annulation, on n'ose rien. Avec une annulation illimitée, rien ne compte plus. *Into the Breach* permet de déplacer ses robots librement, et de remonter un tour une seule fois par combat. Un critique y voit un juste milieu [S6].
- **Les runs trop longues sur téléphone.** Sur mobile, les rencontres doivent être courtes. Dans *Archero*, une salle dure moins d'une minute [S31].

### 1.4 Les jeux déterministes ou de puzzle qui ont pris une structure de run

| Jeu | Ce qui est fixe et visible | Où vit le hasard | Ce qu'en disent les auteurs ou la critique | Leçon pour *Bouchon !* |
|---|---|---|---|---|
| *Into the Breach* (Subset, 2018) | Les attaques ennemies sont annoncées avant le tour. | Les missions, les ennemis qui arrivent, les récompenses. | Le vrai enjeu n'est pas les robots, mais le réseau électrique des villes, qui sert de barre de vie à la run (7 points au plus) [S4]. On remonte un tour une fois par combat [S6]. La fin s'appuie sur des compétences connues ; le nombre d'îles avant la fin est au choix du joueur [S5]. | Une jauge de run unique et basse. Une seule annulation forte. Un boss sans règle nouvelle. Une fin dont la date se choisit. |
| *Hoplite* (2013, mobile) | Tour par tour et déterministe : les ennemis répondent de façon prévisible. | La génération des étages. | Chaque étage a un sanctuaire où l'on choisit de se soigner ou de prendre un pouvoir [S17]. | Un puzzle déterministe tient une run entière sur téléphone. |
| *Desktop Dungeons* (QCF, 2010-2013) | Les énigmes du mode « puzzle » sont petites, révélées d'emblée, sans hasard. | Les donjons du mode principal. | Pour Danny Day, la difficulté mesure la densité de décisions importantes ; tout choix évident a été retiré [S18]. Les énigmes servent de tutoriels avancés et ouvrent les yeux sur de nouvelles façons de jouer [S19]. | Des niveaux-leçons dans la run. Retirer les choix évidents. |
| *Imbroglio* (Michael Brough, 2016) | Une grille de 4×4. | Les ennemis et les tirages. | Brough trouve libérateur de faire tout petit : une longue montée en puissance dans un espace minuscule [S15]. | La profondeur vient des règles, pas de la taille du plateau. |
| *Mini Metro* (Dinosaur Polo Club) | Les règles du réseau. | Les stations, et le choix hebdomadaire. | Dès les versions alpha, chaque fin de semaine propose une amélioration à choisir parmi deux, tirées à moitié au hasard [S21]. L'équipe veut que tout soit transparent pour le joueur [S22]. | Deux options suffisent. Un jeu de transport tient la structure de run. |
| *Dorfromantik* (Toukana, 2021) | Les tuiles posées. | L'ordre des tuiles. | Les quêtes sont posées sur le plateau comme des demandes à satisfaire. Elles ne punissent pas celui qui joue pour le plaisir [S23]. La partie s'arrête quand la pile de tuiles est vide, et les quêtes réussies la regarnissent (règle du jeu). | Une ressource de run que le bon jeu regarnit. Un puzzle calme peut avoir de la tension. |
| *Puzzle Rush* (Chess.com, 2018) | Chaque problème d'échecs a une solution. | L'ordre des problèmes. | Cinq minutes, des problèmes de plus en plus durs, et trois erreurs mettent fin à la série [S24]. | Une run de puzzles exacts, avec trois erreurs permises. |
| *Good Sudoku* (Zach Gage, 2020) | Les règles du sudoku, inchangées. | Les grilles. | Les indices montrent la technique, pas seulement le chiffre. Un critique y voit un roguelike : chaque partie ajoute un outil à sa boîte [S35, S36]. | Nommer les techniques. Le savoir du joueur est la vraie progression. |
| *Word Play* (Mark Brown, 2025) | Les règles d'orthographe. | Les lettres. | Des manches spéciales imposent une contrainte (un mot de six lettres, une lettre obligatoire). « Vies » a été renommé « coups », car perdre une vie pour un mot juste n'avait pas de sens [S14]. | Des règles de manche lisibles. Des noms qui disent ce qu'ils font. |
| *Let's! Revolution!* (2023) | La logique du démineur. | Les labyrinthes. | Ils ont retiré les situations à deviner, déplacé la boutique entre les niveaux pour créer de la rareté, et adouci la sanction pour élargir le public [S20]. | Jamais de choix à l'aveugle. La rareté crée le drame. |
| *Blue Prince* (2025) | Les énigmes. | Le tirage des pièces. | Contre-exemple : le hasard empêche souvent de résoudre ce qu'on a compris [S13]. | Ne jamais mettre la solution d'un niveau derrière un tirage. |
| *Spelunky*, défi du jour (2013) | La graine du jour. | Rien, ce jour-là. | Une seule tentative, la même pour tous. Mike Rose finit par voir le reste du jeu comme un entraînement [S12]. | Une tentative « officielle » donne du poids à la partie. |
| *Slay the Spire*, graines | La graine fixe la carte, les combats, les choix de départ. | Les récompenses dépendent des choix. | Un joueur a cherché une graine impossible parmi plusieurs milliards. Il n'en a prouvé aucune [S9]. | Un jeu à hasard reste presque toujours gagnable. *Bouchon !* peut faire mieux : le prouver. |

### 1.5 Ce que cela veut dire pour *Bouchon !*

*Bouchon !* a déjà ce qui manque à beaucoup de roguelikes :
- un générateur rapide, déterministe, réglable par paramètres ;
- un solveur exact, qui prouve chaque niveau ;
- des joueurs simulés, qui mesurent la difficulté ;
- une défaite expliquée, avec une **frise** qui montre jusqu'où la partie restait gagnable, et « Reprendre là » pour y revenir ;
- un **par** (le plus petit nombre de places occupées en même temps qui suffit pour gagner), calculé par le solveur. La **marge** d'un niveau est le nombre de places ouvertes moins le par.

Il lui manque trois choses : **une conséquence qui dure, des choix entre les niveaux, et des ressources qui comptent.**

Voici la définition que je propose : **une run de *Bouchon !* est une suite de niveaux générés. Une même réserve (patience, bonus, tickets) passe de l'un à l'autre. On choisit sa route et ses outils. La défaite coûte, sans tout effacer.**

### 1.6 Les quatre tensions, tranchées

#### Le hasard : entre les niveaux, jamais dedans

**Ma position.** Le hasard vit entre les niveaux :
- quelles rues on vous propose ;
- quelles reliques sortent au tirage ;
- ce que vend le kiosque ;
- la règle du boss.

Tout cela est du hasard d'entrée : on le voit avant de décider. Une fois choisi, le niveau est visible en entier avant le premier coup. Les garages montrent déjà la couleur de leur prochaine voiture. Je n'ajoute aucune file cachée.

**Ce qu'on perdrait en mettant le hasard dans le niveau** (file cachée, arrivées tirées en cours de partie) :
- la garantie ne voudrait plus rien dire pour le joueur. Un niveau gagnable qu'on ne peut pas lire devient un pari ;
- la défaite expliquée deviendrait injuste : « il fallait savoir ce qui venait » ;
- le par et la 3ᵉ étoile perdraient leur sens ;
- le savoir-faire passerait de la planification à la gestion du risque. C'est un autre jeu ;
- les joueurs simulés voient toute la file : ils ne sauraient plus mesurer la difficulté (`faisabilite.md`, §2c).

**Ce qu'on perd en mettant le hasard entre les niveaux.** Une run peut tomber sur de mauvaises offres. Les parades :
- toujours une option sûre (des tickets) ;
- un tirage en « sac » qui empêche les longues séries sans la relique voulue ;
- deux rues au choix, pas une.

Et la run reste gagnable par un joueur parfait, puisque chaque niveau l'est sans rien en poche.

#### La garantie : ce qu'on prouve, et quand

`faisabilite.md` a mesuré un fait décisif. **Une contrainte passée au générateur ne change presque pas la difficulté** : avec une place ouverte de moins, l'anticipateur (le joueur simulé qui regarde deux coups plus loin) ne perd que 0,06 de taux de victoire en Difficile. Le générateur recale le niveau sur sa **bande visée**, c'est-à-dire le taux de victoire de l'anticipateur qu'il cherche à atteindre. La contrainte change le *genre* du niveau. Pour qu'un niveau soit plus dur, la run doit fixer elle-même la bande visée de l'anticipateur. À l'inverse, une contrainte posée *après* la génération mord fort, mais il faut prouver à nouveau le niveau.

D'où six familles, et une règle par famille.

| Famille | Exemples | Quand on l'applique | Effet sur le solveur | Promesse |
|---|---|---|---|---|
| **Genre du niveau** | règles de quartier, couleurs, garages, groupes, barrières, taille | avant la génération | aucun | gagnable sans rien, avec ce genre |
| **Difficulté** | bande visée plus basse (rue « chargée »), palier | avant la génération | aucun | gagnable sans rien |
| **Morsure après coup** | pari des places, travaux | après la génération | aucun pour les places, si l'on ne descend pas sous le par (le par est une solution connue) ; sinon, une nouvelle preuve | gagnable sans rien, avec la morsure |
| **Marge et gains** | bonus de run, place de dépannage ; reliques de gain, qui ne changent que ce qui rapporte | après la génération | aucun | gagnable sans rien ; la marge est en plus |
| **Verbe nouveau** | banc, marche arrière | pendant la partie | facultatif : la preuve tient, mais l'indice, la frise et les bots doivent l'apprendre ; joué par le solveur : L | gagnable sans rien |
| **Outil obligé** | niveau qui exige + Place | avant la génération | + Place : aucun (c'est un paramètre), mais il faut prouver qu'il est perdu sans elle ; Aimant : L | **gagnable avec ce que tu as en poche** |

**La promesse de la run, en une phrase :** chaque niveau est prouvé gagnable avec son genre, sa difficulté et ses morsures, avec les seules places ouvertes et sans aucun bonus. Seul le « passage obligé » (C18) change la promesse, et il le dit à l'écran.

**Une conséquence utile.** Une défaite ne vient jamais d'un niveau impossible. Elle vient toujours d'un coup du joueur. La frise de la défaite peut le montrer.

#### La difficulté : des ressources rares, oui, mais pas seules

Le joueur trouve le jeu facile et n'a jamais utilisé un bonus. Des ressources rares, qui comptent pour toute la run, changent cela à trois conditions :

1. **Perdre doit coûter.** Aujourd'hui, Recommencer est gratuit. Dans une run, une défaite coûte un point de patience (C10).
2. **La réserve doit mourir avec la run.** Si les bonus restants se gardent, on les garde. S'ils disparaissent à la fin, ou se revendent, les garder a un prix visible (C6, C11).
3. **Les niveaux doivent être plus serrés que ceux de la campagne.** La marge est désormais dans la poche du joueur, pas dans le niveau.

Il faut aussi faire le calcul de la run. Si chaque niveau est gagné avec une probabilité p, et qu'on a droit à 2 échecs sur 9 niveaux (3 points de patience), la run est gagnée environ :
- 46 % du temps si p = 0,75 ;
- 62 % si p = 0,8 ;
- 91 % si p = 0,9 ;
- 98 % si p = 0,95.

Avec une seule vie, il faut p = 0,93 pour gagner une run de 9 niveaux une fois sur deux. `faisabilite.md` montre qu'avec les taux du mode infini, l'anticipateur ne gagne presque jamais une run de 10 niveaux (0,3 % en Difficile, à une vie). Pour que l'anticipateur gagne une run sur deux, la run doit donc viser, par niveau, une bande proche de celle du Normal (0,72 à 0,78).

Mais le joueur humain joue mieux que l'anticipateur. On ne connaît pas son taux par niveau : **il faut le mesurer**. S'il gagne 95 % de ses niveaux, une run à 3 points de patience est presque toujours gagnée. Le levier, alors, ce sont les paliers choisis par le joueur (C19) et le risque choisi (C12, C13).

**Hypothèse de durée, à mesurer.** Je compte 1,5 à 2,5 minutes par niveau, choix compris, et 3 à 4 minutes pour le boss. Rien dans le dépôt ne donne ce chiffre.

#### La coexistence : un mode à part, qui ne touche à rien

- **Campagne.** Elle ne change pas. La run est un mode à part, « Tournée », à côté de la campagne et du mode infini. Il s'ouvre quand les trois bonus sont débloqués (12 victoires). Une mécanique (groupes, barrières) n'apparaît en run que si le joueur l'a déjà rencontrée en campagne ou en mode infini.
- **Mode infini.** Il reste tel quel. La run se sert de son générateur, avec ses propres paramètres et ses propres graines.
- **Étoiles.** Les niveaux d'une run ne donnent pas d'étoiles. Une run finie en donne 1 à 3, versées au porte-monnaie de la Boutique seulement. Elles n'avancent ni l'ouverture de l'Expert ni celle du chapitre 2, comme le prévoit déjà le réglage sur l'excédent de bonus (`selection.md`, réglage 4).
- **Boutique.** Elle ne change pas. Des prouesses de run peuvent ouvrir des cosmétiques. Le kiosque de la run (C6) est autre chose : il vend contre des tickets, qui ne sortent jamais de la run.
- **Bonus.** La réserve de la campagne n'entre pas dans la run. La run a sa propre réserve (C11).
- **Sauvegarde.** Une clé à part, comme le propose `faisabilite.md` (§4). On y garde le niveau en cours lui-même (pas seulement sa graine), les choix proposés et le journal des coups. On écrit après chaque coup : un téléphone peut tuer l'appli sans prévenir.
- **Interruption.** On quitte quand on veut. On reprend au coup près, en rejouant le journal dans le moteur, qui est déterministe.

---

## 2. Les idées

**Comment lire chaque idée.** Une description, puis :
- **Pourquoi** : le principe et la source ;
- **Insertion** : la place dans les règles, l'effet sur le solveur et le générateur, et la promesse de résolubilité ;
- **Coût** : S (quelques jours), M (une à deux semaines), L (plus) ;
- **Risque** : lisibilité, frustration, injustice, hasard, ou durée sur mobile.

Les tailles de `faisabilite.md` (briques B1 à B16) sont reprises quand elles existent.

### Vue d'ensemble

| N° | Idée | Famille | Effet sur le solveur et le générateur | Modélisation | Garantie | Coût | Risque principal |
|---|---|---|---|---|---|---|---|
| C1 | La tournée en trois quartiers | Structure | paramètres par profondeur | simple | conservée | M | durée |
| C2 | Le carrefour | Structure | génération après le choix | simple | conservée | M | lenteur du choix |
| C3 | L'heure de pointe annoncée | Structure | paramètres, niveau relu | simple | conservée | S–M | règle trop dure |
| C4 | Le raccourci | Structure | aucun | simple | conservée | S | deux longueurs à régler |
| C5 | Les tickets | Progression | aucun | simple | conservée | S | jouer pour le compteur |
| C6 | Le kiosque | Progression | aucun | simple | conservée | S–M | un menu de plus |
| C7 | Le tirage à trois, en sac | Progression | aucun | simple | conservée | S | tirages décevants |
| C8 | Les reliques de gain | Progression | aucun | simple | conservée | S–M | gains peu lisibles |
| C9 | Les reliques de marge | Progression | aucun sans coup nouveau ; Voiturier : un coup facultatif dans le moteur ; Banc : indice et frise à étendre | simple ; moyen (Voiturier) ; difficile (Banc) | conservée | S à L | facilité |
| C10 | La patience de la foule | Échec | aucun | simple | conservée | S | perdre une longue run |
| C11 | La réserve de la run | Échec | aucun (le travail est dans l'interface) | simple | conservée | M | thésaurisation |
| C12 | Le pari des places | Risque | aucun jusqu'au par | simple | conservée, avec la morsure | S | pari à marge nulle |
| C13 | Les rues chargées et la dette | Risque | bande visée, niveau relu | simple | conservée | S–M | empilement |
| C14 | La sonde | Risque | un appel à `solve_state` | simple | conservée | S | oracle trop fort |
| C15 | Les règles de quartier | Variété | paramètres | simple | conservée | S | lisibilité |
| C16 | La tournée du jour | Variété | graines par case | simple | conservée | S–M | pas de classement |
| C17 | Les petites annonces | Variété | paramètres | simple | conservée | M | traductions |
| C18 | Le passage obligé | Variété | + Place : preuve d'insolubilité ; Aimant : le solveur doit le jouer | moyen ; difficile (Aimant) | **redéfinie** : avec ta poche | M (L) | moment obscur |
| C19 | Les panneaux d'affluence | Méta | bande et morsures, niveau relu | simple à moyen | conservée | M | empilement |
| C20 | Un catalogue qui s'élargit | Méta | aucun | simple | – | S | déblocages lents |
| C21 | Le relevé de service | Instructif | aucun | simple | – | S–M | un écran de plus |
| C22 | Les techniques nommées | Instructif | comparer le coup au solveur | moyen | – | M | faux positifs |
| C23 | L'auto-école | Instructif | petits niveaux ciblés | moyen | conservée | M | ton scolaire |
| C24 | Les fiches « Pour de vrai » | Instructif | aucun | simple | – | S + textes | lourdeur |

**Modélisation** : simple (rien à changer dans le modèle du solveur, ou un paramètre du générateur), moyen (un calcul ou une preuve de plus), difficile (le solveur doit jouer un coup nouveau). **Garantie** : « conservée » veut dire prouvé gagnable sans rien, comme aujourd'hui ; « redéfinie » veut dire gagnable avec ce que le joueur a en poche.

### 2.1 La structure d'une run

#### C1. La tournée en trois quartiers

**Description.** Une run compte 9 niveaux, répartis en trois quartiers de trois. Le 3ᵉ niveau de chaque quartier est un pic. Le 9ᵉ est l'heure de pointe, un gros pic (C3). Entre deux quartiers, on passe au kiosque (C6). La run se met en pause à tout moment et reprend au coup près.

**Pourquoi.**
- **Les dents de scie existent déjà.** La campagne place un pic tous les 5 niveaux et une respiration après. La run garde ce rythme, en plus court.
- **Le téléphone impose des morceaux courts.** Une salle d'*Archero* dure moins d'une minute, ce qui va bien au mobile [S31]. Un niveau de *Bouchon !* dure sans doute une à trois minutes (hypothèse, à mesurer) : c'est la bonne brique.
- **Neuf niveaux font une run lisible.** Avec 3 points de patience (C10), un taux de 0,8 par niveau donne environ 62 % de runs gagnées (§1.6). C'est un équilibre jouable.
- **Les cycles d'expertise.** James Paul Gee décrit l'apprentissage comme une suite de cycles : on pratique jusqu'à l'automatisme, puis un défi neuf oblige à réapprendre [S38]. Un quartier, c'est un cycle ; le pic, c'est le défi.

**Insertion.**
- **Paramètres.** Chaque profondeur reçoit ses paramètres, tirés de la rampe du mode infini, avec une bande visée fixée par la run (`faisabilite.md`, §2). Le pic de quartier a `tier` 1, l'heure de pointe `tier` 2 (`tier` est le rang de difficulté d'un niveau : 0 ordinaire, 1 pic, 2 gros pic).
- **Solveur.** Rien ne change. Chaque niveau est prouvé comme aujourd'hui.
- **Sauvegarde.** Un état de run sous une clé à part : graine, profondeur, patience, tickets, reliques, réserve, le niveau en cours (`LevelDef`), les choix proposés et le journal des coups (`faisabilite.md`, §4).
- **Promesse.** Gagnable sans rien, niveau par niveau.

**Coût.** M (briques B1, B3, B6, B7, B8).

**Risque.** Durée. Avec mon hypothèse de 1,5 à 2,5 minutes par niveau, la run dure 20 à 25 minutes, menus compris. C'est à mesurer. Si c'est trop long, C4 offre une sortie.

#### C2. Le carrefour

**Description.** Avant chaque niveau, sauf le premier et l'heure de pointe, deux rues s'offrent. Chaque rue est une carte : la taille de la grille, le nombre de couleurs, la part de bus, les icônes des mécaniques, l'allure (fluide, dense ou bouchée, voir C13), et la récompense. On choisit d'un geste. Le niveau est généré ensuite, derrière une courte transition.

**Pourquoi.**
- **Le hasard d'entrée.** Burgun l'oppose au hasard de sortie : il informe la décision au lieu de la trahir [S3].
- **Choisir sa route est une compétence.** Le chemin de *Slay the Spire* ajoute du risque et de la planification [S7]. Les runs gagnées y choisissent des chemins plus incertains [S10].
- **Deux options suffisent.** *Mini Metro* propose, chaque semaine, une amélioration parmi deux [S21]. Deux options gardent le choix rapide sur téléphone.
- **Ce n'est pas une carte de nœuds.** Il n'y a ni graphe à parcourir, ni types de cases fixes. Il y a deux niveaux réels, décrits par leurs paramètres. Le joueur choisit un parking, pas une icône.

**Insertion.**
- **Générateur.** On montre la carte, puis on génère le niveau choisi. `faisabilite.md` déconseille de générer deux candidats d'avance : sur un téléphone d'entrée de gamme, un niveau peut prendre plusieurs dixièmes de seconde, et le navigateur n'a pas de fil d'exécution séparé. Sur Android natif, une miniature réelle pourra venir plus tard, générée sur un fil pendant le niveau précédent.
- **Étiquettes.** Elles se fondent sur les paramètres et la bande visée, jamais sur une mesure fine de l'anticipateur. En mode infini, il n'est mesuré que sur 12 parties ; la mesure est bruitée.
- **Graines.** La graine d'une rue dépend de la case (profondeur, rue), pas du chemin parcouru. Deux joueurs qui prennent la même rue ont le même niveau. C'est la base de C16.
- **Promesse.** Inchangée.

**Coût.** M (écran de choix ; brique B6).

**Risque.** Le choix ralentit la run. Parade : deux cartes, jamais trois, et des icônes plutôt que du texte.

#### C3. L'heure de pointe annoncée

**Description.** Le 9ᵉ niveau a une règle, tirée au début de la run et affichée pendant toute la run. Par exemple : « 4 places ouvertes », « deux couleurs voyagent en groupes », « barrière à 2 départs », « grille 7×9 et trois garages ». Elle n'utilise que des mécaniques que le joueur connaît. On prépare sa run en fonction d'elle : quelles reliques, quelles rues, quelle réserve garder.

**Pourquoi.**
- **La leçon de *FTL*.** Son boss final apportait des choses qu'on ne pouvait pas préparer. Pour *Into the Breach*, l'équipe a voulu une fin qui s'appuie sur des compétences connues [S5].
- **Annoncer donne du sens aux choix d'avant.** Une décision intéressante pèse sur la suite [S11]. Un boss annoncé dès le départ transforme chaque tirage en préparation.

**Insertion.**
- **Générateur.** Un jeu de paramètres d'un gros pic, plus la règle. La règle de design « au plus 2 mécaniques par niveau » reste.
- **Vérifier ce qui est livré.** `faisabilite.md` a vu le générateur perdre un garage en silence quand la grille est pleine (4 à 28 % des cas selon les réglages). On relit donc le niveau. S'il n'a pas la règle annoncée, on le regénère avec la graine suivante. On génère l'heure de pointe pendant le kiosque du 3ᵉ quartier, pour avoir le temps.
- **Promesse.** Gagnable sans rien, avec la règle.

**Coût.** S–M.

**Risque.** Une règle rend inutile une relique qu'on a prise. C'est voulu, mais il faut que la règle soit lisible dès le début : une icône et une ligne.

#### C4. Le raccourci

**Description.** À la fin du 2ᵉ quartier, on choisit : l'heure de pointe tout de suite, ou un quartier de plus. Le raccourci fait une run de 7 niveaux, d'environ 19 minutes au lieu de 24. Le quartier de plus rapporte davantage de tickets et une relique, mais l'heure de pointe sera plus dure.

**Pourquoi.**
- ***Into the Breach* laisse choisir quand attaquer la fin.** Pour Justin Ma, ce choix dépend de la situation du moment [S5]. C'est une décision intéressante.
- **Le contexte du joueur compte.** Sur téléphone, on ne sait pas toujours combien de temps on a. Le raccourci évite d'abandonner une run.

**Insertion.** Rien dans le solveur. Les paramètres de l'heure de pointe dépendent du nombre de quartiers joués. Dans la tournée du jour (C16), la longueur est fixe, pour que les scores se comparent.

**Coût.** S.

**Risque.** Il faut régler deux longueurs de run. Si le raccourci est toujours le bon choix, c'est un choix évident : à vérifier par simulation.

### 2.2 La progression dans la run

#### C5. Les tickets

**Description.** Chaque niveau gagné rapporte des tickets. Une base, plus des primes lisibles. Par exemple :
- 3 tickets de base ;
- +2 si l'occupation n'a jamais dépassé le par ;
- +1 sans aucune annulation ;
- +3 par place pariée (C12).

Les tickets ne servent qu'au kiosque (C6). Ils ne sortent jamais de la run. Les chiffres sont à régler par simulation.

**Pourquoi.**
- **Une mesure commune.** Une monnaie permet de comparer une relique, un bonus et un point de patience. C'est ce qui rend les compromis possibles [S11].
- **Le savoir-faire de la 3ᵉ étoile sert enfin.** Tenir le par, aujourd'hui, ne rapporte qu'une étoile, une fois. Dans une run, cela paie à chaque niveau.
- **Pourquoi pas d'intérêts.** Dans *Balatro*, l'argent gardé rapporte des intérêts. Cela crée une tension entre épargner et dépenser. Ici, le joueur thésaurise déjà ses bonus. On veut qu'il dépense : pas d'intérêts.

**Insertion.** Les primes se calculent avec ce que le jeu mesure déjà : l'occupation coup par coup (comme pour la 3ᵉ étoile), les annulations, les départs en cascade (les coups de klaxon en cascade existent). Rien dans le solveur.

**Coût.** S.

**Risque.** Le joueur joue pour le compteur plutôt que pour le puzzle. Parade : trois primes au plus, toujours les mêmes, affichées à la fin du niveau.

#### C6. Le kiosque

**Description.** Entre deux quartiers, un kiosque vend :
- des bonus (Annuler, + Place, Aimant) ;
- une relique, parmi deux ;
- un point de patience ;
- une sonde (C14).

On peut aussi y revendre un bonus qu'on n'a pas utilisé, pour quelques tickets. Le stock vient de la graine. Cinq articles au plus.

**Pourquoi.**
- **La rareté crée le drame.** Les auteurs de *Let's! Revolution!* ont déplacé leur boutique de soins entre les niveaux, au lieu de la laisser ouverte en permanence. Le jeu y a gagné en tension [S20].
- **La revente rend visible le prix de la thésaurisation.** Un bonus gardé « au cas où » est un bonus qui ne rapporte rien. La revente le chiffre.

**Insertion.** Rien dans le solveur. Le kiosque n'est pas la Boutique : il vend contre des tickets, et la Boutique contre des étoiles. `faisabilite.md` note que l'écran de la Boutique se réutilise, à condition de lui passer le porte-monnaie à lire.

**Coût.** S–M.

**Risque.** Un menu de plus sur un petit écran. Parade : cinq articles, une seule rangée de prix.

#### C7. Le tirage à trois, en sac

**Description.** Après chaque niveau gagné, on choisit une récompense parmi trois : une relique, un bonus, ou des tickets. Les reliques sortent d'un **sac** : chacune sort une fois avant qu'une autre ne ressorte, et celles qu'on a déjà ne reviennent pas.

**Pourquoi.**
- **Le choix donne du contrôle.** Dans *Archero*, on choisit une capacité parmi trois. Elles ne peuvent pas toutes être bonnes, et c'est ce qui rend plaisante celle qu'on espérait [S31].
- **Le sac limite les séries malchanceuses.** Les *Tetris* récents tirent leurs pièces par sacs de sept. Il ne peut alors jamais y avoir plus de 12 pièces entre deux barres [S32]. Le hasard reste, sans les longues sécheresses.
- **Toujours une option sûre.** Les tickets valent toujours quelque chose. Il n'y a donc pas de tirage mort.

**Insertion.** Rien dans le solveur. Le tirage dépend de la graine et de la profondeur. Pour retirer les reliques déjà possédées sans casser le déterminisme, on parcourt le sac dans un ordre fixe et on saute ce qu'on a.

**Coût.** S.

**Risque.** Des tirages décevants. Parade : l'option tickets, et un sac assez petit pour que chaque relique revienne vite.

#### C8. Les reliques de gain

**Description.** Ces reliques changent ce qui rapporte, pas ce qui est possible. Exemples :
- **Covoiturage** : +1 ticket par départ en cascade ;
- **Rotation** : +1 ticket par véhicule reparti au plus 2 coups après s'être garé ;
- **Gros porteurs** : un bus parti plein rapporte 2 tickets ;
- **Sobriété** : la prime du par passe de 2 à 4 ;
- **Funambule** : +1 ticket par coup joué avec une seule place libre, si la partie continue.

Elles forment des **synergies** avec les rues : avec « Gros porteurs », on choisit au carrefour la rue riche en bus.

**Pourquoi.**
- **La profondeur sans toucher aux règles.** Une relique de gain ne change pas ce qu'on peut faire. Elle change ce qu'on cherche à bien faire. Le puzzle devient à plusieurs objectifs : finir, et finir *d'une certaine façon*.
- **Les combinaisons font la rejouabilité.** C'est le moteur des jeux de « deckbuilding », où l'on construit son paquet de cartes pendant la partie. Ici, la combinaison se fait entre une relique, une rue et une règle de quartier (C15).
- **Elles enseignent.** « Rotation » récompense un temps d'attente court. C'est la loi de Little en acte (§4.3).

**Insertion.** Le solveur et le générateur ne voient rien. Les gains se calculent sur l'historique des coups. Une relique de gain ne doit jamais viser moins que le par : en mode infini, le par est une borne haute atteignable, mais rien ne garantit mieux.

**Coût.** S–M (chaque relique est petite ; l'affichage des gains demande du soin).

**Risque.** Un compteur qui saute sans qu'on sache pourquoi. Parade : une petite étiquette « +1 Covoiturage » au moment du gain. Justin Ma préfère montrer par l'animation plutôt que par le texte [S26].

#### C9. Les reliques de marge

**Description.** Ces reliques ajoutent une possibilité sans en retirer aucune. Deux familles :
- **sans coup nouveau**, appliquées après la génération ou aux règles de la run :
  - **Place de dépannage** : une place cadenassée devient ouverte, pour tout un quartier ;
  - **Annulation offerte** : la première annulation de chaque niveau est gratuite ;
  - **Deuxième souffle** : une défaite ne coûte pas de patience, une fois par quartier.
- **des verbes nouveaux, déjà prévus** :
  - **Banc** : asseoir la personne de tête, ce qui fait de la file un choix ;
  - **Voiturier** : la marche arrière, qui renvoie au parking un véhicule garé vide.

**Pourquoi.**
- **La monotonie protège la preuve.** Une relique qui ne fait qu'ajouter un coup facultatif ne peut pas rendre un niveau impossible. Un niveau gagnable sans elle reste gagnable avec elle.
- **Les verbes prévus trouvent leur place.** En relique rare, le banc ou la marche arrière n'ont pas besoin d'être équilibrés comme une règle permanente. On les découvre comme un cadeau.
- **Mesurer avant de doser.** `faisabilite.md` a mesuré « +1 place ouverte » : l'anticipateur passe de 0,59 à 0,81 en Difficile, et de 0,34 à 0,71 en Expert. Sur une run de 10 niveaux à 2 échecs permis, sa réussite passe de 4 % à 48 % en Difficile. C'est énorme : la Place de dépannage doit être rare, chère, ou limitée à un quartier.

**Insertion.**
- **Après génération.** Le niveau est prouvé avec ses places de base, puis la place s'ouvre. Rien dans le solveur. L'indice et la frise restent justes, car le modèle connaît déjà les places ouvertes en cours de partie.
- **Verbes nouveaux.** La preuve « sans rien » tient par monotonie. Mais l'indice, la frise et « Reprendre là » partent de l'état courant :
  - **Voiturier** : un véhicule renvoyé redevient un véhicule du parking. Le modèle sait le représenter. M (`faisabilite.md`, §2c).
  - **Banc** : une personne assise n'existe pas dans le modèle. L'indice et la frise se tromperaient. M–L tant que le solveur ne la joue pas, L s'il doit la jouer.

**Coût.** S pour la première famille ; M pour le Voiturier ; M–L pour le Banc.

**Risque.** Le jeu redevient facile si les reliques de marge s'accumulent. Parade : une seule relique de marge active à la fois, ou des prix qui montent.

### 2.3 L'échec et le risque

#### C10. La patience de la foule

**Description.** La run a 3 points de patience, montrés par trois klaxons. Une défaite en coûte un. On reprend alors au dernier état gagnable, grâce à la frise qui existe déjà. Abandonner un niveau coûte aussi un point. À zéro, la run s'arrête. Le kiosque peut rendre un point.

**Pourquoi.**
- **Trois erreurs, c'est un format éprouvé.** *Puzzle Rush* arrête la série au troisième problème raté [S24].
- **Une seule jauge, basse.** Dans *Into the Breach*, le réseau électrique des villes sert de barre de vie à toute la run. Il compte 7 points au plus, et chaque point pèse [S4].
- **La persistance des conséquences.** C'est le cœur du roguelike pour les auteurs de *Rogue* [S2].
- **Ne pas décourager.** Kasavin a voulu que la mort ne soit pas démoralisante [S29]. « Reprendre là » garde le travail fait : on perd un point, pas le niveau.

**Insertion.**
- **Solveur.** Rien de nouveau : la frise utilise déjà `solve_state`.
- **Aides.** Dans une run, Recommencer et l'abandon coûtent un point, sinon on contournerait la sanction (`faisabilite.md`, §6). L'indice automatique après plusieurs échecs disparaît ; il devient la sonde (C14).
- **Sauvegarde.** Le point perdu s'écrit au moment où la défaite est constatée, pas quand on touche un bouton. Sinon, tuer l'appli sur l'écran de défaite l'annulerait (`faisabilite.md`, §4).
- **Promesse.** Inchangée. Comme chaque niveau est gagnable sans rien, un joueur parfait ne perd jamais de patience.

**Coût.** S.

**Risque.** Perdre une run de 20 minutes au 8ᵉ niveau. Parades : un point rendu au kiosque, un bilan qui montre le chemin parcouru (C21), et le raccourci (C4).

#### C11. La réserve de la run

**Description.** La run a sa propre réserve de bonus. On part avec, par exemple, 2 Annuler, 1 + Place et 1 Aimant. La réserve de la campagne n'y entre pas. À la fin, ce qui reste ne passe pas à la run suivante. Annuler n'est plus gratuit : chaque annulation prend une charge.

**Pourquoi.**
- **Le joueur n'a jamais eu besoin d'un bonus.** Ses niveaux étaient gagnables sans eux, et perdre ne coûtait rien. Dans une run, les deux changent : une défaite coûte de la patience, et la réserve est commune à 9 niveaux.
- **Ce qui ne se garde pas se dépense.** La recherche précédente notait déjà que l'aversion à la perte fait garder les consommables jusqu'à la fin du jeu. Une réserve qui meurt avec la run n'a plus de valeur d'épargne : il n'y a plus de « fin du jeu » pour laquelle la garder.
- ***Into the Breach* et son unique retour en arrière.** Une annulation forte et rare rend chaque usage réfléchi [S6].
- **La série « Service de 5 », déjà prévue,** repose sur la même idée : une réserve fixe pour plusieurs niveaux.

**Insertion.** Rien dans le solveur : les bonus laissent un état que le modèle représente déjà (`faisabilite.md`, §2b). Le gros du travail est dans l'interface : `play.rs` lit la réserve globale à 13 endroits. Le bouton de secours après défaite puise dans la réserve de la run.

**Coût.** M (brique B5).

**Risque.** La thésaurisation persiste si les niveaux sont trop faciles. Parades : des niveaux plus serrés (§1.6), les paliers (C19), et un compteur local d'usage des bonus pour vérifier.

#### C12. Le pari des places

**Description.** Avant un niveau, on peut fermer 1 ou 2 places ouvertes, pour ce niveau seulement. Chaque place pariée rapporte 3 tickets si l'on gagne. Le jeu affiche la **marge** : les places ouvertes moins le par. Il ne propose jamais de descendre sous le par.

**Pourquoi.**
- **Le risque choisi.** Le joueur fort se met lui-même en difficulté, contre récompense. Dans *868-HACK*, on arbitre déjà entre ramasser des ressources et viser des points à haut risque [S16].
- **Une morsure réelle.** `faisabilite.md` a fermé une place *après* la génération : en Difficile, l'anticipateur tombe de 0,53 à 0,21 sur les niveaux restés gagnables. Contrairement à une contrainte passée au générateur, celle-ci change vraiment la difficulté.
- **Le par devient un outil.** Il sert à dire jusqu'où on peut parier.

**Insertion.**
- **Solveur.** Rien. Le par est le pic d'une solution connue : avec autant de places que le par, le niveau est gagnable. En mode infini, le par est une borne haute, calculée avec 6 000 nœuds ; il est donc toujours atteignable. Fermer des places jusqu'au par ne demande aucune nouvelle preuve.
- **Avec + Place.** Ouvrir une place pendant un pari annule la prime du pari. On reste libre de se sauver.
- **Promesse.** Gagnable sans rien, avec la morsure choisie.

**Coût.** S.

**Risque.** Un pari jusqu'au par laisse une marge nulle : le niveau devient très dur. Parade : un avertissement « pari tendu ». Avec 4 places ouvertes, comme en Expert, le par vaut souvent 4 : aucun pari n'est possible, et c'est très bien.

#### C13. Les rues chargées et la dette

**Description.** Chaque rue du carrefour a une **allure** : fluide, dense ou bouchée. Plus elle est chargée, plus elle rapporte. Une variante, **la dette** : une relique tout de suite, contre deux rues bouchées à la suite.

**Pourquoi.**
- **C'est la bande visée qui fait la difficulté.** `faisabilite.md` l'a mesuré : une contrainte de forme change peu la difficulté, parce que le générateur recale le niveau. L'allure doit donc régler la bande visée de l'anticipateur. On peut y ajouter une contrainte de forme pour la couleur (une couleur groupée de plus), mais ce n'est pas elle qui pèse.
- **Le risque se voit avant d'être pris.** C'est du hasard d'entrée [S3].
- **Un arbitrage de temps.** Une dette se rembourse plus tard. C'est un compromis entre le court et le long terme, l'un des critères de Meier [S11].

**Insertion.**
- **Générateur.** L'allure fixe la bande visée (par exemple 0,85 / 0,75 / 0,65, à régler). `faisabilite.md` montre que le générateur suit une bande imposée à peu près : 0,77 obtenu pour une bande de 0,75 à 0,85, et un niveau sur deux tombe à ± 0,05. L'étiquette reste donc qualitative.
- **Empilement.** Une rue bouchée, plus un pari, plus un palier : les contraintes s'additionnent. Le générateur pourrait alors assouplir ses paramètres, voire rendre son niveau de secours trivial. `faisabilite.md` n'a vu aucun niveau de secours sur 3 000 générations, mais il faut quand même relire le niveau livré, et refuser ou regénérer s'il n'a pas ce qui était annoncé.
- **Promesse.** Gagnable sans rien.

**Coût.** S–M.

**Risque.** Un sentiment d'injustice si une rue « dense » paraît plus dure qu'une rue « bouchée ». C'est le bruit du réglage. Parade : trois allures seulement, bien espacées.

#### C14. La sonde

**Description.** Un objet rare, en vente au kiosque, qui interroge le solveur : « Cet état est-il encore gagnable ? » La réponse est verte ou rouge. Une variante, **le plan du témoin**, montre le prochain coup d'une solution, comme l'indice d'aujourd'hui.

**Pourquoi.**
- **Le solveur devient un objet de jeu.** Peu de jeux ont un solveur exact. *Bouchon !* peut en faire une ressource.
- **L'information a un prix.** La sélection précédente a écarté un liseré permanent qui signalerait les impasses : trop fort. Rare et payante, la même information devient une décision : quand le doute vaut-il une sonde ?

**Insertion.** `solve_state` avec un budget proche de celui de la frise (50 000 nœuds). Si le budget s'épuise, la réponse est « incertain ». Sa fréquence en cours de partie est à mesurer. Le plan du témoin reprend l'indice existant. Rien ne change dans la preuve.

**Coût.** S.

**Risque.** Le jeu devient trivial si les sondes abondent. Parade : une sonde au plus par kiosque, à un prix élevé.

### 2.4 La variété

#### C15. Les règles de quartier

**Description.** Chaque quartier a un caractère, annoncé à son entrée par une icône et une ligne. Six quartiers, trois par run :
- **Écoles** : beaucoup de bus ;
- **Vieille ville** : grilles étroites, en 5×9 ;
- **Zone d'activités** : deux garages ;
- **Gare** : une couleur voyage en groupes ;
- **Marché** : sept couleurs, peu de véhicules longs ;
- **Stade** : une barrière.

**Pourquoi.**
- **Des manches à contrainte.** Dans *Word Play*, des manches spéciales imposent une règle lisible, comme un mot de six lettres [S14].
- **La variété est gratuite.** `faisabilite.md` montre que le générateur recale la difficulté quand on change le genre. On peut donc varier sans dérégler la run. C'est rare et précieux.
- **Elles nourrissent les synergies.** Le quartier des écoles rend « Gros porteurs » (C8) intéressant.

**Insertion.** Des jeux de paramètres (part de bus, taille, garages, groupes, barrières). La règle « au plus 2 mécaniques par niveau, garages compris » reste. Rien dans le solveur. Promesse inchangée.

**Coût.** S.

**Risque.** Trop de règles à lire. Parade : une icône, une ligne, jamais plus d'une règle par quartier.

#### C16. La tournée du jour

**Description.** Une graine tirée de la date donne à tous la même tournée : mêmes rues, mêmes tirages, même kiosque, même heure de pointe. On la joue une fois « pour de vrai ». On peut ensuite la rejouer en entraînement. On partage un résumé qui ne dévoile rien : le score, la patience restante, une case par niveau.

**Pourquoi.**
- **Une tentative officielle donne du poids.** Dans le défi du jour de *Spelunky*, on n'a qu'un essai, sur le même niveau que tout le monde. Mike Rose finit par traiter le reste du jeu comme un entraînement [S12].
- **Un petit jeu se joue longtemps par petites doses.** Zach Gage note qu'un jeu amusant pendant une dizaine d'heures peut tenir une année en puzzles quotidiens [S33]. Il dit avoir passé sa carrière à inventer des structures autour de petits jeux [S34].
- **Le déterminisme est déjà prouvé.** La même graine donne le même niveau en natif et dans le navigateur (`faisabilite.md`, §4).

**Insertion.**
- **Graines.** Le niveau d'une rue dépend de la case (graine du jour, profondeur, rue), et ses paramètres de la carte de la rue. Les reliques de marge s'appliquent après la génération. Deux joueurs qui prennent la même rue ont donc le même niveau, quelles que soient leurs reliques.
- **Sans panneaux, sans dette, sans annonces qui changent une rue.** La dette (C13), certaines petites annonces (C17) et les panneaux (C19) modifient les rues suivantes selon les choix du joueur. La tournée du jour s'en passe, pour que la même rue donne bien le même niveau à tous.
- **Des tirages fixes.** Le tirage d'une profondeur est le même pour tous. Une relique déjà possédée s'y change en tickets, au lieu d'être sautée comme en run libre (C7).
- **Version.** Le code partagé inclut la version du générateur : une mise à jour change les niveaux.
- **Sans compte.** Pas de classement en ligne. Le record est local, et la comparaison passe par le code partagé, comme le défi du jour déjà prévu.

**Coût.** S–M (brique B14).

**Risque.** Sans classement, l'émulation est plus faible. Et un seul essai frustre si l'on est interrompu. Parade : la reprise au coup près, et l'entraînement illimité.

#### C17. Les petites annonces

**Description.** Parfois, entre deux niveaux, une annonce propose un échange. Tout est écrit d'avance, sans dé :
- « Un car de touristes : la prochaine rue aura un bus de plus. +4 tickets. »
- « Dépanneuse : la dette est effacée. −1 patience. »
- « Parking gratuit ce soir : un Annuler contre ta prochaine prime de par. »

**Pourquoi.** Des compromis lisibles, qui demandent de juger sa run [S11]. Aucun hasard de sortie : on sait ce qu'on achète [S3].

**Insertion.** Des paramètres de la rue suivante, ou des échanges de ressources. Rien dans le solveur.

**Coût.** M, à cause des textes : chaque annonce existe en six langues, dont l'irlandais et le valencien. `faisabilite.md` estime déjà 30 à 60 nouvelles clés de texte pour une run sans annonces.

**Risque.** Le coût de traduction, et des annonces qu'on finit par connaître par cœur. Parade : dix annonces au plus, des phrases courtes, des icônes.

#### C18. Le passage obligé

**Description.** Une rue rare n'est gagnable qu'avec un bonus précis, que le joueur a en poche. Elle n'est proposée que s'il l'a. Elle le dit : « Il te faudra ta + Place. » Elle rapporte une relique. Première version : + Place seulement.

**Pourquoi.**
- **Les niveaux à outils, déjà prévus.** Le bonus devient un outil qu'on garde pour un usage précis. La recherche précédente proposait déjà une « leçon de bonus par nécessité ».
- **Une décision qui dure.** Garder sa + Place pour le passage obligé, ou s'en servir avant : c'est un vrai arbitrage.

**Insertion.**
- **+ Place.** C'est un paramètre : on génère avec une place ouverte de plus. Il faut ensuite prouver que le niveau est **perdu** sans elle. `faisabilite.md` signale que 4 niveaux sur 80 restent « inconnus » à 200 000 nœuds : on les rejette.
- **Aimant.** Le solveur devrait jouer l'Aimant : coups typés, `replay`, bots. C'est L.
- **Annuler ne peut pas servir d'outil.** Il ne rend jamais gagnable un niveau perdu.
- **Promesse redéfinie** : « gagnable avec ce que tu as en poche ». C'est le seul endroit où elle change.

**Coût.** M pour + Place ; L pour l'Aimant.

**Risque.** Le moment obscur : on ne voit pas qu'il faut le bonus. Parade : l'annonce explicite, et un bandeau au premier passage obligé.

### 2.5 La méta-progression

#### C19. Les panneaux d'affluence

**Description.** Avant une run, on pose des panneaux qui la durcissent. Chacun a une valeur. Leur somme donne l'**affluence** de la run :
- **Travaux** (3) : sur chaque niveau, une place fermée après la génération, si la marge le permet ;
- **Embouteillage** (2) : toutes les rues prennent une allure de plus ;
- **Patience courte** (2) : 2 points au lieu de 3 ;
- **Kiosque cher** (1) : chaque article coûte 2 tickets de plus ;
- **Correspondances** (1) : une couleur groupée de plus partout.

Le record se garde par affluence. Gagner à une affluence donnée débloque de nouveaux panneaux.

**Pourquoi.**
- **La difficulté à la carte.** Dans *Hades*, le joueur ajoute lui-même des contraintes après sa première victoire, et monter la difficulté donne des récompenses rares [S30]. Kasavin sépare la difficulté de ce qui rend le jeu rejouable [S28].
- **Le levier direct pour un joueur qui trouve le jeu facile.** Il choisit lui-même où il souffre.
- **Pas une échelle numérotée copiée.** Les panneaux sont les contraintes propres à *Bouchon !* : places, file, patience, kiosque. Le joueur compose, il ne monte pas une échelle fixe.

**Insertion.**
- **Travaux.** Une morsure après génération, comme le pari (C12). Elle ne descend jamais sous le par. Si le par vaut déjà le nombre de places, le niveau est regénéré avec une bande plus basse.
- **Embouteillage.** La bande visée descend.
- **Correspondances.** Un changement de genre : le générateur recale la difficulté. C'est pour cela qu'il ne vaut qu'un point.
- **Empilement.** Il faut relire chaque niveau livré, comme pour C13.
- **Promesse.** Gagnable sans rien, avec les panneaux.

**Coût.** M.

**Risque.** Des combinaisons de panneaux impossibles à équilibrer. Parade : commencer avec ces cinq panneaux, plafonner l'affluence, et simuler les combinaisons avec les bots (brique B10).

#### C20. Un catalogue qui s'élargit, pas une puissance qui grandit

**Description.** Ce qui reste d'une run à l'autre :
- de nouvelles reliques, règles de quartier, annonces et panneaux entrent dans le catalogue, au fil des prouesses ;
- 1 à 3 étoiles par run finie, versées au porte-monnaie de la Boutique ;
- des records par affluence ;
- des cosmétiques ouverts par des prouesses de run.

Rien ne rend le joueur plus fort de façon permanente.

**Pourquoi.**
- **La variété plutôt que la puissance.** Quand la progression permanente remplace l'adresse, la victoire perd son sens. C'est la critique la plus fréquente de la méta-progression.
- **Le savoir est la vraie progression.** Le joueur progresse parce qu'il comprend mieux. C'est l'argument de Brendon Bigley pour voir un roguelike dans *Good Sudoku* [S35].
- **La Boutique existante garde son rôle.** Les étoiles de run s'y dépensent, comme les autres.

**Insertion.** Des drapeaux de déblocage dans l'état de méta. Les étoiles vont au porte-monnaie seulement, pas au total qui ouvre l'Expert et le chapitre 2. Les prouesses de run se branchent sur le système de prouesses des cosmétiques (`faisabilite.md`, §6). Rien dans le solveur.

**Coût.** S (brique B13).

**Risque.** Des déblocages trop lents, qui découragent. Parade : les premiers dès la 2ᵉ ou la 3ᵉ run.

### 2.6 L'axe instructif

Ces quatre idées sont détaillées au §4. Je n'en donne ici que la fiche.

#### C21. Le relevé de service

**Description.** Après chaque niveau, un écran de quelques secondes montre la courbe des places occupées, coup par coup, avec la ligne du par. Une phrase la résume : « En moyenne, 2,4 véhicules attendaient. Chacun est resté garé 2,4 coups. » En fin de run, le relevé réunit les 9 courbes et marque les points de patience perdus.

**Pourquoi.**
- **Le bilan après coup fait apprendre.** La méta-analyse de Wouters et ses collègues montre que les jeux sérieux font mieux apprendre quand ils sont combinés à d'autres formes d'enseignement, et répartis sur plusieurs séances [S39].
- **La loi de Little, rendue visible.** Elle dit que le nombre moyen d'éléments dans un système vaut leur débit d'arrivée multiplié par leur temps moyen de séjour [S46]. Dans *Bouchon !*, chaque coup gare au plus un véhicule. Le nombre moyen de véhicules garés vaut donc, à peu près, leur temps moyen de séjour, compté en coups.
- **Un retour clair.** Meier insiste : ne jamais passer à autre chose sans montrer ce qu'une décision a produit [S11].

**Insertion.** L'occupation coup par coup est déjà mesurée pour la 3ᵉ étoile. Rien dans le solveur.

**Coût.** S–M.

**Risque.** Un écran de plus entre deux niveaux. Parade : il disparaît d'un toucher, et on peut le désactiver.

#### C22. Les techniques nommées

**Description.** Le jeu reconnaît quelques gestes experts et leur donne un nom, la première fois qu'on les réussit :
- **Déterrer** : garer un bloqueur pour libérer la couleur de tête ;
- **Le plus grand d'abord** : garer la camionnette avant la voiture, pour que les groupes de 3 tombent juste ;
- **Ouvrir la barrière** : servir la couleur d'une barrière pour libérer une voie ;
- **Garder une place** : traverser un pic sans jamais remplir toutes les places.

Chaque nom entre dans un **carnet**, avec un petit schéma animé. Une technique nouvelle rapporte des tickets.

**Pourquoi.**
- ***Good Sudoku* nomme ses techniques.** Ses indices montrent la stratégie derrière le chiffre, et ses guides apprennent à la reconnaître [S35, S36].
- **Gee : les compétences comme stratégies.** On apprend mieux un geste quand on le voit comme un moyen d'atteindre un but qui compte [S38].
- **Montrer plutôt que dire.** Les infobulles animées d'*Into the Breach* expliquent mieux qu'un texte [S26].

**Insertion.** Le générateur sait déjà repérer les pièges de remplissage (`gen::fill_traps`) et les leurres de barrière (`gen::barred_decoys`). Il faut en plus comparer le coup du joueur à ce que voit le solveur dans le même état. Rien ne change dans la preuve.

**Coût.** M.

**Risque.** Nommer un geste fait par hasard. Parade : ne nommer que des cas nets, où l'autre coup menait à une impasse prouvée.

#### C23. L'auto-école

**Description.** Une fois par run, une rue « auto-école » propose un tout petit niveau, en 4×5, qui isole une technique. On peut y échouer sans perdre de patience. Après l'essai, une carte explique le principe en deux phrases. Puis une variante plus serrée le met à l'épreuve. La réussir rapporte une relique.

**Pourquoi.**
- **Des énigmes qui servent de tutoriels avancés.** C'est le rôle des puzzles de *Desktop Dungeons* : petits, sans hasard, ils ouvrent les yeux sur de nouvelles façons de jouer [S19].
- **L'échec productif.** Chercher d'abord, puis recevoir l'explication, fait mieux apprendre que l'inverse. C'est la conclusion d'une méta-analyse de 53 études [S42].
- **Les aquariums de Gee.** Un « aquarium » est un système simplifié, qui ne garde que quelques variables, pour que le débutant en voie les liens [S38].

**Insertion.** Le générateur sait produire de petits niveaux qui exigent un piège ou un leurre. Les niveaux faits main 41 et 46 en donnent le modèle. Promesse inchangée.

**Coût.** M.

**Risque.** Un ton de leçon. Parade : la rue est facultative, rapporte bien, et dure une minute.

#### C24. Les fiches « Pour de vrai »

**Description.** En fin de run, une fiche courte relie ce qu'on vient de vivre à une notion réelle, avec sa source. Une fiche par run, choisie selon ce qui s'est passé. Par exemple, après une run où les places ont souvent été pleines : la fiche sur la marge d'un tampon. Elle se ferme d'un toucher.

**Pourquoi.**
- **Le transfert lointain ne vient pas tout seul.** Une grande méta-analyse ne trouve aucun effet des jeux vidéo sur les capacités cognitives générales [S40]. Il ne faut donc pas espérer que le joueur devienne meilleur en logistique en jouant. Il faut nommer le lien.
- **Expliquer après avoir joué.** C'est la seconde moitié de l'échec productif : l'explication qui assemble le savoir [S42].

**Insertion.** Rien dans le solveur. Le choix de la fiche se fait sur le relevé (C21).

**Coût.** S en code, plus les textes en six langues.

**Risque.** La lourdeur. Parade : trois phrases, aucune question, aucun quiz.

---

## 3. Deux concepts de run

Les durées supposent 1,5 à 2,5 minutes par niveau ordinaire. C'est une hypothèse, à mesurer sur le téléphone du joueur.

### 3.1 « Heure de pointe » : la run complète

**L'idée.** On est régulateur d'un soir dans trois quartiers d'une ville. La foule a une patience limitée. À la fin, l'heure de pointe, annoncée dès le départ, met à l'épreuve tout ce qu'on a construit.

**Ce qu'elle assemble.** C1 à C8, C10 à C15, C17, C21 à C24, et une première relique de marge (C9).

**Au départ.**
- Patience : 3.
- Réserve : 2 Annuler, 1 + Place, 1 Aimant.
- Tickets : 0.
- Quartiers tirés : Écoles, Gare, Zone d'activités.
- Heure de pointe annoncée : « 4 places ouvertes, une couleur en groupes ».

**Minute par minute** (un exemple de run).

| Temps | Écran | Ce qu'on fait | La décision |
|---|---|---|---|
| 0:00–0:40 | Accueil | On lit la règle de l'heure de pointe. On choisit une relique de départ parmi deux : Covoiturage ou Annulation offerte. On prend Annulation offerte. | Viser les gains, ou la sécurité ? |
| 0:40–2:10 | Niveau 1, Écoles, fluide | Une grille 5×6, 4 couleurs, deux bus. Pas de carrefour au premier niveau, pour démarrer vite. La marge vaut 2 : on parie une place. On gagne au par. | Parier une place ? |
| 2:10–2:30 | Relevé, tirage, carrefour | La courbe reste sous le par : 3 + 2 + 1 + 3 = 9 tickets. Au tirage : Gros porteurs, un Annuler, ou 5 tickets. Puis deux rues : une fluide en 6×7, une dense riche en bus. | Gros porteurs, puis la rue dense : une synergie avec le quartier des écoles. |
| 2:30–4:30 | Niveau 2, dense | Un faux pas à 4 places sur 5. On annule : la première annulation du niveau est gratuite, grâce à la relique de départ. On gagne, sans tenir le par. | Annuler tout de suite, ou chercher une issue ? |
| 4:30–4:50 | Relevé, tirage, carrefour | On prend 5 tickets au tirage. | |
| 4:50–7:20 | Niveau 3, pic du quartier | Bouchon : −1 patience. La frise montre que la partie était encore gagnable trois coups plus tôt. On reprend là, et on gagne. | Où ai-je raté ? La frise le montre. |
| 7:20–8:10 | Kiosque | Environ 20 tickets. On rachète un point de patience. On revend un Annuler de la réserve : la relique de départ en offre déjà un par niveau. | Patience, ou relique ? |
| 8:10–10:10 | Niveau 4, Gare | Une couleur en groupes. On gare la camionnette avant la voiture : le jeu nomme **« Le plus grand d'abord »** et l'ajoute au carnet. | |
| 10:10–10:30 | Carrefour | L'une des rues est l'auto-école. | La prendre ? Elle rapporte une relique. |
| 10:30–11:30 | Niveau 5, auto-école | Une grille 4×5 et un piège de remplissage. Premier essai raté, sans perte de patience. La carte explique le siège perdu en deux phrases. La variante est réussie : relique **Rotation**. | |
| 11:30–11:50 | Carrefour | Une rue propose une dette : une relique tout de suite, contre deux rues bouchées. On refuse. | La dette vaut-elle le risque ? |
| 11:50–14:20 | Niveau 6, pic | Bouchon à deux coups de la fin : −1 patience, puis reprise. | |
| 14:20–14:40 | Le raccourci | Il reste 2 points de patience, un Annuler, une + Place et l'Aimant. | L'heure de pointe tout de suite, ou un quartier de plus ? On continue. |
| 14:40–15:30 | Kiosque | Une sonde, chère. On l'achète pour le pic du quartier suivant. | |
| 15:30–17:30 | Niveau 7, Zone d'activités | Deux garages. On joue sans annuler. | |
| 17:30–17:50 | Petite annonce, carrefour | « Un car de touristes : un bus de plus, +4 tickets. » Avec Gros porteurs, on accepte. | |
| 17:50–20:20 | Niveau 8, pic | Un doute à mi-partie. La sonde répond « vert ». On continue sans annuler. | Sonder maintenant, ou plus tard ? |
| 20:20–20:40 | Avant l'heure de pointe | On revoit la règle et la réserve : 1 Annuler, 1 + Place, 1 Aimant. | Quel bonus garder pour quel moment ? |
| 20:40–23:40 | Heure de pointe | 4 places, une couleur en groupes, une grille 7×9. L'Aimant sauve la partie au moment où trois groupes attendent. | |
| 23:40–24:30 | Bilan | Neuf courbes et deux points de patience perdus. Score : tickets, plus patience et bonus restants. 2 étoiles pour la Boutique. Une relique entre au catalogue. La fiche du soir porte sur la marge d'un tampon : les places ont été pleines quatre fois. | |

**Avec le raccourci,** pris à 14:20, on passe au kiosque puis à l'heure de pointe. La run dure alors environ 19 minutes.

**Ce que le joueur a fait de ses bonus.** Il a annulé une fois, grâce à sa relique. Il a revendu un Annuler. Il a acheté et utilisé une sonde. Il a gardé l'Aimant pour l'heure de pointe, et la + Place jusqu'au bout, en assurance. C'est exactement le comportement qui manque aujourd'hui : chaque bonus a été une décision.

### 3.2 « Le Service du jour » : court, partagé, instructif

**L'idée.** Cinq niveaux, une graine tirée de la date, la même pour tout le monde. Une réserve fixe, sans kiosque ni relique. Chaque niveau propose une **consigne** au choix. C'est la série « Service de 5 » et le défi du jour, déjà prévus, réunis en une seule tournée.

**Ce qu'il assemble.** C10 (2 points de patience), C11 (réserve fixe), C12, C16, C21, C22, C23, C24.

**Les consignes.** Avant chaque niveau, on choisit une consigne parmi deux. Elle rapporte des tickets si on la tient. Exemples :
- « Jamais plus de 3 places prises » ;
- « Tenir le par » ;
- « Aucune annulation » ;
- « Sans + Place ni Aimant ».

C'est le principe des quêtes de *Dorfromantik* : des demandes posées sur le plateau, qu'on choisit de satisfaire [S23]. Une consigne ne change pas le niveau : la preuve n'est pas touchée. Mais une consigne doit toujours être tenable. Les trois dernières le sont toujours, puisque chaque niveau est gagnable au par et sans bonus. La première ne se propose que si le par vaut 3 ou moins. Une consigne sur l'ordre des départs (« le rouge part en dernier ») est exclue : c'est la file qui décide de cet ordre, et elle pourrait être impossible.

**Minute par minute.**

| Temps | Écran | Ce qu'on fait |
|---|---|---|
| 0:00–0:30 | Accueil | La règle du jour. La réserve fixe : 1 Annuler, 1 + Place, 1 Aimant. 2 points de patience. |
| 0:30–2:30 | Niveau 1 | Consigne choisie : « jamais plus de 3 places ». |
| 2:30–2:50 | Relevé | La courbe, et la phrase de la loi de Little : « En moyenne, 2,1 véhicules attendaient. Chacun est resté 2,1 coups. » |
| 2:50–5:20 | Niveau 2 | Consigne : « aucune annulation ». |
| 5:20–5:40 | Relevé | |
| 5:40–7:00 | Niveau 3 : l'auto-école du jour | La technique du jour, la même pour tous : par exemple « Ouvrir la barrière ». Échec sans perte de patience, carte, puis variante. |
| 7:00–7:20 | Relevé | La technique entre au carnet. |
| 7:20–10:00 | Niveau 4, pic | Pari d'une place. |
| 10:00–10:20 | Relevé | |
| 10:20–13:50 | Niveau 5, règle du jour | Par exemple « deux barrières ». On garde l'Aimant pour la fin. |
| 13:50–15:00 | Bilan | Le score, la fiche du jour, et un code à partager qui ne dévoile rien. Ensuite, l'entraînement est libre. |

**Pourquoi deux concepts.** Le premier répond à la question du joueur : une vraie run, où les bonus comptent. Le second est plus petit, plus calme, et sert l'axe instructif. Il n'a besoin ni de reliques ni de kiosque. Une version simple (sans auto-école ni fiches) peut donc sortir dès l'étape 2 du plan ; la version complète attend l'étape 5.

### 3.3 Comment y aller : un plan par étapes

Chaque étape est jouable seule. Chacune dit ce qu'on mesure avant de passer à la suivante. Les briques B… sont celles de `faisabilite.md`, §7.

| Étape | Contenu | Briques | Taille | Ce qu'on mesure |
|---|---|---|---|---|
| 1. Le socle | Une run de 8 à 9 niveaux, 3 points de patience (C10), une bande visée fixée par la run, sauvegarde entre niveaux. Une carte parmi trois entre deux niveaux, avec 3 ou 4 reliques simples (C9 après génération, C13). C'est la plus petite tranche jouable de `faisabilite.md` ; aucune ligne du moteur ni du solveur ne change. Dans cette étape, les bonus sont masqués et l'indice disparaît ; une défaite coûte un point et fait rejouer le niveau. « Reprendre là » revient à l'étape 2, avec la réserve de run. | B1, B2, B3, B4, B6, B7, B9 | M | La durée réelle d'un niveau sur téléphone. Le taux de victoire du joueur par niveau. Le taux de runs gagnées. |
| 2. Les bonus comptent | La réserve de la run (C11), la reprise au coup près, les tickets (C5), le kiosque (C6), le tirage en sac (C7). | B5, B8, B12 | M | Combien de bonus le joueur utilise par run. Combien il en revend. |
| 3. Les choix | Le carrefour (C2), l'heure de pointe annoncée (C3), les reliques de gain (C8), le pari (C12), les quartiers (C15). L'outil `genruns` règle les bandes par simulation. | B10, B11 | M | La part de paris pris. Si une rue ou une relique est toujours choisie, c'est un choix évident. |
| 4. Le jour et la durée | « Le Service du jour » (C16), le raccourci (C4), les panneaux d'affluence (C19), le catalogue (C20). Une version simple du Service du jour peut venir plus tôt, juste après l'étape 2. | B13, B14 | S–M | Combien de joueurs rejouent le lendemain : ici, le joueur lui-même. L'affluence à laquelle il se stabilise. |
| 5. L'instructif | Le relevé (C21), les techniques nommées (C22), l'auto-école (C23), les fiches (C24), la sonde (C14). | – | M | Si le joueur ouvre le carnet. S'il tient mieux le par après l'auto-école. |
| 6. Les verbes nouveaux | Le Voiturier (C9, M), le passage obligé avec + Place (C18, M), les petites annonces (C17), puis le Banc et le passage obligé avec l'Aimant (L chacun). | B16 | L | Si les verbes rendent le jeu trop facile : les bandes sont à remesurer. |

**Régler une run avec les bots.** `faisabilite.md` (§3) montre qu'on peut simuler 1 000 runs en deux minutes environ. On choisit la longueur, les échecs permis et la réussite visée. On en déduit le taux par niveau, puis la bande à imposer au générateur. On vérifie enfin par simulation. Deux limites :
- les bots ne jouent aucun bonus ; il faudra un bot qui sait s'en servir (brique M) ;
- l'anticipateur joue moins bien qu'un humain qui réfléchit. La v0.1 l'a montré. Les simulations classent les réglages ; elles ne prédisent pas le joueur. La mesure sur le joueur de l'étape 1 reste indispensable.

---

## 4. L'axe instructif

Le brief lit « instructif » de deux façons. Ce document essaie d'être instructif par lui-même : c'est le rôle du §1 (vocabulaire, principes, exemples) et de la liste de lecture du §4.5. Cette partie traite la seconde lecture : **le jeu peut-il apprendre quelque chose au joueur ?**

### 4.1 Ce que dit la recherche

- **Le plaisir de jouer est un plaisir d'apprendre.** Raph Koster le défend dans *A Theory of Fun for Game Design* (2004) : le plaisir vient de ce que le cerveau absorbe des motifs. Quand il n'y a plus rien à apprendre, l'ennui arrive.
- **Les bons jeux appliquent de bons principes d'apprentissage.** James Paul Gee en compte plusieurs [S38] :
  - des problèmes **bien ordonnés**, où les premiers mènent à des stratégies qui marchent encore plus tard ;
  - une difficulté **agréablement frustrante** : dure, mais à portée ;
  - des **cycles d'expertise** : pratiquer jusqu'à l'automatisme, puis réapprendre ;
  - l'information donnée **au moment où elle sert** ;
  - les **aquariums** : un système simplifié, réduit à quelques variables ;
  - les **bacs à sable** : un système réaliste, où l'erreur coûte peu ;
  - les **compétences comme stratégies** : on apprend un geste parce qu'il sert un but.
- **Les jeux sérieux marchent, avec des conditions.** La méta-analyse de Wouters et ses collègues (2013) trouve que les jeux sérieux font mieux apprendre que l'enseignement classique (effet de 0,29) et mieux retenir (0,36). Ils ne sont pas plus motivants. L'effet est plus fort quand le jeu est combiné à d'autres formes d'enseignement, réparti sur plusieurs séances, et joué en groupe [S39].
- **Le transfert lointain est rare.** Sala, Tatlidil et Gobet (2018) ont réuni de nombreuses études dans trois méta-analyses. Ils ne trouvent aucune preuve que jouer améliore les capacités cognitives générales [S40]. Une étude plus petite trouve que 8 heures de *Portal 2* font mieux que 8 heures d'un logiciel d'« entraînement cérébral » sur certains tests ; ses auteurs eux-mêmes restent prudents [S41].
- **Chercher avant d'apprendre.** Sinha et Kapur (2021) ont réuni 53 études. Résoudre un problème avant de recevoir l'explication fait mieux apprendre que l'inverse. Cela marche par quatre mécanismes : réveiller ce qu'on sait, voir ce qui manque, s'y intéresser, puis assembler le savoir grâce à l'explication. Il faut une base de connaissances au départ [S42].
- **Les difficultés désirables.** Espacer, mélanger, se tester : ces pratiques rendent l'entraînement plus pénible, mais la mémoire meilleure. La performance pendant l'entraînement dit mal ce qu'on a appris [S43].
- **L'échec motive.** Pour Juul, échapper à l'échec, souvent en progressant, est un plaisir central du jeu [S37].

**Ce que j'en tire pour *Bouchon !*.**
1. **Ne rien promettre de grand.** Le jeu ne rendra pas le joueur meilleur en logistique sans effort. Il peut lui donner des mots et des images pour des notions réelles.
2. **Viser le transfert proche, et le nommer.** Une notion nommée dans le jeu, puis reconnue ailleurs : c'est ce que la recherche soutient le mieux.
3. **La défaite expliquée fait déjà la moitié du travail.** Elle laisse le joueur chercher, échouer, puis lui montre la cause et le point de non-retour. C'est la structure de l'échec productif. Il manque l'explication du principe, en une phrase (C23).
4. **La campagne et la run se complètent.** Le chapitre 2 présente chaque mécanique en bloc (pratique aux niveaux 42 à 44, puis mélange). Une run mélange tout. Pour les Bjork, il faut les deux : le bloc pour comprendre, le mélange pour retenir.

### 4.2 Comment les roguelikes enseignent leur propre système

- **La mort est une boucle de retour.** On meurt, on voit pourquoi, on recommence avec une idée de plus. Pour les auteurs de *Rogue*, c'est pour cela que les décisions ne se défont pas [S2].
- **Le savoir est la vraie progression.** Dans un roguelike sans méta-progression, seul le joueur change d'une run à l'autre. Bigley le dit de *Good Sudoku* : chaque indice ajoute un outil à la boîte, jusqu'à ce que la grille devienne un exercice de reconnaissance de motifs [S35].
- **Des énigmes comme leçons.** Les puzzles de *Desktop Dungeons* servent de tutoriels avancés [S19].
- **Tout montrer.** *Into the Breach* annonce chaque attaque. Justin Ma sacrifie une bonne idée si elle n'est pas claire, et préfère les animations au texte [S26]. L'équipe de *Mini Motorways* veut que tout soit transparent pour le joueur [S22].
- **Réagir au bon moment.** *Hades* fait réagir ses personnages à ce qui se passe pendant la run. Kasavin veut que le joueur sente que le jeu fait attention à lui [S27].
- **Séparer la difficulté de l'apprentissage.** Le mode Dieu de *Hades* rend le héros un peu plus résistant à chaque mort, sans casser la boucle mourir-recommencer [S28].

**Ce que *Bouchon !* a déjà** : la défaite expliquée, la frise du dernier état gagnable, l'aperçu du trajet au doigt, l'indice gradué, les bannières de mécaniques. **Ce qu'une run ajoute** : la répétition avec variation, le relevé (C21), les techniques nommées (C22), l'auto-école (C23).

### 4.3 Ce que *Bouchon !* peut enseigner

#### Le jeu lui-même, mieux qu'aujourd'hui

Le joueur apprend aujourd'hui seul, par essais. Une run peut nommer ce qu'il fait bien :

| Technique | Ce qu'on fait | Où on la rencontre | Comment le jeu la repère |
|---|---|---|---|
| Déterrer | garer un bloqueur pour libérer la couleur de tête | tout niveau serré | le plan témoin déterre déjà ; on compare le coup du joueur |
| Le plus grand d'abord | garer le plus gros véhicule d'une couleur groupée en premier | niveaux à groupes | `gen::fill_traps` repère les pièges de remplissage |
| Ouvrir la barrière | servir la couleur d'une barrière pour libérer une voie | niveaux à barrières | `gen::barred_decoys` repère le leurre |
| Garder une place | traverser un pic sans remplir toutes les places | pics | l'occupation coup par coup |
| Couper tôt | reconnaître le coup après lequel tout est perdu | défaites | la frise du point de non-retour |

#### Un raisonnement qui sert ailleurs

Chaque notion ci-dessous est une **analogie**. *Bouchon !* est déterministe ; les files d'attente réelles sont aléatoires. Le jeu doit le dire.

| Notion | Dans le jeu | Comment le jeu la montre | Hors du jeu | Source |
|---|---|---|---|---|
| **Le tampon et sa marge** | les places d'attente | le relevé (C21) ; la fiche quand les places ont souvent été pleines | Dans une file d'attente, l'attente grandit sans limite quand le taux d'occupation s'approche de 100 %. La formule de Kingman le chiffre : si ρ est le taux d'occupation, l'attente croît comme ρ / (1 − ρ). Une marge absorbe les à-coups. | [S45] |
| **Le goulot d'étranglement** | le véhicule enfoui de la couleur de tête | la technique « Déterrer » | La théorie des contraintes de Goldratt (*The Goal*, 1984) : un système avance au pas de son goulot. On commence donc par lui. | sans lien |
| **La loi de Little** | le temps qu'un véhicule reste garé | la phrase du relevé ; la relique Rotation | Le nombre moyen d'éléments dans un système vaut leur débit multiplié par leur temps de séjour. Dans un magasin où entrent 10 clients par heure, qui restent une demi-heure, il y a en moyenne 5 clients. | [S46] |
| **Le remplissage exact** | les groupes de 2 et 3 dans des véhicules de 4, 6 et 10 | la technique « Le plus grand d'abord » ; le siège perdu | C'est un problème de sous-somme : choisir des morceaux dont la somme tombe juste. Ranger d'abord les plus gros est une règle classique du rangement. | – |
| **La cause précède le symptôme** | le point de non-retour, avant le bouchon | la frise de la défaite | Dans le jeu de la bière, les joueurs accusent la demande ou leurs fournisseurs. Les oscillations viennent pourtant de leurs propres commandes, et des délais [S44]. | [S44] |
| **Un problème vraiment difficile** | trouver une solution au parking | la fiche sur le solveur | La version généralisée de *Rush Hour* est PSPACE-complète : aucune méthode connue ne la résout vite dans tous les cas [S47]. Le solveur de *Bouchon !* doit ses performances à des élagages propres au jeu. | [S47] |

#### Une connaissance réelle, en petites doses

C'est le rôle des fiches (C24). Une fiche par run, trois phrases, une source. Six premières fiches :
1. **La marge d'un tampon** (Kingman).
2. **Le goulot d'étranglement** (Goldratt).
3. **La loi de Little.**
4. **Le jeu de la bière** : un jeu de rôle inventé au MIT au début des années 1960. Quatre maillons d'une chaîne de distribution commandent sans se parler, et la chaîne s'emballe. On y joue encore en école de gestion [S44].
5. **Pourquoi ce puzzle est dur** (Rush Hour, PSPACE).
6. **Le rangement exact** (la sous-somme, les groupes).

### 4.4 Des règles pour rester léger

- Ne jamais bloquer le jeu. Tout se ferme d'un toucher.
- Une notion par run, pas plus.
- Toujours partir de ce qui vient de se passer dans la partie.
- Trois phrases au plus, et une source.
- Montrer plutôt que dire : une animation vaut mieux qu'un paragraphe [S26].
- Pas de quiz, pas de note, pas de bonne réponse à donner.
- Des noms de techniques en mots du jeu : « Déterrer », pas « exploitation de la contrainte ».
- Dire quand c'est une analogie.

### 4.5 Pour le lecteur : cinq sources à lire d'abord

1. **Burgun, *Randomness and Game Design*** [S3] : la distinction entre hasard d'entrée et hasard de sortie, en une page.
2. **Meier, *Interesting Decisions*** [S11] : ce qui rend un choix intéressant.
3. **Brown, sur *Blue Prince*** [S13] : ce que le hasard fait à un puzzle, vu par un joueur exigeant.
4. **Subset Games, de *FTL* à *Into the Breach*** [S4, S5] : un roguelike qui a choisi l'information parfaite au combat, et une jauge de run unique.
5. **Sinha et Kapur, l'échec productif** [S42] : pourquoi chercher avant d'apprendre.

---

## 5. Sources

Toutes les pages ci-dessous ont été ouvertes pendant cette recherche, sauf mention contraire. J'ai paraphrasé ; les citations exactes restent dans les pages.

**Le genre et les définitions**
- [S1] RogueBasin, *Berlin Interpretation*, Jeff Lait et l'IRDC 2008 : https://www.roguebasin.com/index.php/Berlin_Interpretation
- [S2] Game Developer, *Rogue co-creator: permadeath was never supposed to be about pain*, 19 septembre 2016 (Michael Toy et Glenn Wichman à la Roguelike Celebration) : https://gamedeveloper.com/design/-i-rogue-i-co-creator-permadeath-was-never-supposed-to-be-about-pain-

**Le hasard, les décisions, l'échec**
- [S3] Keith Burgun, *Randomness and Game Design*, Game Developer, 15 octobre 2014 : https://www.gamedeveloper.com/design/randomness-and-game-design
- [S11] Game Developer, *GDC 2012: Sid Meier on how to see games as sets of interesting decisions*, 2012 : https://www.gamedeveloper.com/design/gdc-2012-sid-meier-on-how-to-see-games-as-sets-of-interesting-decisions
- [S6] William Hughes, *Would an "Undo" button ruin Slay The Spire 2?*, The A.V. Club, 20 mars 2026 : https://www.avclub.com/slay-the-spire-2-mewgenics-roguelikes
- [S32] Hard Drop Tetris Wiki, *Bag* (le tirage par sacs) : https://harddrop.com/wiki/Bag

**Les runs : structure, équilibre, données**
- [S7] Game Developer, *Road to the IGF: Mega Crit Games' Slay the Spire*, 22 janvier 2020 : https://www.gamedeveloper.com/disciplines/road-to-the-igf-mega-crit-games-i-slay-the-spire-i-
- [S8] Game Developer, *Learn Slay the Spire's metrics-driven approach to game balancing at GDC 2019*, 29 janvier 2019 : https://www.gamedeveloper.com/design/learn-i-slay-the-spire-i-s-metrics-driven-approach-to-game-balancing-at-gdc-2019
- [S9] Forgotten Arbiter, *Is Every Game of Slay the Spire Winnable?*, 20 juin 2020 : https://forgottenarbiter.github.io/Is-Every-Seed-Winnable
- [S10] Mahsa Bazzaz et Seth Cooper, étude sur l'incertitude des chemins dans *Slay the Spire*, FDG 2025 : https://arxiv.org/html/2504.03918v1
- [S31] Scott Fine, *Finding the Fun: Archero, Part 1 – Gameplay*, Game Developer, 3 juillet 2019 : https://gamedeveloper.com/design/finding-the-fun-archero-part-1---gameplay

***Into the Breach* et *FTL***
- [S4] Game Developer, *Reimagining failure in strategy game design in Into the Breach* : https://www.gamedeveloper.com/design/reimagining-failure-in-strategy-game-design-in-i-into-the-breach-i-
- [S5] Game Developer, *How Subset Games made the jump from FTL to Into the Breach*, 4 juin 2018 : https://gamedeveloper.com/business/how-subset-games-made-the-jump-from-i-ftl-i-to-i-into-the-breach-i-
- [S26] Game Developer, *Into the Breach dev on UI design: sacrifice cool ideas for the sake of clarity every time*, 5 mars 2018 : https://www.gamedeveloper.com/design/-i-into-the-breach-i-dev-on-ui-design-sacrifice-cool-ideas-for-the-sake-of-clarity-every-time-

***Hades***
- [S27] Game Developer, *How Supergiant weaves narrative rewards into Hades' cycle of perpetual death*, 13 février 2020 : https://www.gamedeveloper.com/design/how-supergiant-weaves-narrative-rewards-into-i-hades-i-cycle-of-perpetual-death
- [S28] Inverse, entretien avec Greg Kasavin sur le mode Dieu, 11 août 2021 : https://inverse.com/gaming/hades-god-mode-interview
- [S29] Patrick Klepek, *How Hades made a genre known for being impossibly hard accessible*, VICE, 5 octobre 2020 : https://www.vice.com/en/article/how-hades-made-a-genre-known-for-being-impossibly-hard-accessible
- [S30] Wikipédia (anglais), *Hades (video game)* : le Pacte et le mode Dieu : https://en.wikipedia.org/wiki/Hades_(video_game)

**Puzzles et jeux déterministes à runs**
- [S12] Mike Rose, *The understated genius of the Spelunky Daily Challenge*, Game Developer, 29 août 2013 : https://www.gamedeveloper.com/design/the-understated-genius-of-the-i-spelunky-i-daily-challenge
- [S13] Mark Brown, *Blue Prince: can a random puzzle game work?*, Game Maker's Toolkit, 8 mai 2025 : https://gmtk.substack.com/p/blue-prince-can-a-random-puzzle-game
- [S14] Mark Brown, *How I made Word Play*, Game Maker's Toolkit, 14 juillet 2025 : https://gmtk.substack.com/p/how-i-made-word-play
- [S15] Joel Couture, *Freedom through constraints: the design of Michael Brough's Imbroglio*, Game Developer, 24 mai 2016 : https://www.gamedeveloper.com/design/freedom-through-constraints-the-design-of-michael-brough-s-i-imbroglio-i-
- [S16] Leigh Alexander, *The gorgeous math of Michael Brough's 868-HACK*, Game Developer, 6 septembre 2013 (un portrait ; il ne traite pas du déterminisme) : https://www.gamedeveloper.com/design/the-gorgeous-math-of-michael-brough-s-i-868-hack-i-
- [S17] Matt Thrower, critique de *Hoplite*, Pocket Gamer, 10 janvier 2014 : https://www.pocketgamer.com/hoplite/review/
- [S18] Game Developer, *Road to the IGF: the quick-burst roguelike fun of Desktop Dungeons*, 9 février 2011 : https://gamedeveloper.com/game-platforms/road-to-the-igf-the-quick-burst-roguelike-fun-of-i-desktop-dungeons-i-
- [S19] QCF Design, *My my, how puzzling…*, 17 juin 2011 : https://www.qcfdesign.com/?p=504
- [S20] Michael Highland et Ian Sundstrom, *Postmortem: Prototyping Let's! Revolution!*, Game Developer, 27 juillet 2023 : https://www.gamedeveloper.com/production/prototyping-i-let-s-revolution-i-transforming-i-minesweeper-i-into-a-turn-based-strategy-roguelike
- [S21] Dinosaur Polo Club, *Mini Metro alpha9*, 21 avril 2014 : https://dinopoloclub.com/2014/04/21/mini-metro-alpha9/
- [S22] Game Developer, *Mini Motorways and the delicate art of marrying complexity and minimalism*, 18 août 2021 : https://gamedeveloper.com/audio/-i-mini-motorways-i-and-the-delicate-art-of-marrying-complexity-and-minimalism
- [S23] Game Developer, *Sparking joy through tile placement in idyllic village builder Dorfromantik*, 19 juillet 2021 : https://www.gamedeveloper.com/disciplines/sparking-joy-through-tile-placement-in-idyllic-village-builder-i-dorfromantik-i-
- [S24] Chess.com, *Puzzle Rush: Chess.com's new addictive feature*, novembre 2018 : https://www.chess.com/news/view/puzzle-rush-chess-coms-new-addictive-feature
- [S25] Alex Wiltshire, *Witch craft: how Dicey Dungeons balances chance and predictability*, Game Developer, 19 septembre 2018 : https://www.gamedeveloper.com/design/witch-craft-how-i-dicey-dungeons-i-balances-chance-and-predictability
- [S33] Chris Kerr, *Puzzmo co-creator Zach Gage on building newspaper games that can last forever*, Game Developer, 9 novembre 2023 : https://www.gamedeveloper.com/design/puzzmo-co-creator-zach-gage-on-building-newspaper-games-that-can-last-forever
- [S34] Jason Snell, *Knotwords offers crossword puzzles… without clues*, Six Colors, 28 avril 2022 : https://sixcolors.com/post/2022/04/knotwords-offers-crossword-puzzles-without-clues/
- [S35] Brendon Bigley, *Good Sudoku is a roguelike*, 30 juillet 2020 (republié sur Medium le 14 septembre 2020) : https://medium.com/from-the-aether/good-sudoku-is-a-roguelike-11dcc2e92baa
- [S36] Gita Jackson, *Good Sudoku is making me good at sudoku*, VICE, 31 juillet 2020 : https://www.vice.com/en/article/good-sudoku-is-making-me-good-at-sudoku

**Apprendre en jouant**
- [S37] Jesper Juul, *The Art of Failure* (MIT Press, 2013), page de présentation : https://jesperjuul.net/artoffailure/about.html
- [S38] James Paul Gee, *Learning by design: games as learning machines*, Game Developer, 24 mars 2004 : https://www.gamedeveloper.com/design/learning-by-design-games-as-learning-machines
- [S39] Wouters, van Nimwegen, van Oostendorp et van der Spek, *A meta-analysis of the cognitive and motivational effects of serious games*, *Journal of Educational Psychology* 105(2), 2013 : https://research-portal.uu.nl/en/publications/a-meta-analysis-of-the-cognitive-and-motivational-effects-of-seri/
- [S40] Sala, Tatlidil et Gobet, *Video game training does not enhance cognitive ability*, *Psychological Bulletin* 144(2), 2018 : https://researchonline.lse.ac.uk/id/eprint/102169
- [S41] Popular Science, sur l'étude de Valerie Shute (*Portal 2* contre Lumosity), 29 septembre 2014 : https://www.popsci.com/article/gadgets/portal-2-improves-cognitive-skills-more-lumosity-does-study-finds/
- [S42] Phys.org, sur la méta-analyse de Sinha et Kapur (*Review of Educational Research*, 2021), septembre 2021 : https://phys.org/news/2021-09-productively-wiser.html
- [S43] APS Observer, *Desirable difficulties* (Elizabeth et Robert Bjork), 30 novembre 2016 : https://www.psychologicalscience.org/observer/desirable-difficulties

**Files d'attente, logistique, complexité**
- [S44] John Sterman, *The Beer Game*, MIT System Dynamics Group : https://web.mit.edu/jsterman/www/SDG/beergame.html
- [S45] Wikipédia (anglais), *Kingman's formula* : https://en.wikipedia.org/wiki/Kingman%27s_formula
- [S46] Wikipédia (anglais), *Little's law* : https://en.wikipedia.org/wiki/Little%27s_law
- [S47] Robert Hearn et Erik Demaine, *PSPACE-completeness of sliding-block puzzles and other problems through the nondeterministic constraint logic model of computation*, 2002 : https://arxiv.org/abs/cs/0205005

**Cités sans lien (connaissance des jeux ou des livres, page non ouverte ici)**
- *Slay the Spire* : les 20 paliers d'Ascension, débloqués en gagnant, chacun ajoutant une contrainte.
- *Balatro* : les intérêts sur l'argent gardé.
- *Dorfromantik* : la pile de tuiles qui sert de durée à la partie, regarnie par les quêtes.
- *Rogue Legacy* (2013) et l'usage du mot « roguelite ».
- Raph Koster, *A Theory of Fun for Game Design*, 2004.
- Eliyahu Goldratt, *The Goal*, 1984 (la théorie des contraintes).
- La critique de la méta-progression qui remplace l'adresse : surtout des forums et des blogs, non retenus comme sources.

**Documents du dépôt**
- `docs/idees/roguelike/brief.md` : la commande.
- `docs/idees/roguelike/faisabilite.md` : les mesures sur le code (générateur, solveur, bots, sauvegarde), reprises ici.
- `docs/levels.md` : le générateur, le solveur, les bandes de difficulté.
- `docs/idees/recherche_claude.md` et `docs/idees/selection.md` : la recherche précédente et ses décisions.
