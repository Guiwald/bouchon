# Étude de design : une direction « roguelike » et instructive pour *Bouchon !*

---

## 1. Synthèse de la recherche : principes roguelike, puzzles déterministes et apprentissage

### 1.1 Aux origines du genre : de l'interprétation de Berlin au roguelite moderne

Le mot *roguelike* naît par filiation avec *Rogue* (1980). En 2008, lors de l'International Roguelike Development Conference, la communauté formalise l'[interprétation de Berlin](https://www.roguebasin.com/index.php/Berlin_Interpretation) autour de facteurs « de haute valeur » : **génération procédurale**, **mort permanente (*permadeath*)**, **tour par tour**, **grille**, **complexité systémique non modale** (les mêmes règles interagissent partout et produisent des situations émergentes) et **gestion de ressources rares**.

Avec l'essor des jeux indépendants des années 2010 (*Spelunky*, *FTL*, *Slay the Spire*, *Into the Breach*, *Hades*, puis *Balatro*), le design s'est affranchi du carcan « donjon médiéval en ASCII » pour isoler le moteur psychologique du genre — souvent qualifié de **roguelite** lorsqu'il hybride un autre genre ou ajoute une progression persistante entre parties. Comme le résume Mark Brown dans [Roguelikes, Persistency, and Progression (Game Maker's Toolkit)](https://www.youtube.com/watch?v=G9FB5R4wVno), le cœur vivant d'une *run* repose sur trois piliers :

1. **L'improvisation plutôt que la mémorisation** : on n'apprend pas la solution d'un niveau fixe, on apprend des *heuristiques* pour s'adapter à une combinaison neuve de contraintes.
2. **La montée en enjeux par cumul** : chaque décision locale (un coup, un achat, un risque accepté) pèse sur la suite de la *run* parce que les ressources sont rares et que l'échec coûte cher.
3. **La boucle courte d'expérimentation** : une *run* est assez brève (15 à 30 minutes) pour que la défaite donne immédiatement envie de réessayer une autre approche.

### 1.2 Pourquoi les puzzles déterministes à information parfaite réussissent en structure de *run*

*Bouchon !* est un jeu à **information parfaite et déterministe**. À première vue, cela semble contredire le « hasard » associé aux roguelikes. La littérature de game design démontre exactement l'inverse : **l'information parfaite est aujourd'hui l'une des forces les plus recherchées du genre**.

* **Hasard d'entrée contre hasard de sortie.** Le designer Keith Burgun ([Randomness and Game Design, Game Developer](https://www.gamedeveloper.com/design/randomness-and-game-design)) et Mark Brown ([The Two Types of Random in Game Design, GMTK](https://www.youtube.com/watch?v=dwI5b-wRLic)) distinguent deux formes d'aléa :
  * le **hasard d'entrée** (*input randomness*), qui intervient *avant* la décision du joueur (un plateau généré, une main tirée, trois objets proposés) et lui pose un problème neuf à résoudre ;
  * le **hasard de sortie** (*output randomness*), qui intervient *après* la décision (un pourcentage de toucher, un dégât aléatoire) et injecte du bruit entre l'intelligence du choix et son résultat.
  Les meilleurs roguelikes tactiques modernes réduisent le hasard de sortie au profit d'un hasard d'entrée riche et lisible.
* **Le précédent des « puzzle-roguelikes » déterministes.**
  * Dans sa conférence GDC 2019 ([Into the Breach Design Postmortem, GDC Vault](https://gdcvault.com/play/1026049/Into-the-Breach-Design)), Matthew Davis (Subset Games) explique comment télégraphier intégralement les intentions ennemies transforme le combat tactique en puzzle pur : l'IA ne cherche pas à « battre » le joueur mais à générer des problèmes serrés et lisibles, où chaque défaite vient d'un calcul manqué et jamais d'un jet de dé injuste.
  * Les micro-roguelikes de Michael Brough — parfois appelés *Broughlikes*, comme *868-HACK*, documentés sur son blog [Mighty Vision](https://mightyvision.blogspot.com/) et analysés par [Rock Paper Shotgun](https://www.rockpapershotgun.com/868-hack-review-pc) — montrent qu'une grille minuscule (6×6) combinée à un mécanisme de **pari sur soi-même** (siphonner un nœud rapporte des ressources mais fait apparaître un nombre connu d'ennemis) crée une densité de décisions supérieure à celle d'un vaste donjon. *Hoplite* et *Desktop Dungeons* poussent la même logique : peu de verbes, aucune variable cachée, mais une économie d'espace et de ressources implacable.
  * Dans [Slay the Spire : Metrics Driven Design and Balance (GDC 2019, GDC Vault)](https://www.gdcvault.com/), Anthony Giovannetti montre comment la transparence des intentions, une carte lisible plusieurs coups à l'avance et **20 niveaux d'Ascension** permettent de réconcilier accessibilité initiale et profondeur experte.
  * Enfin, *Balatro* — disséqué notamment par [Deconstructor of Fun](https://www.deconstructoroffun.com/blog/how-do-you-find-and-scale-an-indie-hit-like-balatro) — prouve qu'un jeu de règles familières sans combat peut devenir un roguelite addictif en utilisant des modificateurs qui **réécrivent les règles du système** entre des paliers rythmés (petites épreuves, puis épreuve « boss » à contrainte dédiée).

### 1.3 Ce qui rend une *run* profonde — et ce qui la rend creuse ou frustrante

| Ce qui rend une *run* rejouable et profonde | Ce qui la rend creuse (*hollow run*) ou frustrante |
| :--- | :--- |
| **Choix de risque volontaire** (*betting on yourself*) : accepter une contrainte supplémentaire contre un levier futur. | **Impasse par tirage maudit** : comprendre à mi-parcours que la *run* est mathématiquement perdue faute d'un bon tirage. |
| **Synergies qui changent la façon de jouer** : deux outils qui modifient l'ordre de résolution du plateau. | **Bonus purement numériques (+5 %)** : empiler des marges passives jusqu'à ce que la victoire devienne automatique. |
| **Méta-progression horizontale** : débloquer de nouveaux styles de jeu et des paliers de défi choisis (*Ascension* / *Chaleur*). | **Grind vertical obligatoire** : devoir perdre dix fois pour acheter des statistiques permettant enfin de gagner. |
| **Pauses de respiration et pics clairs** : alterner tension, choix stratégique et soulagement. | **Longueur monotone ou défaite sur micro-faute** : perdre 25 minutes sur une faute d'inattention sans recours ni explication. |

### 1.4 Ce que disent la recherche et les designers sur l'apprentissage par le jeu

La promesse d'un jeu « instructif » mérite une rigueur scientifique pour éviter deux écueils : le vernis scolaire ennuyeux (*edutainment*) et les promesses exagérées d'« entraînement cérébral ».

* **Le fun comme apprentissage de motifs.** Dans *A Theory of Fun for Game Design* (2004), Raph Koster définit le plaisir ludique comme la récompense cognitive ressentie lorsqu'un cerveau décode et maîtrise un système. Un puzzle cesse d'amuser dès qu'il cesse d'enseigner quelque chose de nouveau — principe également au cœur de [What Makes a Good Puzzle? (GMTK)](https://www.youtube.com/watch?v=zsjC6fa_YBg).
* **La lucidité sur le transfert cognitif.** Les méta-analyses de référence de Giovanni Sala et Fernand Gobet ([Psychological Bulletin, 2018](https://doi.org/10.1037/bul0000139) ; [Trends in Cognitive Sciences, 2019](https://doi.org/10.1016/j.tics.2018.10.004) ; [Collabra: Psychology, 2019](https://doi.org/10.1525/collabra.203)) montrent que jouer à un puzzle n'augmente pas automatiquement l'intelligence générale (**transfert lointain** quasi nul). Les gains sont massivement **spécifiques au domaine** (**transfert proche**).
* **Comment provoquer un transfert réel malgré tout.** David Perkins et Gavriel Salomon ([Transfer of Learning, 1992](https://www.researchgate.net/publication/2402396_Transfer_Of_Learning)) distinguent le transfert automatique (*low-road*) du **transfert réflexif (*high-road*)**, qui exige une **abstraction consciente** : le joueur doit reconnaître et nommer le principe sous-jacent qu'il vient d'appliquer. De leur côté, James Paul Gee (*What Video Games Have to Teach Us About Learning and Literacy*, 2003) et Valerie Shute ([Stealth Assessment, MIT Press, 2013](https://doi.org/10.7551/mitpress/9589.001.0001)) montrent que les meilleurs jeux laissent d'abord le joueur **expérimenter et agir** dans un système propre (*Mini Metro*, *Factorio*, *Zachtronics*), avant de lui renvoyer un diagnostic précis sur sa propre performance.

Pour *Bouchon !*, la conséquence est claire : le jeu ne « musclera pas le QI » par magie, mais il manipule déjà concrètement de vrais concepts d'ordonnancement, de files d'attente et de tampons bornés — et peut apprendre au joueur à les **voir, les nommer et les maîtriser**.

---

## 2. Vocabulaire roguelike : comprendre les mécanismes et pourquoi ils fonctionnent

Cette section pose un lexique partagé, directement relié aux mécanismes qui peuvent servir *Bouchon !*.

* **Run (ou sortie / service)** : une partie complète composée d'une séquence bornée d'épreuves (par exemple 5 à 9 niveaux), au terme de laquelle on gagne ou on perd tout son équipement temporaire. *Pourquoi ça marche* : un début et une fin nets créent un arc dramatique et autorisent des règles audacieuses qui seraient déséquilibrées dans une campagne permanente.
* **Permadeath (mort permanente / fin de service)** : en cas d'échec final, la *run* s'arrête et on repart de zéro sur une nouvelle génération. *Pourquoi ça marche* : la menace réelle de perdre sa progression donne de la valeur à chaque décision mineure ; en puzzle, elle doit être tempérée par une marge d'erreur lisible pour éviter la frustration d'un simple faux clic.
* **Génération procédurale et graine (*seed*)** : les niveaux et les choix de la *run* sont construits par algorithme à partir d'un nombre initial (la *graine*). *Pourquoi ça marche* : rejouabilité quasi infinie, et partage exact d'une même *run* (défi du jour) en échangeant une simple graine. *Bouchon !* possède déjà ce moteur (générateur à rebours + solveur exact en ≤ 63 ms).
* **Input randomness vs Output randomness** : aléa *avant* le coup (composition du parking, choix d'outils entre niveaux) contre aléa *après* le coup (jet de dé). *Pourquoi ça marche* : le premier renouvelle le puzzle tout en respectant l'intelligence du joueur ; le second trahit la promesse d'un puzzle déterministe.
* **Draft (sélection parmi $N$ options)** : après une épreuve, le jeu propose généralement 3 options tirées au hasard (un outil, une règle, un avantage) ; le joueur en choisit une seule. *Pourquoi ça marche* : 3 options suffisent pour créer un vrai dilemme (« ce qui m'aide tout de suite » contre « ce qui renforce ma stratégie à long terme ») tout en restant lisible sur un écran de téléphone.
* **Build et synergie** : l'ensemble cohérent d'outils et de règles accumulés durant la *run*, qui interagissent entre eux pour produire un effet supérieur à leur somme. *Pourquoi ça marche* : le joueur devient co-auteur de sa façon de résoudre le jeu ; deux *runs* successives ne se jouent pas avec les mêmes habitudes.
* **Économie de *run*** : des ressources éphémères (monnaie interne, charges d'outils, points de tolérance à l'erreur) gagnées et dépensées uniquement pendant la *run*. *Pourquoi ça marche* : elle guérit le réflexe de thésaurisation (*Too Awesome to Use*) : ce qu'on ne dépense pas avant la fin de la *run* disparaît.
* **Courbe de risque / récompense (*Risk-Reward*)** : proposer au joueur de compliquer volontairement un niveau ou de prendre une voie plus dure en échange d'une meilleure récompense. *Pourquoi ça marche* : le joueur régule lui-même sa tension et ressent pleinement la responsabilité de ses choix.
* **Boss / Palier de contrôle (*Skill check*)** : un niveau jalon porteur d'une contrainte particulière et annoncée à l'avance, qui teste la solidité du *build*. *Pourquoi ça marche* : il donne un horizon concret aux décisions prises deux niveaux plus tôt.
* **Méta-progression horizontale vs verticale** : la progression *verticale* rend le joueur numériquement plus fort d'une *run* à l'autre (+1 place permanente) ; la progression *horizontale* élargit l'éventail des possibilités (nouveaux profils de départ, nouveaux outils tirables, défis) sans affaiblir le jeu. *Pourquoi ça marche* : l'horizontale nourrit la curiosité sur la durée sans jamais rendre les *runs* trop faciles.
* **Ascension / Chaleur (*Heat*)** : une échelle de modificateurs de difficulté cumulatifs ou modulaires que le joueur active volontairement après ses premières victoires (inspirée de *Slay the Spire* et *Hades*). *Pourquoi ça marche* : offre un plafond de maîtrise quasi illimité aux joueurs experts sans punir les nouveaux venus.

---

## 3. Les quatre tensions structurantes pour *Bouchon !*

Avant de concevoir des mécaniques, quatre tensions propres à *Bouchon !* doivent être tranchées explicitement : elles servent de boussole à toutes les idées qui suivent.

### Tension 1 : Où placer le hasard dans un jeu déterministe à information parfaite ?
* **Option écartée — le hasard *dans* les niveaux** (file cachée, arrivées aléatoires en cours de partie, effets probabilistes). On perdrait ce qui fait la singularité de *Bouchon !* : la lecture en profondeur de la file, la résolution par calcul exact, la validité du solveur et la possibilité d'expliquer proprement la défaite via la frise gagnable.
* **Direction retenue — 100 % du hasard *entre* les niveaux et à leur génération (*input randomness*).** Une fois un parking ouvert, tout est visible et 100 % déterministe. La variance d'une *run* vient de l'enchaînement des plateaux générés, des incidents annoncés, des choix de route, des tirages d'outils et des événements entre niveaux. Si un modificateur de « visibilité réduite de la file » est un jour tenté, il ne peut être qu'un contrat optionnel marginal, jamais la norme.

### Tension 2 : Que devient la garantie de résolubilité ?
Aujourd'hui, chaque niveau est prouvé résoluble par le solveur exact avec les places ouvertes et **sans bonus**. Avec des outils et malus de *run*, trois régimes de garantie sont possibles :
1. **Garantie « Socle pur » (à garder par défaut sur les niveaux ordinaires et boss)** : le niveau reste prouvé gagnable *sans aucun outil*, compte tenu des contraintes actives (ex. 4 places si malus « quai en travaux »). Les outils servent alors à **tenir le par**, **économiser sa marge d'erreur**, **remplir des contrats à risque** et **gagner des jetons**. Zéro risque de *run* mathématiquement impossible à cause d'un mauvais tirage.
2. **Garantie « Niveau à outil certifié » (ciblée et signalée)** : sur quelques niveaux précis identifiés avant lancement, le générateur prouve *à la fois* que le plateau est **insoluble sans outil** et **résoluble avec 1 usage d'un outil présent dans la trousse du joueur**. Cela redonne toute leur nécessité aux ressources rares sans jamais trahir l'équité.
3. **Solveur étendu pour les outils permanents simples** : des mécaniques compactes comme **le Banc** (1 couleur stockée = +1 octet d'état) ou **la Marche arrière** (retour d'un véhicule vide sur sa case d'origine libre) s'intègrent directement dans le modèle déterministe (≤ 128 cases, ≤ 120 véhicules, ≤ 8 places) si l'on souhaite aussi calibrer le par *avec* ces outils.

### Tension 3 : Comment rendre les ressources utiles à un joueur qui n'utilise jamais les bonus ?
En v0.3.1, deux forces dissuadent un joueur exigeant d'utiliser ses bonus :
* **le jeu le punit** (utiliser *+ Place* ou *Aimant* prive de ★★ et ★★★, et *Annuler* prive de ★★★) ;
* **la réserve persiste entre niveaux**, ce qui déclenche l'effet psychologique du consommable « trop précieux pour être gâché ».

Dans une *run*, on inverse exactement ces deux incitations :
1. **Ressources éphémères** : toute charge non dépensée à la fin de la *run* est perdue ; dépenser au bon moment fait partie de la maîtrise.
2. **Aucune honte ni pénalité d'étoiles** : les outils ne sont plus des « béquilles », mais le matériel réglementaire pour absorber des niveaux volontairement plus serrés (taux de victoire de l'anticipateur à 2 coups abaissé jusqu'à 0,25–0,35 en haut palier) et des **niveaux à outils**.

### Tension 4 : Comment faire cohabiter la *run* avec v0.3.1 ?
* **Campagne (60 niveaux × 4 difficultés)** : intacte, elle demeure l'école progressive et le terrain de perfectionnisme pur (chasse aux 3 étoiles sans bonus).
* **Mode Infini** : il constitue le socle technique direct du mode roguelike (génération à la volée, montée en difficulté). L'Infini classique peut subsister comme variante « Infini pur » ou devenir les « Prolongations » après victoire d'une *run*.
* **Étoiles et Boutique** : une *run* rapporte des étoiles selon les tranches franchies et le palier de difficulté, dépensables dans la boutique existante (cosmétiques + nouveaux profils de *run*). Les bonus achetés 6★ restent dédiés à la campagne.
* **Sauvegarde `nanoserde`** : ajout de champs optionnels avec valeurs par défaut (état de la *run* en cours pour reprendre à tout moment sur téléphone, palier maximal atteint, profils débloqués, historique du défi du jour, entrées du carnet).

---

## 4. Catalogue d'idées concrètes (G1 à G21)

### Famille 1 : La structure d'une *run*

#### G1. Le Service en trois tranches (Matin / Midi / Heure de pointe)
* **Description.** Une *run* compte 7 niveaux organisés en trois tranches horaires : Matin (2 niveaux + 1 pic), Midi (2 niveaux + 1 pic) et Heure de pointe finale (1 niveau boss). Entre deux tranches, une courte pause de régulation permet de souffler et de choisir un équipement. Une variante courte « Service de 5 » (2 + 2 + 1) reprend directement le format déjà envisagé pour des sessions de 10 à 12 minutes.
* **Pourquoi c'est intéressant.** Le découpage en courtes tranches avec jalons annoncés reprend l'architecture rythmique des petites campagnes bornées d'[*Into the Breach*](https://gdcvault.com/play/1026049/Into-the-Breach-Design) et des antes de [*Balatro*](https://www.deconstructoroffun.com/blog/how-do-you-find-and-scale-an-indie-hit-like-balatro), tout en prolongeant la courbe en dents de scie déjà efficace dans la campagne de *Bouchon !*.
* **Insertion & solveur.** S'appuie directement sur le générateur procédural du mode infini avec 3 paliers de paramètres (taille, couleurs, garages, groupes, barrières). **Simple** à modéliser ; **garantie de résolubilité conservée** à l'identique.
* **Coût estimé.** **S**.
* **Risque.** Si les tranches ne se distinguent que par « plus de voitures », la structure paraîtra cosmétique : chaque pic doit introduire une contrainte lisible (cf. G12).

#### G2. La Feuille de route à deux voies (Bifurcations pensées pour le portrait)
* **Description.** Plutôt qu'un grand graphe de nœuds minuscule sur téléphone, chaque étape entre deux niveaux affiche deux fiches de mission côte à côte : par exemple « Parking serré (4 quais, groupes) → +1 outil » contre « Double garage (5 quais, barrière) → +3 jetons ». Chaque fiche résume en 3 icônes le profil du niveau et sa récompense, avec un aperçu de la contrainte du prochain pic de tranche.
* **Pourquoi c'est intéressant.** C'est la transposition mobile du macro-choix proactif qui fait la force de [*Slay the Spire*](https://www.gdcvault.com/) : le joueur choisit ses batailles en fonction de ses outils en poche et de sa marge d'erreur, transformant la navigation en stratégie.
* **Insertion & solveur.** Le générateur crée deux profils contrastés ; on ne génère le parking complet qu'au choix du joueur (≤ 63 ms), ou les deux à l'avance en arrière-plan. **Simple** côté solveur ; **garantie conservée**.
* **Coût estimé.** **M** (interface lisible en portrait + règles de contraste entre les deux offres).
* **Risque.** Lisibilité si les fiches accumulent trop de texte : limiter chaque fiche à 3 pictogrammes + 1 récompense.

#### G3. Les Prolongations volontaires (« Heures sup' »)
* **Description.** Une fois l'Heure de pointe finale vaincue, le joueur remporte officiellement sa *run* (étoiles, déblocage du palier suivant) et reçoit un choix : **clore son service** ou continuer en « Heures sup' ». Dans ce mode prolongé, la difficulté continue de grimper niveau après niveau avec le même équipement de *run* jusqu'à la défaite, avec un record de niveaux enchaînés.
* **Pourquoi c'est intéressant.** Concilie une fin de partie nette et satisfaisante (15–20 min) avec le plaisir de pousser un *build* réussi jusqu'à ses limites, comme le mode sans fin post-victoire de [*Balatro*](https://www.deconstructoroffun.com/blog/how-do-you-find-and-scale-an-indie-hit-like-balatro), tout en offrant une évolution naturelle au mode infini existant.
* **Insertion & solveur.** Réutilise exactement la rampe de génération du mode infini. **Simple** côté solveur ; **garantie conservée** tant que le générateur trouve un plateau sous le budget de temps.
* **Coût estimé.** **S**.
* **Risque.** Essoufflement si les prolongations n'ont pas de paliers clairs : ajouter un incident supplémentaire tous les 2 niveaux.

#### G4. La Marge reportée (Continuité d'un niveau à l'autre)
* **Description.** La propreté de résolution d'un niveau se répercute sur le suivant : finir **au par ou sous le par** du solveur accorde un avantage léger au démarrage suivant (ex. +1 jeton de fluidité ou 1 charge de Banc gratuite), tandis que dépasser le par de 2 places ou plus pose un **cône de chantier temporaire** sur un quai (libéré dès que le premier véhicule part plein).
* **Pourquoi c'est intéressant.** Crée le lien « micro-décisions → conséquences macro » souligné dans les analyses d'[*Into the Breach*](https://gdcvault.com/play/1026049/Into-the-Breach-Design) : même sur un niveau facile, le joueur joue sérieusement pour soigner son par et préparer la suite.
* **Insertion & solveur.** Le cône temporaire équivaut à une barrière générique à $k=1$ (n'importe quelle couleur) sur une place d'attente. **Moyen** à modéliser si l'on veut que le solveur prouve la résolubilité *avec* le cône actif ; **garantie conservée** dès que cet état initial est passé au solveur.
* **Coût estimé.** **M**.
* **Risque.** Effet boule de neige négatif (*snowballing*) : un joueur déjà en difficulté perd une place au niveau suivant. À plafonner à 1 seul cône temporaire, levé dès le premier départ.

---

### Famille 2 : La progression dans la *run*

#### G5. Le Choix d'outillage de voirie (Draft déterministe entre niveaux)
* **Description.** Après chaque niveau ou tranche, le joueur choisit **1 outil ou consigne parmi 3** pour la durée de la *run*. Le catalogue réunit des mécaniques propres à *Bouchon !* — notamment **le Banc** (1 siège où asseoir la personne de tête), **la Marche arrière** (renvoyer au parking un véhicule garé vide), le **Départ anticipé** (faire partir une camionnette ou un bus auquel il ne manque qu'un siège, 1 fois par niveau) ou la **Voie prioritaire** (échanger l'ordre de 2 personnes en tête de file, 1 fois par niveau).
* **Pourquoi c'est intéressant.** Place le hasard d'entrée (*input randomness*, [Keith Burgun](https://www.gamedeveloper.com/design/randomness-and-game-design)) au moment où il crée le plus de variété : chaque *run* se joue avec une boîte à outils différente, à la manière des modificateurs de règles de [*Balatro*](https://www.deconstructoroffun.com/blog/how-do-you-find-and-scale-an-indie-hit-like-balatro) ou des pouvoirs de *Hoplite*.
* **Insertion & solveur.** Deux choix propres : soit le solveur garde la **garantie « socle pur »** (niveaux prouvés résolubles sans outil, les outils donnent de la marge et permettent le par/les contrats) — impact **Simple** ; soit on modélise un socle fixe d'outils (Banc, Marche arrière) dans le DFS pour calibrer les niveaux durs — impact **Moyen à Difficile** selon le nombre d'outils.
* **Coût estimé.** **M** (pour 8 à 10 outils sobres en garantie « socle pur ») à **L** (si tous sont simulés par le solveur).
* **Risque.** Complication des règles et surcharge visuelle en portrait : limiter un joueur à **3 emplacements d'outils actifs maximum** (en remplacer un si on en prend un 4e).

#### G6. La Trousse de service fermée et les Niveaux à outils certifiés
* **Description.** Fusionne les idées prévues « Service de 5 » et « niveaux à outils » : le joueur démarre sa *run* avec une **trousse de service** limitée (par exemple 1 Aimant, 1 + Place, 2 Annuler), indépendante de la campagne. En fin de tranche, certains niveaux marqués d'une icône clé sont des **niveaux à outils** : ils sont impossibles sans outil mais certifiés gagnables en dépensant exactement une charge de la trousse (ou un outil détenu).
* **Pourquoi c'est intéressant.** Résout frontalement le constat du joueur qui n'utilise jamais les bonus : inspiré de l'économie tendue de *Desktop Dungeons* et de la gestion de ressources de l'[interprétation de Berlin](https://www.roguebasin.com/index.php/Berlin_Interpretation), l'outil cesse d'être une aide facultative pour devenir un levier stratégique à économiser jusqu'au bon verrou.
* **Insertion & solveur.** Pour générer un « niveau à outil », le générateur garde un plateau qui **échoue** au solveur standard mais **réussit** au solveur autorisant 1 usage de l'outil ciblé (ex. +1 place ou 1 aimant). **Moyen** à modéliser ; **garantie redéfinie** en « prouvé résoluble avec 1 usage d'un outil possédé ».
* **Coût estimé.** **M**.
* **Risque.** Frustration si le joueur arrive sur un niveau à outil avec une trousse vide : soit le niveau à outil n'apparaît que sur une voie optionnelle à forte récompense (G2), soit le jeu garantit toujours une recharge accessible juste avant.

#### G7. L'Atelier de régulation (Boutique de *run* à jetons de fluidité)
* **Description.** Chaque victoire rapporte des **jetons de fluidité** (montant fixe + prime de par + prime de contrat). Aux pauses entre tranches, un petit atelier affiche exactement 3 offres sur un écran portrait : recharger un outil de trousse, ouvrir définitivement la 5e ou 6e place d'attente pour la *run*, améliorer un outil (ex. Banc de 1 à 2 sièges) ou réparer 1 point de Patience.
* **Pourquoi c'est intéressant.** Donne un rôle concret aux excédents de performance (jouer proprement pour s'acheter des marges) et offre un moment d'auto-diagnostic : repérer la faiblesse de sa *run* avant l'heure de pointe suivante, comme dans les boutiques de [*Slay the Spire*](https://www.gdcvault.com/) et *FTL*.
* **Insertion & solveur.** Les achats ne font qu'ajuster des compteurs de *run* (nombre de places ouvertes, charges, taille du banc) transmis au générateur du niveau suivant. **Simple** côté solveur ; **garantie conservée**.
* **Coût estimé.** **M**.
* **Risque.** Inflation de puissance en fin de *run* (*hollow run*) : limiter l'ouverture de places supplémentaires à 1 seule par *run* et garder des prix tendus pour forcer un vrai choix.

#### G8. Les Consignes combinables (Synergies de flux)
* **Description.** Plutôt que des bonus isolés, certaines consignes réagissent à des événements déjà présents dans *Bouchon !* — comme les départs en cascade qui déclenchent les klaxons. Exemples : *Élan de départ* (un départ en cascade de 2+ véhicules recharge le Banc ou rapporte +1 jeton), *Manœuvre propre* (utiliser la Marche arrière sur un véhicule vide libère gratuitement une barrière de 1 cran), ou *Grand format* (chaque bus parti plein ouvre temporairement une place supplémentaire pour 2 coups).
* **Pourquoi c'est intéressant.** C'est le principe d'émergence systémique au cœur de l'[interprétation de Berlin](https://www.roguebasin.com/index.php/Berlin_Interpretation) et des *Broughlikes* ([Mighty Vision](https://mightyvision.blogspot.com/)) : deux règles simples qui se répondent changent la façon dont le joueur lit le parking (il cherche soudain à provoquer des cascades de klaxons !).
* **Insertion & solveur.** Si les synergies portent surtout sur la recharge d'outils et les jetons, le solveur garde la **garantie « socle pur »** sans modification (**Simple**) ; si elles modifient la physique du plateau (barrière, place temporaire), l'impact passe à **Moyen**.
* **Coût estimé.** **M**.
* **Risque.** Effets en chaîne difficiles à anticiper mentalement : chaque synergie doit tenir en une phrase courte et s'afficher par un signal sonore/visuel clair lors de son déclenchement.

---

### Famille 3 : L'échec et le risque

#### G9. La Jauge de patience reliée à la frise « Reprendre là »
* **Description.** Au lieu d'une mort subite sur la moindre erreur, le joueur entame sa *run* avec **3 points de Patience** (2 en haut palier). En cas de défaite sur un niveau, *Bouchon !* affiche son écran habituel (cause éclairée + frise du dernier état gagnable) et propose de **« Reprendre là » pour 1 point de Patience** (ou de recommencer le niveau à zéro pour 1 Patience). S'il échoue à 0 Patience, le service s'arrête : fin de la *run*.
* **Pourquoi c'est intéressant.** Résout la principale friction des puzzle-roguelikes sur mobile (perdre 20 minutes sur un clic distrait dans le métro) tout en préservant une vraie tension de *permadeath*. De plus, elle transforme la frise d'explication existante en boucle d'apprentissage active : payer 1 Patience pour corriger *exactement* sa mauvaise bifurcation ancre la leçon.
* **Insertion & solveur.** Réutilise intégralement le mécanisme de frise gagnable et de « Reprendre là » déjà présent en v0.3.1. **Simple** côté solveur ; **garantie conservée**.
* **Coût estimé.** **S**.
* **Risque.** Rendre la *run* trop permissive : la Patience doit être rare à restaurer (coûteuse à l'atelier) et descendre à 2, voire 1 point dans les hauts paliers d'Affluence.

#### G10. Les Contrats à risque (« Pari sur soi-même »)
* **Description.** Avant de lancer un niveau, le joueur peut cocher **une clause facultative** pour gonfler sa récompense (jetons doublés, outil supplémentaire ou récupération de Patience) : ex. « Quai en travaux (-1 place ouverte) », « Objectif Par strict », « Sans outil de trousse » ou « Double groupe ». Le jeu indique immédiatement si la clause est active et valide.
* **Pourquoi c'est intéressant.** C'est la mécanique signature de *868-HACK* analysée par [Rock Paper Shotgun](https://www.rockpapershotgun.com/868-hack-review-pc) : le joueur jauge sa propre confiance et invite volontairement plus de danger. Quand il perd, il sait exactement quel pari l'a perdu.
* **Insertion & solveur.** Pour les clauses structurelles (« -1 place », « sans outil »), le solveur vérifie la résolubilité *avant* de proposer le contrat : aucun pari ne peut être piégé. **Simple** côté solveur ; **garantie conservée**.
* **Coût estimé.** **S**.
* **Risque.** Tentation d'ignorer les contrats par prudence excessive : les rendre attractifs en liant certains achats clés de l'atelier (G7) au surplus de jetons qu'ils procurent.

#### G11. L'Annuler rationné contre l'aperçu gratuit
* **Description.** En mode *run*, le bouton *Annuler* devient une ressource payante et rare (ex. 2 charges dans la trousse, ou 1 jeton par retour arrière), voire verrouillé sur les niveaux Heure de pointe. En contrepartie, l'ergonomie de **prévisualisation avant action** est renforcée : maintenir le doigt sur un véhicule montre non seulement son trajet, mais aussi quelles personnes de la file monteront immédiatement s'il sort.
* **Pourquoi c'est intéressant.** Dans les jeux déterministes à information parfaite (*Into the Breach*, *Hoplite*), la tension vient du fait qu'on s'engage sur son calcul — mais l'interface doit éliminer les erreurs purement mécaniques ou de lecture. Un *Annuler* rationné (analogue au *Reset Turn* unique par mission d'*Into the Breach*) redonne du poids à chaque tap.
* **Insertion & solveur.** Aucune incidence sur le générateur ni le solveur ; la prévisualisation d'embarquement exécute simplement un pas de simulation en lecture seule. **Simple** ; **garantie conservée**.
* **Coût estimé.** **S**.
* **Risque.** Frustration sur écran tactile en cas de faux tap accidentel : un léger geste de confirmation (ou l'aperçu au maintien relâché hors véhicule pour annuler le geste) protège contre l'erreur motrice sans brader la décision.

---

### Famille 4 : La variété

#### G12. Les Incidents de circulation (Modificateurs de niveau annoncés)
* **Description.** À partir de la deuxième tranche (et sur chaque pic), un niveau porte un **incident de circulation** affiché par un bandeau pictographique : *Chassé-croisé* (2 garages actifs), *Sortie de classe* (majorité de bus 10 places et groupes de 3), *Chantier de voirie* (1 place cadenassée dès le départ), *Péage strict* (double barrière de couleur) ou *File panachée* (mélange maximal de la file).
* **Pourquoi c'est intéressant.** Oblige le joueur à casser ses automatismes d'un niveau à l'autre, exactement comme les *Boss Blinds* de [*Balatro*](https://www.deconstructoroffun.com/blog/how-do-you-find-and-scale-an-indie-hit-like-balatro) : un outil génial en « Sortie de classe » (ex. Départ anticipé) ne résout pas « Péage strict ».
* **Insertion & solveur.** Presque tous ces incidents correspondent déjà aux paramètres natifs du générateur de *Bouchon !* (garages, groupes, barrières, mélange de file, places ouvertes). **Simple** côté solveur ; **garantie conservée**.
* **Coût estimé.** **S**.
* **Risque.** Combinaisons punitives impossibles à générer rapidement sur mobile : définir des tables d'incompatibilités simples entre incidents et garder un plafond de temps de génération.

#### G13. Les Imprévus de régulation (Dilemmes courts entre niveaux)
* **Description.** Une fois par tranche, un micro-événement sans bavardage propose un arbitrage à deux choix (plus un choix neutre « Passer ») : ex. *« Navette d'urgence : ajoutez une camionnette supplémentaire au prochain parking → gagnez un Aimant gratuit »* ou *« Heure creuse : échangez 1 point de Patience contre l'amélioration d'un outil »*.
* **Pourquoi c'est intéressant.** Introduit des moments de respiration narrative légère et des trocs asymétriques (court terme contre long terme), ressort classique de *FTL* et [*Slay the Spire*](https://www.gdcvault.com/) qui donne une mémoire singulière à chaque *run*.
* **Insertion & solveur.** Les effets ne font que modifier les paramètres de la *run* ou du niveau suivant avant sa génération. **Simple** ; **garantie conservée**.
* **Coût estimé.** **S**.
* **Risque.** Répétitivité si la banque d'imprévus est trop petite : démarrer avec 10 à 12 imprévus très distincts aux effets vraiment contrastés, puis enrichir progressivement.

#### G14. Le Service du jour et les Graines partagées
* **Description.** Chaque jour, une graine dérivée de la date génère une *run* identique pour tous (mêmes niveaux, mêmes routes, mêmes tirages d'outils, mêmes incidents), avec une **tentative officielle unique** (puis rejouable librement pour s'entraîner). Un code alphanumérique court (ex. `BOUCHON-7R4K`) permet aussi de rejouer ou de transmettre une *run* précise à un proche.
* **Pourquoi c'est intéressant.** Comme l'analyse [The Understated Genius of the Spelunky Daily Challenge (Game Developer)](https://www.gamedeveloper.com/design/the-understated-genius-of-the-i-spelunky-i-daily-challenge), l'unicité de la tentative quotidienne élève radicalement la concentration et transforme un jeu purement solo (sans serveur ni pub) en rituel quotidien comparable et partageable.
* **Insertion & solveur.** Le générateur Rust peut être piloté par un PRNG déterministe ensemencé par la date (`YYYY-MM-DD`). **Simple** ; **garantie conservée** (à condition de versionner la graine lors des évolutions du générateur).
* **Coût estimé.** **S**.
* **Risque.** Désynchronisation des graines entre versions du jeu : afficher un préfixe de version discret ou prévenir que le code de graine vaut pour la version courante.

---

### Famille 5 : La méta-progression et la coexistence

#### G15. Les Paliers d'Affluence (Difficulté graduée choisie par le joueur)
* **Description.** Gagner une *run* débloque le **Palier d'Affluence** suivant (de 1 à 12), chaque palier ajoutant une friction précise et lisible : Palier 1 = départ à 4 quais ouverts ; Palier 2 = 2 points de Patience au lieu de 3 ; Palier 3 = groupes de voyageurs dès la tranche 1 ; Palier 4 = au moins un niveau à outil en tranche 3 ; Palier 5 = incidents cumulés en heure de pointe ; Palier 6 = taux de victoire cible de l'anticipateur abaissé vers 0,30, etc. Le joueur choisit librement son palier au lancement.
* **Pourquoi c'est intéressant.** C'est le remède éprouvé contre le plafond de difficulté et les *hollow runs* : les systèmes d'Ascension ([*Slay the Spire*](https://www.gdcvault.com/)) et de Chaleur (*Hades*, discuté dans [GMTK](https://www.youtube.com/watch?v=G9FB5R4wVno)) répondent exactement au joueur adulte qui trouvait la v0.1 trop facile, en lui laissant doser son exigence sans jamais pénaliser les débutants.
* **Insertion & solveur.** Se traduit directement par des paramètres de génération et des bandes cibles mesurées par les **joueurs simulés** existants (hasard, glouton, anticipateur à 2 coups). **Simple à Moyen** ; **garantie conservée** (ou redéfinie pour les paliers imposant des niveaux à outils).
* **Coût estimé.** **M** (calibrage empirique des 12 paliers avec les joueurs simulés).
* **Risque.** Paliers qui ne font que frustrer (ex. tout rendre plus long) : chaque palier doit introduire une tension *tactique* distincte, pas de la répétition.

#### G16. Les Profils de régulateur (Méta-progression purement horizontale)
* **Description.** Au lieu d'acheter des bonus permanents qui faciliteraient le jeu, les victoires (ou des étoiles dans la boutique) débloquent **4 à 6 profils de départ** asymétriques : par exemple *Le Régulateur* (équilibré : 5 quais, trousse standard), *L'Agent de quai* (4 quais seulement, mais démarre avec **le Banc** permanent), *Le Manœuvrier* (démarre avec **la Marche arrière** et +2 jetons, mais 2 Patience) ou *Le Puriste* (aucun outil ni atelier, mais 6 quais et récompense d'étoiles majorée).
* **Pourquoi c'est intéressant.** Comme le démontre Mark Brown dans [Roguelikes, Persistency, and Progression](https://www.youtube.com/watch?v=G9FB5R4wVno), la méta-progression horizontale (à l'image des escouades d'[*Into the Breach*](https://gdcvault.com/play/1026049/Into-the-Breach-Design)) renouvelle la rejouabilité pendant des dizaines d'heures tout en gardant la victoire 100 % méritée par l'intelligence du joueur.
* **Insertion & solveur.** Chaque profil fixe simplement l'état initial de la *run* (places ouvertes, Patience, outil de départ). **Simple à Moyen** ; **garantie conservée**.
* **Coût estimé.** **M**.
* **Risque.** Un profil nettement supérieur aux autres qui éclipse le reste : vérifier l'équilibrage par des simulations automatiques et par la structure des contrats.

#### G17. Pont propre avec la Campagne, les Étoiles et la Sauvegarde mobile
* **Description.** Le mode roguelike (« Service ») prend place à côté de la Campagne et intègre le mode Infini (soit via les Prolongations G3, soit comme sous-mode « Infini pur »). Chaque tranche réussie et chaque victoire en *run* rapportent des **étoiles** versées dans la réserve commune, utilisables dans la boutique existante (cosmétiques + profils G16). L'état complet d'une *run* en cours est sauvegardé localement à chaque transition via `nanoserde` (champs ajoutés avec valeurs par défaut), permettant de fermer l'application après 1 niveau dans les transports et de reprendre exactement là où on en était.
* **Pourquoi c'est intéressant.** Respecte l'investissement déjà fait par le joueur (campagne, étoiles, cosmétiques) et respecte la réalité d'un jeu mobile en portrait : une *run* de 20 minutes doit pouvoir se jouer en quatre sessions de 5 minutes.
* **Insertion & solveur.** Aucun impact sur le solveur ni le générateur ; simple sérialisation de la structure `RunState` et de la graine. **Simple** ; **garantie inchangée**.
* **Coût estimé.** **M** (sérialisation robuste d'une *run* en cours + intégration UI).
* **Risque.** Économie d'étoiles trop généreuse qui vide vite la boutique : plafonner les étoiles d'une *run* (ex. 1★ par tranche + prime unique par nouveau palier d'Affluence franchi).

---

### Famille 6 : L'axe instructif intégré à la *run*

#### G18. L'Autopsie de bouchon (Nommer le phénomène d'échec)
* **Description.** Sur l'écran de défaite déjà existant (cause éclairée sur le plateau + frise du dernier état gagnable), le jeu ajoute un **diagnostic nommé en une ligne** identifiant le phénomène systémique en cause : *Blocage en tête de file* (un voyageur bloque toute la file derrière lui), *Interblocage de quais* (tampon saturé sans sortie possible), *Fragmentation de sièges* (les groupes restants ne tiennent plus dans les places libres) ou *Verrou de précédence* (une couleur nécessaire était piégée derrière un obstacle).
* **Pourquoi c'est intéressant.** Applique directement le principe de **transfert réflexif (*high-road transfer*)** de [Perkins et Salomon (1992)](https://www.researchgate.net/publication/2402396_Transfer_Of_Learning) : mettre un nom clair sur un blocage que le joueur vient de *ressentir* sur le plateau transforme une défaite ponctuelle en modèle mental conscient.
* **Insertion & solveur.** Le solveur connaît déjà la condition de défaite et le dernier état résoluble ; un petit classifieur déterministe détermine lequel des 4 à 5 archétypes s'applique. **Simple** ; **garantie inchangée**.
* **Coût estimé.** **S**.
* **Risque.** Jargon trop universitaire qui casse le ton « jouet » : garder des intitulés très concrets et visuels, le terme technique réel restant facultatif dans le Carnet (G19).

#### G19. Le Carnet de régulation (Micro-fiches facultatives sur la logistique réelle)
* **Description.** Lorsque le joueur rencontre ou déjoue pour la première fois un phénomène en *run* (ex. contourner un blocage en tête de file avec le Banc, gérer un flux de groupes sans fragmentation, libérer un goulot de barrière), une discrète notification débloque une **fiche de terrain** dans un Carnet consultable hors partie. Chaque fiche tient sur un écran portrait : un mini-schéma du plateau, l'heuristique utile dans *Bouchon !*, et 3 lignes sur son équivalent réel (quais de bus, files réseau, mémoire cache, logistique d'entrepôt).
* **Pourquoi c'est intéressant.** Réconcilie le refus du « jeu éducatif lourd » avec une vraie curiosité intellectuelle : le joueur apprend d'abord par l'action (principe d'évaluation et d'apprentissage furtifs de [Valerie Shute, 2013](https://doi.org/10.7551/mitpress/9589.001.0001)), puis satisfait sa curiosité *uniquement s'il ouvre le carnet*.
* **Insertion & solveur.** Déclenchement par simples drapeaux d'événements détectés en fin de coup ou de niveau, persistés dans la sauvegarde. **Simple** ; **garantie inchangée**.
* **Coût estimé.** **S**.
* **Risque.** Contenu rédigé en 6 langues : limiter le carnet à 8 à 10 fiches très concises pour maîtriser le coût de traduction.

#### G20. La Courbe d'occupation des quais et l'écart au « Par du solveur »
* **Description.** En fin de niveau (en format compact) et en bilan de fin de *run*, un mini-graphique en barres montre combien de quais étaient occupés à chaque coup, comparé à la ligne pointillée du **par minimal du solveur**. Un repère discret souligne le « coup de sur-stockage » où le joueur a sorti un véhicule trop tôt par rapport à l'arrivée de sa couleur dans la file.
* **Pourquoi c'est intéressant.** S'inspire des histogrammes post-niveau de *Zachtronics* et de la lisibilité de flux de *Mini Metro* : sans un mot de leçon, le joueur *voit* concrètement la différence entre un pilotage en flux tendu (juste-à-temps) et un engorgement prématuré de son tampon borné.
* **Insertion & solveur.** Le solveur calcule déjà le par ; enregistrer le vecteur d'occupation des places à chaque coup coûte quelques dizaines d'octets en mémoire. **Simple** ; **garantie inchangée**.
* **Coût estimé.** **S**.
* **Risque.** Surcharge de l'écran de victoire sur mobile : afficher une barre ultra-compacte (sparkline) cliquable pour voir le détail seulement si le joueur le souhaite.

#### G21. Les « Cas d'école » (Mini-runs thématiques ciblées)
* **Description.** En marge de la *run* libre, 4 à 5 mini-services de 5 niveaux isolent volontairement une compétence d'ordonnancement : *Flux tendu* (3 places ouvertes seulement : apprendre à ne rien sortir trop tôt), *Tête de file* (files hostiles + Banc obligatoire : casser le blocage en tête de file), *Puzzle de capacité* (groupes de 2/3 + bus de 10 : éviter la fragmentation / *bin packing*) et *Effet domino* (barrières en cascade : lire un graphe de dépendances).
* **Pourquoi c'est intéressant.** Met en œuvre le principe de **scaffolding** de James Paul Gee : isoler une seule mécanique systémique permet au cerveau de la maîtriser vite (transfert proche maximal, cohérent avec [Sala & Gobet, 2018](https://doi.org/10.1037/bul0000139)), puis de la réinvestir dans les *runs* classiques où tout se mélange.
* **Insertion & solveur.** Simples préréglages de paramètres du générateur, vérifiés par le solveur et étalonnés par les joueurs simulés. **Simple** ; **garantie conservée**.
* **Coût estimé.** **S**.
* **Risque.** Donner l'impression d'un tutoriel scolaire : les présenter comme des **défis spéciaux de régulation** gratifiés d'étoiles et d'un badge de maîtrise, accessibles à tout moment.

---

## 5. Direction d'ensemble : deux concepts de *run* et plan de construction par étapes

Plutôt qu'un catalogue éclaté, voici deux architectures complètes qui assemblent ces idées selon deux niveaux d'ambition, suivies d'une feuille de route incrémentale permettant de passer naturellement de la première à la seconde.

### 5.1 Concept A (recommandé en priorité) : « Le Service » — Puzzle-roguelike épuré (15–20 min)

**Philosophie.** Une *run* sobre, tendue et 100 % fidèle à l'ADN jouet et déterministe de *Bouchon !*. Aucun arbre de talents obscur, très peu de texte : toute la richesse vient de la **trousse fermée**, des **outils de terrain** (Banc, Marche arrière…), de la **jauge de Patience** et des **contrats à risque**.

**Idées assemblées.** G1 (3 tranches / 7 niveaux) + G5 (draft d'1 outil par tranche) + G6 (trousse fermée + 1 niveau à outil certifié en tranche 3) + G9 (3 Patience liées à « Reprendre là ») + G10 (contrats à risque) + G11 (Annuler rationné + aperçu enrichi) + G12 (incidents) + G14 (Service du jour) + G15 (Paliers d'Affluence) + G18 & G20 (Autopsie & sparkline d'occupation).

**Garantie de résolubilité.** Niveaux 1 à 5 et 7 garantis **socle pur** (résolubles sans outil, contrats compris). Niveau 6 garanti **niveau à outil certifié** (résoluble avec 1 charge de la trousse du joueur).

#### Une *run* minute par minute sur téléphone en portrait (18 minutes)
* **0:00 – 0:45 | Briefing de prise de service.** En haut de l'écran portrait : Palier d'Affluence choisi (ex. Affluence 3), **3 cœurs/sabliers de Patience**, **Trousse de départ** (1 Aimant, 1 + Place, 2 Annuler) et un aperçu des trois tranches (Matin → Midi → Heure de pointe). Le joueur tape « Démarrer ».
* **0:45 – 4:30 | Tranche 1 — Le Matin (niveaux 1 et 2).**
  * *Niveau 1* (6×7, 5 quais, 1 garage) : mise en jambes rapide (1 min 30). Avant de lancer, le joueur accepte le contrat « Objectif Par strict » : il surveille sa file, sort les voitures juste à temps et passe au par exact. En fin de niveau, la sparkline confirme qu'il n'a jamais dépassé 3 quais occupés.
  * *Niveau 2* (6×8, groupes de 2) : plus dense (2 min 15). Le joueur hésite avant un coup, maintient son doigt pour voir quels voyageurs montent, et évite un siège perdu.
* **4:30 – 5:15 | Pause de fin de Matin (Draft d'outil).** Trois cartes pictographiques apparaissent au centre de l'écran : **Le Banc** (1 place hors file), **La Marche arrière** (1 usage par niveau) ou **Départ anticipé**. Le joueur voit que le prochain pic annonce *File panachée* : il choisit **Le Banc**.
* **5:15 – 10:30 | Tranche 2 — Le Midi (niveaux 3, 4 et pic 5).**
  * *Niveau 3* : un voyageur rouge isolé bloque quatre bleus derrière lui. Le joueur l'assoit sur le Banc : cascade de deux voitures bleues et d'un bus, double coup de klaxon satisfaisant.
  * *Niveau 4* (incident *Chantier* : 4 quais ouverts) : le joueur se précipite sur un bus, sature ses 4 quais et déclenche la défaite. L'écran éclaire le blocage : **« Interblocage de quais »**, et la frise montre le coup 9 encore gagnable. Il dépense **1 Patience** (il lui en reste 2) pour **« Reprendre là »**, change l'ordre de sortie et gagne le niveau.
  * *Niveau 5 — Pic de Midi* (double garage + barrière de couleur) : il dépense 1 *Annuler* de trousse sur une lecture délicate mais garde son Aimant et son + Place intacts.
* **10:30 – 11:15 | Pause de fin de Midi (Draft + réassort).** Il choisit entre améliorer le Banc (2 sièges) ou prendre **La Marche arrière** + 1 recharge d'Annuler. Il choisit **La Marche arrière** parce que l'Heure de pointe finale affiche *Sortie de classe + Barrière*.
* **11:15 – 17:30 | Tranche 3 — L'Heure de pointe (niveaux 6 et 7).**
  * *Niveau 6 — Niveau à outil (icône clé)* : le joueur sait qu'il faudra investir une charge de trousse. Il calcule longtemps (3 min), constate qu'aucune séquence ne passe à 4 quais, ouvre sa 5e place avec **+ Place** au moment exact où deux groupes de 3 arrivent, et passe sans perdre de Patience.
  * *Niveau 7 — Heure de pointe finale* (7×9, double garage, groupes de 3, double barrière) : tension maximale (3 min 30). Il combine le Banc pour contourner un blocage en tête de file, la Marche arrière pour libérer un quai encombré par une voiture vide, et consomme son dernier **Aimant** sur le fil. Victoire !
* **17:30 – 18:00 | Bilan de service.** Résumé compact : courbe d'occupation moyenne contre le par, nombre d'outils utilisés, +3★ versées dans la boutique, déblocage d'Affluence 4, et une nouvelle fiche débloquée dans le Carnet (*« Briser un blocage en tête de file »*).

---

### 5.2 Concept B (évolution avancée) : « L'Expédition de régulation » — Roguelite à itinéraire et synergies (20–25 min)

**Philosophie.** Pousse le curseur plus loin vers le roguelite stratégique tout en restant 100 % lisible en portrait. Le joueur ne subit plus une ligne droite : il **choisit sa route**, gère une **économie de jetons de fluidité**, assemble des **synergies de consignes** et peut poursuivre en **Heures sup'**.

**Idées ajoutées au Concept A.** G2 (Feuille de route à deux voies) + G3 (Prolongations « Heures sup' ») + G4 (Marge reportée au par) + G7 (Atelier de régulation) + G8 (Consignes combinables) + G13 (Imprévus de régulation) + G16 (Profils de régulateur horizontaux).

#### Une *run* minute par minute sur téléphone en portrait (22 minutes)
* **0:00 – 1:00 | Choix du profil.** Le joueur choisit *L'Agent de quai* (4 quais ouverts, démarre avec le Banc, 3 Patience) au Palier d'Affluence 5.
* **1:00 – 7:00 | Tranche 1 (3 niveaux avec bifurcations).** Entre chaque niveau, deux fiches côte à côte : le joueur privilégie les missions étroites qui paient des **jetons de fluidité** parce que son Banc compense bien ses 4 quais. Il termine les niveaux 1 et 2 au par (G4 : bonus +1 jeton), mais dépasse le par au niveau 3 et démarre le niveau 4 avec 1 cône temporaire.
* **7:00 – 8:30 | Atelier de régulation & Imprévu.** Avec 6 jetons, il achète la consigne **Élan de départ** (chaque cascade de 2+ départs rapporte +1 jeton et vide le Banc) et décline la réparation de Patience. Un imprévu lui propose d'accepter un bus supplémentaire au niveau suivant contre une recharge d'Aimant : il accepte.
* **8:30 – 15:30 | Tranche 2 (3 niveaux + pic).** La synergie *Agent de quai + Banc + Élan de départ* change sa manière de jouer : il prépare délibérément des doubles départs simultanés pour enchaîner les jetons. À l'atelier suivant, il utilise son trésor pour ouvrir définitivement un **5e quai** avant la tranche finale.
* **15:30 – 21:30 | Tranche 3 (2 niveaux dont 1 niveau à outil + Heure de pointe finale).** Il choisit volontairement la voie du **niveau à outil** qui offre une double récompense, dépense son Aimant gagné lors de l'imprévu, puis affronte l'Heure de pointe finale en exploitant pleinement ses 5 quais et ses cascades.
* **21:30 – 22:00 | Victoire et choix.** Le service est validé (+4★, Affluence 6 débloquée). Satisfait de son *build* « cascades », il choisit soit de s'arrêter là, soit de lancer les **Heures sup'** (G3) pour tester son record dans le métro du soir.

---

### 5.3 Plan de construction par étapes (v0.4 → v0.7)

L'architecture actuelle de *Bouchon !* (Rust, générateur à rebours rapide, solveur exact, joueurs simulés, sauvegarde `nanoserde`) permet une montée en puissance en **quatre jalons autonomes**, chacun jouable et testable séparément.

| Étape | Version cible | Contenu livrable | Impact solveur & données | Validation avant passage à l'étape suivante |
| :--- | :--- | :--- | :--- | :--- |
| **Jalon 1 : Le socle mécanique** | **v0.4** | Implémenter **le Banc** et **la Marche arrière** ; créer le mode **Service de 5** (trousse fermée, 3 Patience liées à « Reprendre là », Annuler rationné) + **Service du jour** (G14). | Ajouter Banc (1 octet d'état) et Marche arrière dans le moteur + solveur ; ajouter champs `nanoserde` par défaut (`active_run`, `daily`). | Vérifier que le joueur utilise enfin ses ressources sur une série de 5 niveaux et que la génération reste < 100 ms sur mobile. |
| **Jalon 2 : Le Service complet (Concept A)** | **v0.5** | Passer aux **3 tranches / 7 niveaux** (G1), ajouter **incidents** (G12), **contrats à risque** (G10), **draft d'outils** (G5), **niveaux à outils certifiés** (G6), **Autopsie de bouchon** (G18) et **courbe d'occupation** (G20). | Ajouter la vérification « insoluble sans outil / soluble avec 1 outil » ; étalonner les tranches via les joueurs simulés. | Mesurer le temps moyen d'une *run* (cible 15–20 min), la lisibilité en portrait et le taux de victoire du joueur expert. |
| **Jalon 3 : Choix, Économie & Affluence (Concept B)** | **v0.6** | Introduire la **Feuille de route à 2 voies** (G2), **l'Atelier** (G7), les **synergies** (G8), les **Imprévus** (G13) et les **12 Paliers d'Affluence** (G15). | Calibrer chaque palier d'Affluence avec l'anticipateur à 2 coups (descendre de ~0,60 jusqu'à ~0,25–0,30). | S'assurer qu'aucune *run* ne devient ni impossible par tirage maudit ni trop facile par cumul d'achats. |
| **Jalon 4 : Méta horizontale & Axe instructif** | **v0.7** | Ajouter les **Profils de régulateur** (G16), les **Prolongations « Heures sup' »** (G3), le **Carnet de régulation** (G19), les **Cas d'école** (G21) et le pont complet avec la **boutique d'étoiles** (G17). | Drapeaux d'événements pédagogiques en sauvegarde locale + traduction des 8–10 micro-fiches dans les 6 langues. | Vérifier la rejouabilité sur 20+ *runs* et la clarté des fiches sans lourdeur éducative. |

---

## 6. L'axe instructif : ce que *Bouchon !* peut vraiment enseigner

### 6.1 Ce que l'on peut promettre honnêtement (et ce qu'il faut éviter)

Les résultats de [Sala et Gobet (2018](https://doi.org/10.1037/bul0000139), [2019)](https://doi.org/10.1016/j.tics.2018.10.004) invitent à la modestie : *Bouchon !* ne doit pas se présenter comme un « programme d'entraînement cérébral » censé augmenter la mémoire ou l'intelligence générale. En revanche, il peut exceller sur **trois apprentissages bien réels** :

1. **Mieux apprendre le jeu lui-même** (transfert proche immédiat) : comprendre *pourquoi* un coup au tour 4 a condamné le tour 12, au lieu de tâtonner.
2. **Acquérir des heuristiques transférables d'ordonnancement** (planifier à capacité bornée, différer un engagement, lire un ordre de dépendances), à condition de les **rendre visibles et nommables** (*high-road transfer*, [Perkins & Salomon, 1992](https://www.researchgate.net/publication/2402396_Transfer_Of_Learning)).
3. **Découvrir, par le jeu, des phénomènes réels de logistique, de files d'attente et d'informatique** qui régissent aussi bien une gare routière qu'un entrepôt ou un routeur réseau.

### 6.2 La science cachée sous le capot de *Bouchon !*

Sans rien inventer d'artificiel, les règles existantes de *Bouchon !* (plus le Banc et la Marche arrière) forment déjà une maquette jouet d'une précision remarquable pour cinq concepts classiques de recherche opérationnelle et d'informatique :

| Mécanique de *Bouchon !* | Concept réel sous-jacent | Lien concret et intuitif |
| :--- | :--- | :--- |
| **Un voyageur de tête sans véhicule bloque toute la file** ; **le Banc** le met de côté. | **[Blocage en tête de file (*Head-of-line blocking*)](https://en.wikipedia.org/wiki/Head-of-line_blocking)** | Même problème dans une file de caisse, un quai de bus ou un commutateur réseau : un seul élément non servable immobilise toute la queue derrière lui. Le Banc joue le rôle exact d'un tampon de contournement (*bypass buffer*). |
| **5 quais pleins + personne ne peut monter** ; **la Marche arrière** renvoie un véhicule vide. | **[Tampon borné & interblocage (conditions de Coffman)](https://en.wikipedia.org/wiki/Deadlock#Necessary_conditions)** | Quand une ressource limitée est entièrement retenue sans possibilité de libération (*no preemption*), le système se fige. La Marche arrière brise la non-préemption ; ne pas sortir un véhicule trop tôt applique le principe du juste-à-temps (*loi de Little* : limiter l'en-cours pour préserver le débit). |
| **La file complète est visible** : choisir quel véhicule sortir selon la distance de sa couleur dans la file. | **[Ordonnancement clairvoyant / gestion optimale de cache (Bélády)](https://en.wikipedia.org/wiki/Page_replacement_algorithm)** | Quand on connaît la séquence future des demandes, la stratégie optimale privilégie les éléments utiles le plus tôt et évite d'immobiliser un emplacement pour une demande lointaine. |
| **Groupes de 2 ou 3 + véhicules de 4, 6 ou 10 places** → défaite par **« siège perdu »**. | **Fragmentation et *Bin Packing*** | Empiler des blocs indivisibles dans des conteneurs de taille fixe laisse des restes inutilisables si l'on n'anticipe pas la parité et les combinaisons (comme le chargement d'un camion ou l'allocation mémoire). |
| **Voitures qui bloquent d'autres voitures + Barrières de couleur ($k$ départs)**. | **Ordonnancement sous contraintes de précédence (graphe DAG / chemin critique)** | Certaines tâches ne servent pas le besoin immédiat mais déverrouillent un goulot critique en aval : savoir distinguer un coup « utile maintenant » d'un coup « débloquant pour dans 5 tours ». |

### 6.3 Quatre règles d'or pour rester un vrai jeu (jamais un manuel)

1. **L'expérience précède toujours l'explication.** Le joueur *vit* d'abord un blocage en tête de file ou un siège perdu pendant sa *run* ; le nom du phénomène (G18) et la fiche du Carnet (G19) n'apparaissent qu'après coup, comme une révélation (« ah, c'est *ça* qui vient de m'arriver ! »).
2. **Zéro interruption, zéro quiz, zéro texte long.** En portrait sur téléphone, une leçon qui bloque l'écran tue le plaisir. L'Autopsie tient en **une ligne** ; la Courbe d'occupation (G20) tient en **un mini-graphique** ; le Carnet (G19) est **100 % facultatif**.
3. **Les outils eux-mêmes sont le cours.** Choisir entre *le Banc* (briser le blocage en tête de file), *la Marche arrière* (briser l'irréversibilité d'un tampon) ou *+ Place* (augmenter la capacité du tampon) fait manipuler par le doigt les trois leviers classiques de toute ingénierie des flux : **réordonner**, **libérer**, ou **élargir**.
4. **Le solveur comme tuteur silencieux.** *Bouchon !* dispose déjà d'un atout rarissime dans les jeux de puzzle : un solveur exact embarqué capable de calculer le par et le dernier état gagnable. L'exploiter pour montrer *où* le joueur a sur-stocké (G20) et *pourquoi* sa séquence s'est fermée (G18) fait du jeu un professeur bienveillant, objectif et infiniment patient — exactement dans l'esprit ludique et soigné du jeu.
