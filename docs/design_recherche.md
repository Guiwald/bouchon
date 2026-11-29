# Car jam + embarquement de foule : référence de design du genre

Ce document décrit le genre, pas un jeu : aucun niveau, visuel ni nom n'est repris. Marqueurs :
- **[S]** : sourcé (§8).
- **[A]** : analogie avec des match-3 ou tile monétisés, où les niveaux durs vendent des boosters. À adoucir sans paywall.
- **[R]** : recommandation raisonnée.

Aucune déconstruction publique de ce sous-genre précis n'a été trouvée (DoF, Naavik, GameRefinery), ni aucun article sur un générateur propre au genre. Les §4 et §5 sont donc surtout du [R], adossé à la littérature sur Sokoban, Rush Hour et le tri d'eau.

---

## 1. Boucle de jeu et règles canoniques

**Boucle** [S] (Drifted, AppMagic, fiches App Store) :
1. Le joueur touche une voiture.
2. Si le rayon devant elle est libre jusqu'au bord, elle sort et rejoint une place d'attente libre.
3. La foule, en file, monte dans les voitures garées de sa couleur, en commençant par la tête de file.
4. Une voiture pleine part et libère sa place.
5. On perd quand toutes les places sont prises et que la couleur de tête ne correspond à aucune voiture garée.

Un jeu de référence observé démarre avec 4 places, et on peut en débloquer d'autres. Les capacités y sont de 4 (voiture), 6 (minivan) et 10 (bus). Les flèches sont fixes, sans marche arrière. La file montre les 20 prochaines personnes, avec un compteur du reste. Il n'y a ni chrono ni limite de coups [S] (Drifted). Un guide consacré à un autre titre décrit 4 places, portées à 7 contre une pub [S] (Puzzle Challenge Hub).

**Ambiguïtés à trancher**, car les sources ne les tranchent pas [R] :
- **Tap sur une voiture bloquée** : elle avance, cogne et revient, sans coût ni changement d'état. C'est de l'information, pas une punition.
- **Aucune place libre** : le tap est refusé et la barre de places tremble.
- **Deux voitures garées de même couleur** : la plus ancienne se remplit d'abord, ce qui est prévisible et la fait partir plus vite.
- **Départ** : seulement quand la voiture est pleine. Un bus à moitié rempli monopolise donc une place [S].
- **Résolution** : la logique se résout d'abord sur la grille, cascades comprises, puis l'animation suit, sans bloquer les entrées. Un coup invalide ne démarre jamais d'animation de sortie [S] (dev.to).
- **Invariant** : pour chaque couleur, le nombre de personnes égale la somme des capacités de ses voitures.
- **Variante inversée, à ne pas confondre** : la foule est sur la grille et les bus arrivent en file [S] (FAQ Bus Jam).

**Variantes, par familles** [S] (FAQ Crowd Express, fiches App Store). Chacune ajoute un levier de design :
- **Véhicules longs (2 ou 3 cases)** : ils bloquent plus de rayons et retiennent leur place plus longtemps.
- **Garages ou tunnels** : un émetteur sort N voitures à la suite dès que sa case de sortie se libère. Ils ajoutent une dimension temporelle, avec un ordre visible ou caché.
- **Places verrouillées** : levier de marge.
- **Information cachée** : voiture « ? », file masquée, éléments qui recouvrent une couleur. On passe de la planification à la mémoire et au pari.
- **Verrous** : gel pendant N coups, chaîne levée après N départs, clé. Ils imposent un ordre.
- **Liens** : convoi, voitures collées. Ils obligent à réserver plusieurs places d'un coup.
- **Terrain** : cônes, murs, tapis roulant, voiture qui pivote. Ils façonnent les rayons de sortie.
- **Boosters** : annuler, place en plus, mélanger les couleurs du parking, trier la file, sortir n'importe quelle voiture, et en début de niveau retirer jusqu'à 3 voitures [S]. Chaque contrainte du jeu correspond à un booster qui la lève : *« The monetization just sells relief from those constraints »* (DoF).

## 2. Pourquoi c'est satisfaisant

- **Deux couches de décision.** La couche spatiale : quelle voiture est libre, et qu'est-ce qu'elle débloque. La couche temporelle : quelle couleur la file va réclamer bientôt. Le coup intéressant consiste à **investir une place** en garant une voiture inutile pour l'instant afin de déterrer la bonne [R].
- **Trois types de coups** [R] :
  - (a) évident : la voiture est libre et de la bonne couleur. Ces coups donnent le flow.
  - (b) investissement : garer un bloqueur.
  - (c) piège : une voiture libre dont la couleur ne servira que bien plus tard.
  - Un bon niveau compte surtout des (a), quelques (b), et 1 ou 2 (c) dans les pics.
- **Tension visible, lisibilité, clôture** [S] : les places se remplissent sous les yeux du joueur, et la défaite s'annonce plusieurs coups à l'avance, si bien qu'il s'en attribue la faute. Le but se comprend en une seconde. Chaque tap change le plateau, et les départs en cascade sont décrits comme « strangely satisfying ».
- **Near miss.** Le cas typique : une seule place libre, ou une seule couleur qui manque. Une étude sur Candy Crush trouve que les quasi-victoires donnent la plus forte envie de rejouer, mais aussi le plus de frustration ; la réplication de l'effet est discutée [S]. SayGames recommande des pics de tension contrôlés, où l'on croit perdre sans avoir perdu [S].
- **Pièges observés dans les avis joueurs** [S] : trop de hasard, niveaux infaisables sans booster, une seule solution possible, couleurs confondues, absence d'annulation.

## 3. Courbe de difficulté et rythme

**Forme de la courbe**
- **Montagnes russes** [S] (DoF, Gamigion) : la difficulté monte jusqu'à un niveau « hard » ou « super hard », puis un niveau facile sert de respiration.
- **Schéma classique** [A] (PocketGamer) : 5 à 10 niveaux de tutoriel, 10 à 15 faciles, puis des séries de 2 à 4 durs, chacune suivie d'une respiration.
- **Une cadence analysée** [A] (Royal Match, niveaux 1 à 100) : un niveau dur aux numéros en x5 et un super-dur en x9 à partir du niveau 60. Une nouvelle mécanique ouvre chaque monde, suivie de 2 à 3 plateaux d'apprentissage. Les boosters apparaissent aux niveaux 8, 14, 17 et 19.
- **Introduction des nouveautés** : dans le genre, une nouveauté arrive « tous les quelques niveaux » [S] (AppMagic).

**Cibles chiffrées**
- **Taux d'échec et essais** [S] (SayGames) : 50 % d'échec ≈ 2 essais en moyenne, 80 % ≈ 5, avec une longue traîne de joueurs à 10 à 20 essais.
- **Essais par niveau** [A] : la version monétisée vise 1 victoire pour 2 essais (facile) et 1 pour 8 à 10 (dur). La version amicale (Royal Match) tourne autour de 1,2 essai (normal), 1,6 (dur) et 2,5 (super-dur). **C'est l'échelle amicale qu'il faut viser pour un jeu perso** [R].
- **Taux de victoire en hyper-casual** [S] (Taxi Run) : moins de 50 %, trop dur ; 90 %, ennuyeux ; le bon réglage est entre 70 et 80 %.

**Règles de conduite**
- **King** [S] : un niveau dur doit rester court. Il faut mesurer le plaisir séparément de la difficulté, élaguer en continu les niveaux les moins plaisants, et ne pas concevoir pour la moyenne des joueurs.
- **Volume** [S] (SayGames) : environ 100 niveaux suffisent pour une première version.

**Durée d'un niveau** [R] : 20 à 40 s pour un tutoriel, 45 à 90 s en début de jeu, 1,5 à 2,5 min au milieu, 3 min au plus pour un pic, qu'on durcit par la marge et non par la longueur. Pour recouper [S] : une session match-3 de 3 à 6 min couvrait 2 ou 3 niveaux, et la première session d'un hybride à succès dure 20 à 30 min.

**Leviers de progression** [R], un seul nouveau à la fois : couleurs (de 2 à 6, plafond de 6 pour 5 places), voitures (de 2 à environ 25), grille (de 3×3 à 7×10 en portrait, 25 à 50 % de cases occupées), part de véhicules longs, marge sur les places (§4), profondeur de blocage, entrelacement des couleurs dans la file, information cachée.

## 4. Génération procédurale et solvabilité

**Modèle**
- **État** : masque des voitures encore au parking, index de chaque garage, contenu ordonné des places (couleur et capacité restante) et index de tête de file.
- **Transition** : envoyer une voiture libre vers une place libre, puis résoudre la cascade d'embarquement.

**Fait clé n° 1** [R] : avec les règles de base, et pour le parking seul (sans la file), le vidage est possible si et seulement si le graphe « A bloque B » est acyclique. A bloque B quand A occupe une case du rayon de sortie de B ; les voitures ne faisant que partir, l'arête dure tant que A reste au parking. Ce critère est nécessaire mais **pas suffisant** : déterrer une couleur oblige à garer ses bloqueurs, qui tiennent des places jusqu'à ce que leur couleur arrive en tête. La solvabilité dépend donc à la fois de l'ordre de sortie, de la file, du nombre de places et des capacités.

**Construction à rebours** (candidats) [R], inspirée de Sokoban et du tri d'eau [S] :
1. **Placer les voitures de la dernière à sortir à la première.** Chaque nouvelle voiture doit avoir son rayon libre des voitures déjà posées, mais peut se poser sur leur rayon, ce qui crée du blocage (un biais règle la profondeur). Le graphe est donc acyclique par construction, et l'ordre inverse de pose est un ordre de sortie valide.
2. **Colorer les voitures.** Les couleurs servies tôt vont au fond, dans les longues chaînes de blocage, pour corser.
3. **Construire la file en simulant un plan avec les vraies règles du moteur.** On envoie les voitures selon un ordre topologique. Après chaque envoi, on émet des paquets de 1 à k personnes pour des couleurs déjà garées, en gardant au plus S − m voitures garées en même temps (S : places ouvertes, m : marge visée). Le plan rejoué est un **témoin** de solvabilité.

**Mécaniques avancées** [R] :
- **Garage** : sa case et sa case de sortie sont traitées comme une voiture fixe. Ses voitures émises sont posées comme les autres, dans l'ordre inverse, leur sortie n'étant possible qu'après celle de la précédente. L'état du solveur porte déjà l'index de chaque garage.
- **Voiture enchaînée** : c'est une contrainte de précédence de plus (« pas avant N départs »).
- **Voiture mystère** : rien ne change pour la construction ni pour le solveur, qui connaît la vraie couleur. Seule l'équité se vérifie à part (voir plus bas).

**Vérification obligatoire** [R] : on rejoue le témoin dans le moteur du jeu, puis on lance un **solveur exhaustif**, seul garant fiable. Des générateurs à rebours produisent parfois des positions injouables [S] (Sokoban), un jeu commercial a déjà livré un niveau impossible [S], et la difficulté réelle est souvent bien plus basse que celle visée.

**Solveur** [R] :
- **Algorithme** : DFS avec table de transposition des états morts.
- **Ordre des coups** : couleur de tête, puis couleurs des K prochaines personnes, puis la voiture qui libère le plus de voisines.
- **Budget** : de 10⁵ à 10⁶ nœuds, au-delà de quoi le niveau est jeté. C'est ce budget qui protège de l'explosion combinatoire ; la taille réelle de l'espace d'états reste à mesurer sur nos niveaux.
- **Faisabilité** : l'énumération complète de Rush Hour 6×6 laisse penser qu'un calcul exhaustif hors ligne est réaliste [S] (Fogleman), mais la file et les places changent la donne.

**Détection d'impasse** (élagage, et échec doux en jeu) [R] :
- Situation : aucune voiture garée n'a la couleur de tête X, et il reste f places libres. Pour chaque voiture X du parking, on compte ses bloqueurs directs et indirects d'autres couleurs (sa fermeture).
- Si pour toutes les voitures X on a fermeture + 1 > f, la partie est perdue : ces bloqueurs ne peuvent embarquer personne tant que X est en tête.
- Avec les règles de base, le test ne donne jamais de faux positif, mais il ne voit pas toutes les impasses : l'absence d'alerte ne garantit pas que la partie reste gagnable.

**Doser la difficulté** (mesures données par le solveur) [R] :

| Mesure | Facile | Pic | Super-dur |
|---|---|---|---|
| Marge m = S − S_min (S_min : solveur lancé avec 1, 2… places) | ≥ 2 | 1 | 0 |
| Victoires d'un bot glouton sur 200 parties (il prend la couleur de tête, sinon la plus proche ; 10 % de coups au hasard) | ≥ 80 % | ~50 % | < 20 % |
| Profondeur de déterrage de la prochaine couleur | 0 à 1 | 2 | 3 et plus |

- **Autres leviers** : l'entrelacement de la file (de longues séries d'une couleur rendent le niveau facile, des paquets de 1 ou 2 avec 3 couleurs en cours le rendent dur), le décalage de capacité (un bus de 10 nourri au compte-gouttes monopolise une place), les leurres (voitures libres de couleurs tardives), et, hors ligne, la robustesse (part des coups qui restent gagnables à chaque étape).
- **Couleurs cachées** : seulement si m ≥ 1, vérifiées avec un bot qui ne voit que l'information visible.
- **Curation** : 50 à 200 candidats par emplacement, filtrés par ces mesures, puis triés à la main. Game Developer conclut que « l'intérêt » d'un niveau ne s'automatise pas [S].

## 5. Juice et feedback

**Mouvements** [R], sauf mention contraire :
- **Voiture bloquée** : elle avance jusqu'au contact (environ 0,12 s), s'écrase un peu, rebondit et revient (environ 0,2 s). Le bloqueur tressaille et se surligne. Son « tonk » sourd, vibration sèche.
- **Sortie** : accélération progressive, petite fumée, route périphérique sans collision, emboîtement dans la place avec un léger dépassement d'échelle. Un mouvement de base d'environ 0,35 s convient [S] (dev.to).
- **Embarquement** : les personnes sautent une à une, à 40 à 60 ms d'écart. Chaque montée allume une pastille de siège sur le toit et joue une note plus aiguë que la précédente. Une voiture pleine klaxonne et part ; la place se libère avec un « pop ». Les départs en cascade montent une gamme (combo).
- **Danger** : quand il ne reste qu'une place libre, le cadre des places pulse en orange et la musique est filtrée, jusqu'à ce que la pression retombe.
- **Haptique** : les embellissements vibrotactiles améliorent plaisir et immersion [S] (CHI 2021). Léger au tap, net au départ d'une voiture pleine, avec un réglage pour couper.

**Couleurs accessibles**
- **Ampleur** : 8 à 10 % des hommes perçoivent mal le rouge et le vert. La règle est de ne jamais porter une information par la seule couleur [S] (Game Accessibility Guidelines).
- **Palette** : partir d'Okabe-Ito (#E69F00, #56B4E9, #009E73, #F0E442, #0072B2, #D55E00, #CC79A7) et vérifier les écarts de luminance avec Color Oracle.
- **Forme en plus de la couleur** : chaque couleur reçoit une forme (rond, triangle, carré, étoile, cœur, losange), affichée sur le toit de la voiture et sur le chapeau des personnes, active par défaut.
- **Couleurs à séparer** : rouge et rose, vert et turquoise, deux bleus [S] (avis joueurs).

**Interface des places** : 5 cases ouvertes et 2 cadenassées avec leur condition d'ouverture ; capacité restante affichée sur chaque voiture garée (3/4) ; file des 12 à 20 prochaines personnes avec compteur, tête surlignée et flèche vers la place qu'elle va rejoindre ; flèches des voitures grandes et contrastées ; pas de surlignage des voitures libres, sauf en tutoriel ou en indice.

## 6. Onboarding

- **Jouer tout de suite** : on joue dès le premier écran, sans demande de notification avant la partie, critiquée par Gamigion. Pas de bloc de texte : main animée et trois mots au plus [S] (DoF, Supersonic).
- **Niveaux 1 à 3 entièrement guidés** [R] :
  - niveau 1 : une seule voiture jouable, la main dessus ;
  - niveau 2 : une voiture en bloque une autre, la main sur le bloqueur ;
  - niveau 3 : la couleur de tête est enterrée, et il faut garer un bloqueur, ce qui révèle à quoi servent les places.
- **Ensuite, la main se retire** : niveaux 4 et 5 en jeu libre avec une marge d'au moins 3.
- **Une notion à la fois** : l'interface apparaît au fil des mécaniques. Une seule notion nouvelle par niveau, avec son propre tutoriel. Dans un cas documenté, enchaîner les mécaniques trop vite a fait partir 60 % des joueurs pendant le tutoriel [S] (Supersonic).
- **Échec doux** [R] : un tutoriel ne peut pas être perdu. En cas d'échec, on montre la cause (tête surlignée, places pleines) et on propose une annulation gratuite ou un rejouer instantané, sans vies. La détection d'impasse (§4) prévient avant qu'on tape dans le vide. Après 3 échecs, on propose un indice ou une version avec une marge de +1, un ajustement que DoF regrette de voir si rare dans le genre [S].

## 7. Recommandation pour la v1

**Règles retenues** [R] :
- **Grille** : en portrait, 4 directions, longueur des véhicules dans l'axe de leur flèche.
- **Capacités** : 4 pour une voiture (1 case), 6 pour un fourgon (2 cases), 10 pour un bus (3 cases), alignées sur la référence observée.
- **Places** : 5 ouvertes et 2 verrouillées. Le genre démarre plutôt à 4 places, extensibles contre pub ou paiement (jusqu'à 7 dans un titre) [S]. Sans paywall, 5 places donnent un tampon plus confortable ; la difficulté vient alors du plateau et de la file, et les 2 places verrouillées deviennent une récompense ou un booster.
- **Autres règles** : celles tranchées au §1, sans chrono ni limite de coups.
- **Boosters gagnés en jouant** :
  - **Annuler** : en quantité généreuse, puisqu'il est réclamé dans les avis joueurs [S].
  - **Place +1** : ouvre une place verrouillée.
  - **Trier** : réordonne les 10 prochaines personnes selon les voitures garées.
  - **Mélanger** : permute les couleurs entre véhicules de même taille, ce qui préserve l'invariant.
  - **Grue** : sort n'importe quelle voiture.

**Campagne de 30 niveaux** : 5 places ouvertes partout, les 2 verrouillées visibles à partir du niveau 6. Véhicules notés P/F/B (petit, fourgon, bus) ; « pers. » est le nombre de personnes, égal à la somme des capacités, voitures des garages comprises ; m est la marge visée ; G est un garage qui émet 3 petites voitures.

| N° | Grille | Coul. | Véhicules P/F/B | Pers. | m | Rôle et nouveauté |
|---|---|---|---|---|---|---|
| 1 | 3×3 | 2 | 2/0/0 | 8 | 4 | Tutoriel : toucher une voiture qui sort |
| 2 | 4×4 | 2 | 4/0/0 | 16 | 4 | Tutoriel : blocage |
| 3 | 4×5 | 3 | 5/0/0 | 20 | 3 | Tutoriel : garer un bloqueur |
| 4 | 5×5 | 3 | 7/0/0 | 28 | 3 | Jeu libre |
| 5 | 5×6 | 3 | 9/0/0 | 36 | 2 | Petit pic |
| 6 | 5×6 | 3 | 8/0/0 | 32 | 3 | Respiration ; places verrouillées et Annuler |
| 7 | 5×6 | 4 | 10/0/0 | 40 | 2 | 4 couleurs |
| 8 | 5×6 | 3 | 7/2/0 | 40 | 3 | Fourgon |
| 9 | 6×7 | 4 | 8/3/0 | 50 | 2 | Pratique du fourgon ; Place +1 |
| 10 | 6×7 | 4 | 10/3/0 | 58 | 1 | **Dur** |
| 11 | 6×7 | 4 | 9/1/0 | 42 | 3 | Respiration |
| 12 | 6×7 | 4 | 9/2/0 | 48 | 2 | 3 cônes fixes |
| 13 | 6×8 | 5 | 12/2/0 | 60 | 2 | 5 couleurs ; Trier |
| 14 | 6×8 | 5 | 12/3/0 | 66 | 2 | Normal |
| 15 | 6×8 | 5 | 12/4/0 | 72 | 1 | **Dur** |
| 16 | 6×8 | 4 | 10/2/1 | 62 | 3 | Respiration ; bus |
| 17 | 6×8 | 5 | 10/3/2 | 78 | 2 | Pratique du bus |
| 18 | 7×8 | 5 | 12/3/2 | 86 | 2 | Normal |
| 19 | 6×8 | 4 | 10/2/0 + G | 64 | 2 | Garage, ordre visible |
| 20 | 7×9 | 5 | 12/4/2 | 92 | 0 | **Super-dur** |
| 21 | 6×8 | 4 | 10/2/0 | 52 | 3 | Respiration ; Mélanger |
| 22 | 7×9 | 5 | 10/3/1 + 2 G | 92 | 2 | Deux garages |
| 23 | 6×8 | 4 | 10/3/1 (3 « ? ») | 68 | 2 | Couleur mystère, révélée quand la voiture devient libre |
| 24 | 7×9 | 5 | 12/3/2 (5 « ? ») | 86 | 1 | Pratique du mystère |
| 25 | 7×9 | 6 | 14/4/2 | 100 | 1 | **Dur** ; 6 couleurs |
| 26 | 6×8 | 4 | 10/3/0 | 58 | 3 | Respiration ; voiture enchaînée (libre après N départs) |
| 27 | 7×9 | 6 | 13/4/2 | 96 | 2 | Mélange de mécaniques |
| 28 | 7×10 | 6 | 14/4/2 + G, « ? » | 112 | 1 | Combinaisons |
| 29 | 6×8 | 5 | 11/2/1 | 66 | 3 | Respiration ; Grue |
| 30 | 7×10 | 6 | 16/5/3 + G | 136 | 0 | **Super-dur final** |

Le tableau garde une densité de 22 à 51 % (niveau 30 : 36 cases sur 70, garage compris), 1 ou 2 niveaux de pratique après chaque nouveauté, et un pic environ tous les 5 niveaux, suivi d'une respiration.

**Mode infini** [R] :
- **Difficulté du niveau n** : d(n) = rampe lente + dent de scie, avec un pic tous les 5 niveaux et un plus gros tous les 10.
- **Paramètres tirés de d** : couleurs (3 à 6), voitures (12 à 26), part de véhicules longs, marge m (3 à 0), profondeur de blocage, et au plus 2 mécaniques par niveau, prises dans le pool déjà débloqué.
- **Plafond** : grille 7×10 ; au-delà, on varie les combinaisons plutôt que la taille.
- **Génération** : graine hash(n) pour la reproductibilité, calcul sur l'appareil en tâche de fond avec un budget de solveur, et repli sur un lot pré-généré et vérifié hors ligne. Après 3 échecs, on régénère avec une marge de +1.
- **Suivi** : on journalise essais et durée par niveau pour recalibrer les seuils du bot [S] (SayGames, King).

## 8. Sources

**Le genre et ses variantes**
- Drifted, critique de *Bus Parking Out* : 4 places au départ (d'autres à débloquer), capacités 4/6/10, file de 20 visibles, boosters Mélanger et Trier, ce qui satisfait ou frustre. https://www.drifted.com/bus-parking-out/
- FAQ Rollic, obstacles de *Crowd Express* (genre exact) : base des familles de variantes. https://rollic.helpshift.com/hc/en/26-crowd-express-boarding-puzzle/faq/590-what-are-the-obstacles/
- FAQ Rollic, obstacles de *Bus Jam* (variante inversée). https://rollic.helpshift.com/hc/en/13-bus-jam/faq/562-what-are-the-obstacles
- AppMagic, top hybrid-casual du 3e trimestre 2025 : boucle de *Crowd Express*, nouveautés tous les quelques niveaux, première session de 20 à 30 minutes. https://appmagic.rocks/blog/q3hybrid2025
- Fiches App Store de *Bus Escape* et *Crowd Express* : avis joueurs (couleurs confondues, annulation demandée, hasard, respirations appréciées). https://apps.apple.com/US/app/id6689516366 et https://apps.apple.com/us/app/-/id6477849277
- Puzzle Challenge Hub, guide (source faible) : 4 places portées à 7 contre une pub, boosters. https://puzzlechallengehub.com/recommendation/bus-jam-guide

**Analyses hybrid-casual**
- Deconstructor of Fun, *Hybridcasual puzzles* : montagnes russes, onboarding sans tutoriel, peu d'ajustement de difficulté. https://www.deconstructoroffun.com/blog/2025/2/3/hybridcasual-puzzles-expanding-the-puzzle-market
- Deconstructor of Fun, *The Screw Puzzle Gold Rush* : couplage contrainte-booster, tampon de places. https://www.deconstructoroffun.com/blog/the-screw-puzzle-gold-rush
- Gamigion, hybridcasual (https://www.gamigion.com/?p=13582) et critique de *Color Block Jam* (https://www.gamigion.com/?p=30530) : interface, demande de notification au lancement.

**Difficulté et rythme**
- SayGames : taux d'échec et essais, quasi-victoires, niveaux « trous noirs », environ 100 niveaux pour une première version. https://blog.say.games/posts/how-to-work-with-difficulty-in-hybrid-puzzles-so-players-dont-leave--but-stay-and-pay et https://www.pocketgamer.biz/how-saygames-uses-game-analytics-to-balance-difficulty-in-hybrid-puzzle-games/
- PocketGamer.biz, tendances match-3 : ancien et nouveau schéma de courbe. https://www.pocketgamer.biz/match-3-trends/
- Gamigion, *Royal Match* : cadence x5 et x9, essais par type de niveau, arrivée des boosters. https://www.gamigion.com/royal-match-level-design-insights/
- Game Developer, tests de niveaux de jeux tile : cibles d'essais. https://gamedeveloper.com/design/tile-games-level-design-best-practices-for-testing-like-a-pro
- Room 8, *Smart casual* : types de niveaux, tutoriels avec 1 à 3 mécaniques. https://room8studio.com/news/smart-casual-the-state-of-tile-puzzle-games-level-design-part-1/
- mobilegamer.biz, King : plaisir distinct de la difficulté, niveaux durs courts, élagage. https://mobilegamer.biz/how-king-defines-a-good-candy-crush-saga-level-and-why-it-constantly-prunes-the-bad-ones/
- PocketGamer.biz, *Taxi Run* : taux de victoire de 70 à 80 %. http://www.pocketgamer.biz/how-level-design-saved-the-game-with-a-20-r1/
- PocketGamer.biz, pourquoi les puzzles simples accrochent : du chaos à l'ordre, quasi-victoire. https://www.pocketgamer.biz/why-simple-puzzle-games-keep-players-hooked-and-how-to-advertise-them/
- Supersonic, premier contact (FTUE) : une mécanique à la fois, cas des 60 % de départs. https://supersonic.com/learn/blog/optimizing-ftue/
- Étude de Waterloo sur Candy Crush et nuance sur la réplication (résumé de recherche, non ouvert). https://uwspace.uwaterloo.ca/handle/10012/12522 et https://en.wikipedia.org/wiki/Near-miss_effect

**Génération et solveurs**
- dev.to, mécanique de parking dans Unity : grille d'abord, animations ensuite, niveaux en données. https://dev.to/unitysourcecode/building-a-parking-puzzle-in-unity-a-systems-breakdown-of-the-park-match-mechanic-2jpj
- Michael Fogleman, *Solving Rush Hour* : énumération exhaustive, longueur de solution comme mesure de difficulté. https://www.michaelfogleman.com/rush/
- abagames : construction à rebours façon Sokoban. https://abagames.github.io/joys-of-small-game-development-en/procedural/puzzle_level.html
- dev.to, générateur de Sokoban insoluble : le rebours ne suffit pas, il faut valider en BFS (résumé de recherche, non ouvert). https://dev.to/yurukusa/i-built-a-procedural-sokoban-generator-in-one-day-heres-why-it-kept-making-unsolvable-levels-5191
- Game Developer, *Simple mechanics, complex puzzle creation* (partie 4) : générer puis vérifier, curation humaine. https://www.gamedeveloper.com/design/simple-mechanics-complex-puzzle-creation-part-4-interesting-challenges
- Blog « Level 74 is impossible » : un niveau commercial de tri d'eau s'est révélé insoluble (résumé de recherche, non ouvert). https://filipre.github.io/posts/level-74-is-impossible/
- Kendra Creates, *Solving water sort* : solveur exhaustif. L'autrice soupçonne un niveau volontairement insoluble. https://kpendolino.github.io/KendraCreates/2022/04/18/solving_water_sort

**Accessibilité, haptique, juice**
- Game Accessibility Guidelines : prévalence, techniques, simulateurs. https://gameaccessibilityguidelines.com/ensure-no-essential-information-is-conveyed-by-a-fixed-colour-alone/
- Codes de la palette Okabe-Ito (résumé de recherche, non ouvert). https://conceptviz.app/blog/okabe-ito-palette-hex-codes-complete-reference
- Université de Waterloo, *Juicy Haptic Design* (CHI 2021) (résumé de recherche, non ouvert). https://uwaterloo.ca/haptic-experience-lab/projects/juicy-haptic-design-vibrotactile-embellishments-can-improve

**À voir, non lu**
- GDC 2025, Elyot Grant, *Designing 10,000 Puzzles* (PDF trop lourd à récupérer). https://media.gdcvault.com/gdc2025/Slides/Grant_Elyot_Designing+10%2C000+Puzzles.pdf
- GDC, King, *Level Design Saga*. https://gdcvault.com/play/1023799/contactUs
