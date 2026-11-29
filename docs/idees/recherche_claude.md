# Recherche « Claude » : idées de game design pour *Bouchon !*

Ce document répond au brief (`brief.md`). Il ne refait pas `design_recherche.md` : il cherche ailleurs.

**Ce que j'ai cherché.** Six pistes, toutes absentes de la recherche v0.1 :
- la mesure de la difficulté *humaine* dans les puzzles de transport (Rush Hour, Sokoban) ;
- la génération de puzzles sous contraintes ;
- la complexité des jeux de tri ;
- les puzzles à outils comptés ;
- les consommables et l'aversion à la perte ;
- les défis quotidiens, les métriques d'optimisation, la lisibilité, le son et l'haptique.

Les sources sont en fin de document, marquées « lu » ou « non ouvert ».

**Point de départ dans le code.** État au commit `4f99f5e` (v0.2.2) ; la v0.2.1 et la v0.2.2 ont été publiées pendant cette recherche.
- Les bonus se débloquent un par un, à 3, 7 et 12 victoires. Deux sont offerts au déblocage, puis un par victoire, avec une réserve de 5 au plus. Leur effet est décrit au déblocage, et un bonus de secours est proposé après une défaite.
- Le solveur ne joue jamais de bonus : chaque niveau est prouvé soluble sans eux.
- Les trois étoiles de fin sont décoratives : la sauvegarde ne garde qu'un booléen `done`.
- Il n'y a ni musique ni haptique. Les effets sonores sont synthétisés au démarrage.
- Un mode Expert existe : 4 places ouvertes et 3 cadenassées. L'anticipateur y gagne environ 0,43 de ses parties sur les niveaux normaux, et 0,21 à 0,25 sur les pics. L'idée 14 part de là.

**Travail en cours, non commité, observé dans l'arbre de travail.** Une autre session ajoute des étoiles réelles :
- **Les étoiles.** Une étoile si un bonus a servi, deux si le par est dépassé, trois sinon.
- **Le par.** `LevelDef::par`, calculé par le solveur, vaut le nombre minimal de places.
- **La boutique.** Un portefeuille d'étoiles sert à acheter des effets de victoire.
- **L'Expert.** Il s'ouvre à 45 étoiles.

Les idées 11 et 13 en tiennent compte.

**Grille de lecture « modèle ».** Pour chaque mécanique, je réponds à quatre questions, puis je donne un verdict (simple, moyen ou difficile) :
- **(a) État et clé.** Qu'ajoute-t-on à l'état et à la clé de mémoire des impasses ? Une horloge éventuelle se déduit-elle des véhicules restants ?
- **(b) Élagage exact.** La règle « couleur de tête sans véhicule garé ⇒ personne ne monte, les places ne font que se remplir » tient-elle encore ?
- **(c) Garantie du générateur.** Le graphe « A bloque B » reste-t-il sans cycle ? Une action réversible apparaît-elle ?
- **(d) Production.** À quelle étape du générateur la mécanique naît-elle : disposition, couleurs, plan témoin, ou après le plan ?

Les cibles s'expriment avec les mesures du projet, `lookahead_win` et `min_slots`. La leçon de la v0.1 reste le fil rouge : un humain qui réfléchit joue au moins aussi bien que l'anticipateur.

**Écarté car déjà dans `design_recherche.md`** :
- mécaniques : voiture mystère, file masquée, chaînes, gel, convois, cônes fixes, tapis ;
- bonus : Trier, Mélanger, Grue ;
- finitions : notes montantes, gamme des cascades, alarme de dernière place, haptique à trois niveaux, indice après 3 échecs.

Quand une idée en est voisine, je dis ce qu'elle ajoute.

## Vue d'ensemble

| N° | Idée | Famille | Modèle | Coût | Risque principal |
|---|---|---|---|---|---|
| 1 | Le banc | Mécanique | moyen | M | facilité si non recalibré |
| 2 | Barrières de couleur | Mécanique | moyen | M | lisibilité |
| 3 | Plaque tournante cadencée | Mécanique | moyen | M | blocage mutuel à signaler |
| 4 | Groupes de voyageurs | Mécanique | simple à moyen | M | siège perdu invisible |
| 5 | Taxi blanc | Mécanique | moyen | S–M | manque découvert tard |
| 6 | Covoiturage bicolore | Mécanique | moyen | M | lisibilité, daltonisme |
| 7 | Places typées | Mécanique | simple | S | faible |
| 8 | Chariots poussables | Mécanique | difficile | L | poussée par erreur |
| 9 | Leçon de bonus par nécessité | Progression | moyen | M | faible |
| 10 | Trousse rechargée | Progression | simple | S | facilité à mesurer |
| 11 | Étoiles à par, second par | Progression | simple | S | perfectionnisme |
| 12 | Bonus « Marche arrière » | Progression | simple à moyen | S–M | doublon avec Annuler |
| 13 | Carnet de maîtrise | Progression | simple | M | liste de corvées |
| 14 | Expert certifié, par paliers | Expert | moyen | M | frustration |
| 15 | Joueur simulé « humain » | Expert | moyen | M | temps de calcul |
| 16 | Défi du jour | Expert | simple | S–M | tirage trop dur |
| 17 | Histogramme local | Expert | simple | M | bots flatteurs |
| 18 | Niveaux à outils | Expert | moyen à difficile | M–L | moment obscur |
| 19 | Aperçu au doigt | Finition | simple | M | oracle trop fort |
| 20 | Point de non-retour | Finition | simple | M | spoiler |
| 21 | File en paquets et bilan | Finition | simple | S | faible |
| 22 | Musique conduite par le jeu | Finition | sans effet | M | fatigue sonore |
| 23 | Confort et sensations sobres | Finition | sans effet | S–M | encombrement |
| 24 | Indices gradués | Finition | simple | S–M | spoiler |

---

## 1. Mécaniques nouvelles

### 1. Le banc

**Description.** Un banc d'une place se trouve à côté de la tête de file. Toucher la personne de tête l'y assoit, et la file avance. La personne assise est servie en priorité dès qu'un véhicule garé de sa couleur a un siège libre. Tant qu'elle est assise, le banc est pris (pas d'échange) ; il se libère quand elle monte.

**Pourquoi.**
- **La file devient une décision.** Aujourd'hui, la file est une fatalité : on ne décide que du parking. Une réserve d'un seul élément suffit à transformer une suite imposée en suite planifiée. C'est le rôle de la réserve (« hold ») de Tetris, utilisable une fois par pièce et alliée à un aperçu des 5 pièces suivantes [S20].
- **Un nouveau levier de marge.** Dans les jeux de tri, le nombre de cases vides gouverne la solvabilité : Ito et al. bornent le nombre de cases vides qui rend toute partie soluble [S3]. Le banc est une case vide pour la file plutôt que pour le parking, donc un levier distinct des places.

**Insertion et modèle.** Un nouveau coup : « asseoir la tête ».
- (a) L'état et la clé gagnent un octet : la couleur assise, ou vide.
- (b) L'élagage casse tel quel, car une tête sans véhicule peut être assise. Quand le banc est vide, il faut tester aussi la personne suivante : deux couleurs au lieu d'une. La règle de défaite change de la même façon : places pleines et tête bloquée ne suffisent plus tant que le banc est libre, car l'asseoir reste un coup légal (`is_stuck` à adapter).
- (c) Pas de cycle : on ne rend jamais la personne à la file.
- (d) Le plan témoin peut se servir du banc pour tenir `hold` véhicules ouverts avec une place de moins. On garde les niveaux où `min_slots` avec banc est inférieur d'un cran à `min_slots` sans banc, pour que le banc compte.

Verdict : **moyen**.

**Coût.** M. **Risque.** La priorité du banc doit se lire : une flèche du banc vers le véhicule visé. Le jeu devient plus facile si les bandes ne sont pas recalibrées avec le banc.

### 2. Barrières de couleur

**Description.** Une case de la grille porte une barrière d'une couleur, avec un chiffre k (souvent 1). Elle coupe toutes les voies qui la traversent jusqu'à ce que k véhicules de sa couleur soient partis pleins, puis elle se lève pour de bon. Elle n'occupe aucune place d'attente et ne bouge jamais.

**Pourquoi.**
- **Elle soude les deux couches de décision : servir la file ouvre le parking.** La chaîne de la v0.1 compte n'importe quel départ et s'accroche à un véhicule. La barrière, elle, est colorée et spatiale : elle peut couper trois voies d'un coup. Elle pose un dilemme : servir le vert tôt pour ouvrir l'allée, au prix d'une place.
- **Une contrainte qui se comprend d'un regard.** Les barrières à durée et les aiguillages sont les outils propres aux mondes avancés de *Railbound* [S24]. Son auteur dit ne garder dans un niveau que ce qui sert [S14].

**Insertion et modèle.**
- (a) Rien à ajouter : le nombre de départs d'une couleur se déduit des véhicules restants et des places.
- (b) L'élagage reste exact, et devient même plus fort. Tant que la tête X n'a pas de véhicule garé, personne ne monte, donc personne ne part. Toute barrière fermée est donc un mur dans le calcul des bloqueurs de X.
- (c) Le graphe de blocage gagne des arêtes « à partir du k-ième départ de C ». Il reste sans cycle si une barrière C ne coupe pas la voie des k premiers véhicules C à partir.
- (d) La barrière se pose après le plan. On lit dans le témoin l'instant du k-ième départ C. On place la barrière sur une case vide qui ne coupe que des voies de véhicules sortant plus tard, puis on relance le solveur.

L'anticipateur à 2 coups ne voit pas venir l'ouverture : il faut s'attendre à une baisse de `lookahead_win`, à mesurer.

Verdict : **moyen**.

**Coût.** M. **Risque.** Lisibilité : il faut afficher le compteur et la forme sur la barrière, et hachurer les voies coupées. Frustration si les véhicules C sont eux-mêmes enfouis loin.

### 3. Plaque tournante cadencée

**Description.** Une case-plaque porte une voiture d'une case. Sa flèche tourne d'un quart de tour, dans le sens horaire, chaque fois qu'un véhicule quitte le parking. Une flèche fantôme montre l'orientation suivante. Le joueur choisit quand la sortir : maintenant, ou après un ou deux autres coups qui la feront pointer vers une allée libre.

**Pourquoi.**
- **Ce qui est nouveau.** La v0.1 citait une « voiture qui pivote » sans la définir. Ici, l'horloge est le nombre de sorties.
- **Le temps entre en jeu, gratuitement.** L'ordre des coups compte, pas seulement leur ensemble, et cela sans état ni chrono.
- **La technique plutôt que l'encombrement.** Le concepteur de *Puzzledorf*, un puzzle de poussée, recommande de faire monter la difficulté par des techniques nouvelles, pas en ajoutant des pièces [S13].

**Insertion et modèle.**
- (a) Rien à ajouter. L'orientation vaut (orientation de départ + nombre de sorties) mod 4. Le nombre de sorties vaut les véhicules du départ moins les véhicules restants.
- (b) Pour le calcul des bloqueurs, on prend l'orientation la plus favorable. L'élagage reste sûr (jamais de faux « perdu »), mais il est moins serré.
- (c) Une voiture sur plaque et un véhicule ordinaire peuvent se barrer la route l'un l'autre : la voie du véhicule traverse la plaque, et la voie actuelle de la voiture sur plaque traverse le véhicule. S'ils sont les derniers, rien ne sort, donc rien ne tourne. C'est un cycle de blocage, impossible avec les règles actuelles. Le solveur le voit ; le jeu doit l'annoncer.
- (d) Disposition à rebours : une voiture posée avec le rang de sortie i reçoit l'orientation qu'elle aura à ce rang. C'est cette voie-là qui doit être libre.

Verdict : **moyen**.

**Coût.** M. **Risque.** Lisibilité : la rotation peut surprendre, d'où un tic sonore et la flèche fantôme. Le blocage mutuel doit être signalé.

### 4. Groupes de voyageurs

**Description.** Dans la file, certaines personnes voyagent en groupe de 2 ou 3, de même couleur, signalé par une bulle « ×3 ». Un groupe monte d'un bloc dans le plus ancien véhicule garé de sa couleur qui a assez de sièges libres. Sinon, il attend en tête. Un véhicule ne part que plein.

**Pourquoi.** On ajoute un casse-tête de remplissage, quelle capacité garer pour quel groupe, sans un seul élément de plus sur la grille. Dans les jeux de tri, des règles de capacité aussi simples suffisent à rendre le problème NP-complet [S3].

Exemple, avec des verts [3, 3, 4] pour une camionnette (6 places) et une voiture (4 places) :
- **Camionnette d'abord** : tout tombe juste.
- **Voiture d'abord** : le premier groupe de 3 y laisse un siège que personne ne remplira jamais. Les deux véhicules tiennent alors leur place pour toujours.

**Insertion et modèle.**
- (a) Rien à ajouter : la clé contient déjà les passagers montés par place. La file devient une suite de groupes.
- (b) L'élagage reste exact s'il exige un véhicule X avec au moins g sièges libres, g étant la taille du groupe de tête. Un élagage supplémentaire devient possible : un véhicule dont les sièges restants ne peuvent plus être remplis exactement par les groupes restants de sa couleur bloque sa place pour toujours. C'est un petit calcul de somme de sous-ensemble.
- **Nouvelle règle de défaite.** Le moteur ne verrait pas cette impasse : `is_stuck` exige qu'aucune place ne soit libre, alors qu'un siège perdu laisse les autres places libres, et la partie ne finirait jamais. Il faut une règle explicite : la partie est perdue dès qu'un véhicule garé ne peut plus être rempli.
- (c) Aucune action réversible.
- (d) En écrivant la file, le plan témoin découpe chaque couleur en groupes qui remplissent exactement le véhicule qu'il vise. L'invariant « personnes = capacités » ne suffit plus : il faut aussi que les groupes s'emboîtent, ce que le témoin garantit.

Verdict : **simple à moyen**.

**Coût.** M. **Risque.** Le siège perdu paraîtra injuste s'il n'est pas montré. Afficher « 1 siège ne sera jamais rempli » dès que c'est prouvé.

### 5. Taxi blanc

**Description.** Un taxi sans couleur (une case, 4 places). La personne de tête monte dans le plus ancien véhicule de sa couleur ; s'il n'y en a aucun de garé, elle monte dans le taxi. Le niveau compte exactement 4 personnes « en trop », réparties entre les couleurs, que le taxi doit absorber.

**Pourquoi.** C'est un joker qui ne se joue pas n'importe quand :
- **Garé trop tôt**, il avale une personne dont le véhicule attendait encore au parking. Ce véhicule ne se remplira jamais.
- **Garé au bon moment**, il débloque une tête sans place.

C'est un problème de comptage, juste si l'on affiche le bilan par couleur (idée 21). Le générateur de *Skiddy*, décrit sur Game Developer, pose qu'une erreur doit être facile à commettre par inattention, pour que l'attention portée à chaque coup soit récompensée [S12]. Le taxi suit ce principe.

**Insertion et modèle.**
- (a) Une place peut contenir « joker » dans la clé ; rien d'autre.
- (b) L'élagage casse quand un taxi avec des sièges libres est garé ou peut l'être : il faut l'exclure dans ces cas. La règle de défaite change de la même façon.
- **Nouvelle règle de défaite.** Un véhicule à qui il manque une personne finit avec une file vide et une place encore libre : `is_stuck` ne le voit pas. Il faut ajouter : perdu si les personnes restantes d'une couleur ne suffisent plus à remplir ses véhicules.
- (c) Pas de cycle.
- (d) Aux étapes couleurs et plan, on choisit l'instant où le plan gare le taxi. On écrit à ce moment 4 personnes de couleurs absentes du parking, et on ajoute ces surplus aux comptes par couleur.

Verdict : **moyen**.

**Coût.** S à M. **Risque.** Injustice, car le manque n'apparaît que tard. À compenser par le bilan par couleur (idée 21) et l'aperçu (idée 19).

### 6. Covoiturage bicolore

**Description.** Une camionnette (3 + 3) ou un bus (5 + 5) est peint en deux moitiés, de deux couleurs et deux formes. Chaque moitié se remplit de sa couleur ; le véhicule part quand les deux sont pleines.

**Pourquoi.**
- **Un investissement à deux têtes.** Il tient une place jusqu'à ce que deux couleurs, souvent éloignées dans la file, aient été servies.
- **Jongler entre deux demandes.** Il faut suivre deux demandes à la fois. Le concepteur de *Puzzledorf* range le « jonglage » parmi les techniques qui font monter la difficulté sans encombrer [S13].
- **Rien à voir avec le convoi de la v0.1.** Le convoi lie deux véhicules ; ici, un seul véhicule demande deux files à surveiller.

**Insertion et modèle.**
- (a) Une place garde (couleur A, couleur B, gabarit, montés A, montés B) : la clé grossit d'un octet par place.
- (b) L'élagage reste exact, puisque la montée se fait par couleur. Un bicolore compte comme candidat pour ses deux couleurs.
- (c) Pas de cycle.
- (d) À l'étape couleurs, la seconde couleur est tirée parmi celles que le plan sert loin de la première, et le témoin écrit les deux moitiés.

On attend un `min_slots` plus haut à densité égale.

Verdict : **moyen**.

**Coût.** M. **Risque.** Lisibilité et daltonisme : deux formes sur un même véhicule, à tester en mode formes.

### 7. Places typées

**Description.** Parmi les places, certaines sont « courtes » : voitures seulement. Une camionnette ou un bus ne prend qu'une place normale ; sans place compatible, le coup est refusé comme aujourd'hui. Les voitures prennent d'abord une place courte.

**Pourquoi.**
- **Les places deviennent hétérogènes.** Garer une voiture ne coûte plus autant que garer un bus.
- **Un réglage fin.** La difficulté se règle avec `min_slots` par type, sans toucher au parking.
- **Une contrainte d'un seul matériau.** *Railbound* tire sa difficulté d'un stock limité de rails [S24]. Ici, on limite un gabarit plutôt que le nombre de places.

**Insertion et modèle.**
- (a) Les types sont fixés par niveau ; la clé compte les places libres par type.
- (b) L'élagage reste exact. Caser les bloqueurs de X devient une affectation, triviale parce que les types s'emboîtent : on place d'abord les véhicules longs dans les places normales.
- (c) Rien ne change.
- (d) Après le plan, on choisit quelles places sont courtes d'après le pic de véhicules longs du témoin, pour serrer.

Verdict : **simple**.

**Coût.** S. **Risque.** Faible. Un coup refusé doit dire pourquoi : la place courte clignote.

### 8. Chariots poussables

**Description.** Un chariot occupe une case. Quand un véhicule touché bute d'abord sur un chariot, il le pousse d'une case dans son sens, si la case suivante est libre. Poussé au-delà du bord, le chariot quitte le parking pour de bon. Le véhicule revient à sa place : le « cognement » devient un coup.

**Pourquoi.**
- **Ce qui est nouveau.** Les cônes de la v0.1 sont fixes ; ici, le terrain se modèle.
- **La profondeur des jeux de poussée.** On gagne des états sans retour, un ordre des poussées à trouver, un chariot à ranger dans un coin pour qu'il ne gêne plus.
- **La difficulté vient de la structure.** Jarušek et Pelánek trouvent que, dans les puzzles de transport à sens unique, la longueur de la solution explique mal la difficulté humaine. Ils l'attribuent à la structure de l'espace d'états, avec ses états morts [S1]. Les chariots ajoutent justement des états morts.

**Insertion et modèle.**
- (a) Les positions des chariots (4 au plus) entrent dans l'état et la clé.
- (b) Les chariots ne prennent pas de place d'attente : en les ignorant, l'élagage reste sûr.
- (c) **La garantie casse.** Des poussées opposées créent des cycles : la recherche en profondeur doit repérer les états déjà sur le chemin en cours. Un chariot coincé peut aussi bloquer un véhicule pour toujours.
- (d) La disposition à rebours ne sait pas poser les chariots. On les ajoute à un niveau déjà valide, et le solveur tranche. C'est la méthode des générateurs de Sokoban, qui garantissent la solvabilité en simulant des parties [S23].

Verdict : **difficile**.

**Coût.** L. **Risque.** Frustration en cas de poussée par erreur. Remèdes : Annuler gratuit pour les poussées, ou deux touches pour pousser.

---

## 2. Progression et bonus

**Constat.** La v0.2 fait déjà arriver les bonus un par un et les présente. Ce qui manque, c'est une raison de s'en servir :
- tous les niveaux sont prouvés solubles sans bonus ;
- un bonus en réserve est une chose qu'on a peur de perdre.

### 9. Leçon de bonus par nécessité

**Description.** Au déblocage d'un bonus, trois niveaux courts suivent :
1. **Introduction.** Le niveau est impossible sans le bonus et faisable avec un seul usage. Le bonus est offert pour l'occasion.
2. **Développement.** Le bonus sauve une situation tendue.
3. **Variation.** L'utiliser trop tôt est un piège : par exemple, l'Aimant avant d'avoir garé la bonne couleur.

La présentation passe par une animation de 2 s de l'effet plutôt que par du texte.

**Pourquoi.**
- **Le schéma de Nintendo.** Les niveaux de Nintendo suivent une structure en quatre temps : on introduit une mécanique, on la développe, une variation la fait employer autrement, puis on conclut [S19].
- **Apprendre sans texte.** Le studio de *Railbound* a supprimé tout texte, que personne ne lisait. Il rend son premier niveau impossible à rater, puis alterne introduction et renforcement [S14].
- **Montrer plutôt que décrire.** Dans *Into the Breach*, une courte animation explique bien mieux qu'une description [S6].
- **Le problème est déjà formalisé.** Générer des puzzles qui ne se résolvent qu'en mobilisant le concept visé : c'est le problème posé par Smith, Butler et Popović [S2].

**Insertion et modèle.** Ces niveaux **dérogent à la garantie « soluble sans bonus »**, ce qu'il faut documenter. Le solveur doit jouer les bonus comme des coups :
- **+ Place** ajoute une place ouverte.
- **Aimant** réordonne la file : c'est déterministe dans le moteur et l'invariant tient. Mais la clé, qui suppose une file fixe, doit alors inclure l'ordre de la file ; un hachage suffit.
- La clé ajoute aussi les charges restantes.

Génération : on garde les candidats insolubles sans bonus et résolus avec un seul bonus.

Verdict : **moyen**.

**Coût.** M. **Risque.** Faible, si le bonus est fourni par le niveau et non pris dans la réserve.

### 10. Trousse rechargée à chaque niveau

**Description.** Chaque niveau démarre avec une **charge gratuite** de chaque bonus débloqué, qui se remplit à chaque essai et ne se reporte pas. Annuler fait exception : illimité en Facile, 3 en Normal, 1 en Difficile et en Expert. Deux variantes :
- **A, trousse seule.** La réserve disparaît ; rien ne se gagne ni ne se perd d'un niveau à l'autre.
- **B, trousse + réserve.** On garde la réserve gagnée au fil des victoires, telle que la v0.2.1 vient de la livrer à la demande du joueur. La charge gratuite part en premier, et la réserve ne sert qu'au-delà.

Utiliser un bonus coûte des étoiles, puisque le schéma en cours limite à une étoile toute partie où un bonus a servi : c'est un choix, pas un sacrifice.

**Pourquoi.** C'est l'explication la plus probable du « je n'ai jamais utilisé un bonus ».
- **L'aversion à la perte.** Elle fait garder les consommables jusqu'à la fin du jeu. Les ressources qui se rechargent atténuent beaucoup ce réflexe, et les modes difficiles sont le bon endroit pour exiger leur usage [S8].
- **Un exemple qui marche.** *Into the Breach* accorde une seule remise à zéro du tour par combat, et une annulation illimitée des seuls déplacements [S7]. La ressource rare revient à chaque combat : on s'en sert.
- **Quelle variante ?** La variante B respecte le choix « bonus gagnés au fil des victoires » ; la variante A traite plus franchement la thésaurisation.

**Insertion et modèle.** Les règles, le solveur et le générateur ne changent pas : les niveaux restent solubles sans bonus. En revanche, le joueur dispose d'une place de marge par niveau.
- **Mesurer.** Calculer `lookahead_win` avec la trousse.
- **Ajuster si besoin.** Resserrer les bandes de Difficile.
- **Sauvegarde.** Variante A : la réserve disparaît, seuls les déblocages restent. Variante B : rien ne change.

Verdict : **simple**.

**Coût.** S. **Risque.** Le jeu devient peut-être plus facile : à mesurer. Ce n'est pas un système de vies, puisque la trousse se remplit à chaque essai.

### 11. Étoiles à par, avec un second par

**Description.** Le travail en cours (non commité) donne déjà aux étoiles un sens :
- ★ si un bonus a servi ;
- ★★ si le par est dépassé ;
- ★★★ sinon.

Le par y vaut `min_slots` exact, ce qui est le bon choix. Il reste un trou. Sur beaucoup de niveaux durs, `min_slots` égale déjà les places ouvertes : en moyenne 3,7 à 4,0 sur 5 en Difficile, 3,6 à 4,0 sur 4 en Expert. On ne peut alors pas dépasser le par, et ★★★ revient à « sans bonus ». Je propose un **second par** quand `min_slots` = places ouvertes : **l'occupation moyenne** des places (`mean_slots`) ne doit pas dépasser celle de la meilleure solution connue. Concrètement : ne pas rester plus longtemps que nécessaire avec les places pleines. Un trait discret sur la barre de places marque le par pendant la partie.

**Pourquoi.**
- **Une note calculée par le solveur.** Le générateur de *Skiddy* note chaque niveau par une suite de vérifications : pas d'impasse, combo toujours atteignable, nombre de coups parfait. Il ne garde que les niveaux bien notés [S12]. Ici, le solveur fournit déjà le par.
- **Un objectif secondaire sans chrono.** Il ne repose pas non plus sur un compte de coups, qui est fixe : un coup par véhicule.
- **Une raison de rejouer.** Les métriques secondaires de *SpaceChem* ont fait rejouer les puzzles déjà résolus pour en améliorer la solution [S15].

**Insertion et modèle.** Rien dans les règles. On stocke, à côté de `par`, la meilleure occupation moyenne trouvée par le solveur, calculée dans `genlevels` ou en tâche de fond pour l'infini. C'est une borne atteignable, pas un optimum prouvé : le joueur peut faire mieux, jamais être bloqué.

Verdict : **simple**.

**Coût.** S. **Risque.** Lassitude perfectionniste : lutter longtemps contre une difficulté fatigue, et la répétition aussi [S29]. Les étoiles ne doivent jamais bloquer la progression.

### 12. Bonus « Marche arrière »

**Description.** Ce nouveau bonus renvoie à sa case d'origine un véhicule garé **encore vide**, où personne n'est monté. Contrairement à Annuler, il défait un investissement ancien sans défaire ce qui a suivi. Il pourrait remplacer Annuler là où celui-ci devient illimité (en Facile, idée 10).

**Pourquoi.**
- **Une décision, pas un soulagement.** Les bonus de la v0.1 (Trier, Mélanger, Grue) vendent du soulagement. Celui-ci demande de trouver lequel des bloqueurs garés était l'erreur ; sans réflexion, il ne sert à rien.
- **Éviter le piège de la thésaurisation.** Un objet toujours le meilleur choix mais trop rare finit par ne jamais servir [S30]. La valeur de celui-ci dépend entièrement de la situation.
- **Toujours applicable.** La case d'origine reste libre, puisqu'aucun véhicule n'entre jamais dans une case. Exceptions : les voitures sorties d'un garage, et les chariots de l'idée 8.

**Insertion et modèle.** Le coup est réversible, mais la charge le borne (une par niveau). La clé ajoute la charge, et il n'y a pas de cycle tant que la charge est finie. Le bonus n'est pas compatible tel quel avec les horloges déduites du nombre de sorties (idées 2 et 3). Les niveaux restent prouvés sans bonus.

Verdict : **simple à moyen**.

**Coût.** S à M. **Risque.** S'il coexiste avec Annuler, il sera perçu comme un doublon.

### 13. Carnet de maîtrise

**Description.** Un carnet d'une trentaine de prouesses, chacune liée à une compétence. Exemples : gagner un pic à marge 0 sans bonus, faire partir 4 véhicules en cascade, finir au par exact, tenir 3 couleurs ouvertes à la fois. Les prouesses débloquent les paliers de l'Expert (idée 14), l'archive des défis du jour, des motifs de carrosserie et des klaxons. Pas de minuteur.

La boutique d'effets en cours, payée en étoiles, mesure le volume joué. Le carnet la complète : ses déblocages récompensent une compétence montrée, pas un total.

**Pourquoi.**
- **La progression comme récompense.** Zachtronics, le studio d'*Opus Magnum*, récompense peu ses joueurs : un peu d'histoire et l'accès au niveau suivant [S16].
- **Nommer une technique.** Une prouesse vaut quand elle met un nom sur une technique que le joueur vient de découvrir. C'est la boucle « apprendre une technique, puis la combiner » de *Puzzledorf* [S13].
- **Rien à vendre.** Sans monétisation, cette méta-progression récompense le jeu lui-même au lieu de le dénaturer.

**Insertion et modèle.** Hors règles : la détection passe par des compteurs dans `GameState`.

Verdict : **simple**.

**Coût.** M : un écran, des textes en 6 langues. **Risque.** L'effet liste de corvées : en garder peu, toutes atteignables.

---

## 3. Mode Expert et défis

### 14. Mode Expert certifié, par paliers

**Description.** L'Expert de la v0.2.2 resserre surtout les places (4 ouvertes) et vise un anticipateur bas. On peut le certifier et le prolonger, avec des critères stricts :
- **Marge.** Marge 0 sur les pics (`min_slots` égal aux 4 places ouvertes), sans compter sur les 3 places cadenassées.
- **Anticipateur.** `lookahead_win` entre 0,25 et 0,35 sur les niveaux normaux, plus bas sur les pics.
- **Étroitesse.** Élevée (idée 15).
- **Ressources.** Une trousse réduite à un Annuler.

Au-dessus viennent cinq paliers cumulatifs, chacun ajoutant une seule chose :

| Palier | Ajout |
|---|---|
| I | plus de + Place : les cadenas restent fermés |
| II | plus d'Annuler |
| III | groupes |
| IV | taxi blanc |
| V | barrières et plaques |

**Pourquoi.**
- **Régler sur l'humain.** La v0.1 l'a montré : un humain qui réfléchit joue au moins aussi bien que l'anticipateur. L'Expert doit donc être réglé sur lui, et pas sur le glouton.
- **Une contrainte à la fois.** Les défis quotidiens de *Slay the Spire* sont passés de 4 à 3 modificateurs, réécrits pour offrir des compromis plutôt que des punitions [S11]. D'où des paliers qui n'ajoutent jamais qu'une chose.

**Insertion et modèle.**
- **Génération.** Paramètres de `campaign_params` plus serrés que ceux de la v0.2.2 : plus de candidats par niveau (au-delà des 240 actuels), et un filtre d'étroitesse. La campagne est générée hors ligne.
- **Infini.** Le budget de 300 ms risque d'être dépassé : génération en tâche de fond, avec un lot de secours vérifié d'avance.
- **Information cachée.** Elle reste interdite à marge 0 (règle de la v0.1).

Verdict : **moyen**.

**Coût.** M. **Risque.** Frustration : garder les respirations, et la marge de + 1 après 3 échecs sauf au palier V.

### 15. Joueur simulé « humain » et mesure d'étroitesse

**Description.** Un quatrième joueur simulé, et deux mesures :
- **Le joueur.** À chaque pas, il choisit au hasard parmi les coups possibles, mais un coup qui garde la partie gagnable reçoit un bonus de poids B.
- **Impasses.** On compte, en moyenne, dans combien d'impasses il entre avant de gagner, autrement dit combien de fois il recommencerait.
- **Étroitesse.** C'est le nombre de moments, le long de la solution, où un seul des véhicules libres garde la partie gagnable.

**Pourquoi.**
- **Ce que disent les données.** Jarušek et Pelánek ont mesuré des joueurs réels sur trois puzzles de transport. Leur modèle mêle marche au hasard et marche optimale ; un coup qui rapproche du but y reçoit un bonus B, et le meilleur réglage tombe vers B ≈ 25 pour les trois puzzles [S1].
- **Le cas qui nous concerne.** Sur Rush Hour, où tout coup peut se défaire, la longueur de la plus courte solution prédit déjà bien la difficulté (corrélation de rang 0,90), et le modèle n'apporte rien. Sur Sokoban et le puzzle de remplacement, où l'on ne revient pas en arrière, la longueur prédit mal (0,41 et 0,21) et le modèle fait mieux (0,61 et 0,49). Les auteurs soupçonnent que le sens unique de l'espace d'états fait la différence. *Bouchon !* est à sens unique : aucun coup ne se défait sans bonus. C'est le cas où le modèle sert.
- **Ce que j'adapte.** Le « bonus aux coups qui gardent la partie gagnable » est mon adaptation. Ici, chaque coup retire un véhicule, donc tous rapprochent du but au sens de la distance ; c'est le fait de rester gagnable qui sépare les bons coups des mauvais.
- **Seule compte la zone explorée.** Bockholt et Zweig concluent que seule compte la partie de l'espace d'états que les humains explorent vraiment [S22].
- **Calibrer sur de vraies parties.** Kartal et al. calibrent leurs critères de difficulté sur une étude de joueurs [S23]. Ici, on peut calibrer B sur le journal local des essais et des durées du seul joueur.

**Insertion et modèle.** Aucun changement de règles.
- **Calcul.** Un appel court à `solve_state` par coup candidat. Trouver une solution est rapide sur nos niveaux, à peine plus de nœuds que de véhicules, mais prouver une impasse peut coûter plus : à mesurer. Un `Unknown` compte comme « ne sait pas ».
- **Où.** Hors ligne pour les campagnes ; une version allégée (10 parties) pour l'infini.
- **Usage.** Ce joueur complète ou remplace le filtre sur `lookahead_win`.

Verdict : **moyen**.

**Coût.** M. **Risque.** Aucun pour le joueur ; seulement du temps de calcul dans `genlevels`.

### 16. Défi du jour

**Description.** Un niveau par jour :
- **Le niveau.** Sa graine dérive de la date. Il est tiré de l'infini Difficile, avec 1 ou 2 modificateurs pris parmi les mécaniques débloquées.
- **Les modificateurs.** Chacun est présenté comme un compromis, par exemple « + 1 place, mais file visible sur 6 ».
- **Les essais.** Illimités : on note la réussite au premier essai et les étoiles.
- **L'archive.** Tous les jours passés restent jouables.
- **Le partage.** Un bouton copie un texte de partage sans spoiler.

**Pourquoi.**
- **Les deux règles communes.** Selon Game Developer, les défis quotidiens n'ont que deux règles partagées : une graine commune, qui change chaque jour. Le reste diverge : essai unique, ou essais libres dont on garde le meilleur [S10].
- **Pas de vies, pas d'attente.** Pour un jeu personnel, les essais libres et l'archive s'imposent.
- **Varier les modificateurs.** Jamais le même deux jours de suite, et 2 ou 3 au plus [S11].
- **Partager sans dévoiler.** *Wordle* doit beaucoup à un partage qui montre la forme d'une partie sans en dévoiler la solution [S25].
- **Le même niveau partout.** Le générateur donne le même résultat en natif et en WASM : un ami sur le web joue le même niveau.

**Insertion et modèle.** Le générateur existant, plus les modificateurs.

Verdict : **simple**.

**Coût.** S à M. **Risque.** Une combinaison de modificateurs trop dure. Le solveur la prouve soluble, l'anticipateur la mesure, et l'on rejette les tirages hors bande.

### 17. Histogramme local

**Description.** Après une victoire, une petite courbe situe la partie du joueur parmi des centaines de parties simulées gagnantes, sur deux ou trois axes :
- le pic de places ;
- le nombre d'investissements, c'est-à-dire de véhicules garés où personne n'est monté aussitôt ;
- les bonus utilisés.

Par exemple : « ton pic : 3 places ; 85 % des parties gagnantes en ont eu besoin de 4 ».

**Pourquoi.**
- **Un modèle qui a fait ses preuves.** Les histogrammes de *SpaceChem*, un jeu de programmation, ont remplacé les classements mondiaux. Ils évitent la triche et le découragement d'un rang, et ont poussé beaucoup de joueurs à rejouer [S15].
- **Des axes en conflit.** Les métriques de *SpaceChem* se contredisent, ce qui disperse les scores.
- **Pas besoin de serveur.** Les joueurs simulés tiennent lieu de population.

**Insertion et modèle.** `difficulty()` joue déjà 120 parties par joueur simulé. On garde la distribution des parties gagnées, en quelques tranches : dans le JSON des campagnes, ou calculée en tâche de fond pour l'infini.

Verdict : **simple**.

**Coût.** M. **Risque.** Les bots jouent moins bien qu'un humain, donc l'histogramme flatte : ancrer l'axe sur l'optimum du solveur, `min_slots`.

### 18. Niveaux à outils

**Description.** Une série Expert de petits plateaux (5×6 à 6×7), livrés avec une trousse imposée, par exemple une + Place et un Aimant. Chaque bonus y est nécessaire, et la fenêtre où l'utiliser est étroite. Les bonus cessent d'être un secours pour devenir les pièces du puzzle.

**Pourquoi.**
- **Des outils comptés.** Dans *Lemmings*, le nombre de compétences par niveau est limité et leur effet est temporaire, ce qui oblige à planifier [S4].
- **Exiger le concept dans toute solution.** Smith et al. montrent comment imposer que **toute** solution passe par un concept donné, au lieu de vérifier quelques parties [S2]. Ici, cela se traduit ainsi : sans l'un des bonus, le niveau est insoluble.

**Insertion et modèle.** Même modélisation des bonus que l'idée 9, avec le même écart à la garantie, à documenter.
- **Génération par rejet.** On garde les candidats tels que `min_slots` vaut les places ouvertes + 1, solubles avec la trousse, et insolubles dès qu'on retire n'importe lequel des bonus.
- **Fenêtre étroite.** On peut viser au plus 2 moments où l'usage d'un bonus garde le niveau gagnable.

Verdict : **moyen à difficile**.

**Coût.** M à L. **Risque.** Frustration si le bon moment est obscur. Réserver la série à ceux qui ont fait les leçons (idée 9).

---

## 4. Finitions

### 19. Aperçu au doigt

**Description.** Un appui long sur un véhicule montre, sans jouer :
- sa trajectoire jusqu'au bord ;
- la place qu'il prendra ;
- les sièges qui se rempliront aussitôt.

En Facile et en Normal, un liseré rouge s'ajoute si le coup mène à une impasse prouvée (`solve_state` avec un petit budget ; sans réponse, rien ne s'affiche). On relâche hors du véhicule pour annuler.

**Pourquoi.**
- **Voir avant d'agir.** Montrer les conséquences avant de s'engager est la base d'*Into the Breach* : chaque unité y montre ce qu'elle fera avant d'agir. Justin Ma (Subset Games) en résume la règle : « we would sacrifice cool ideas for the sake of clarity every time » [S6].
- **Ce qui est nouveau.** La v0.1 prévoyait seulement une flèche de la tête vers sa place ; ici, c'est tout le coup qui se prévisualise.

**Insertion et modèle.** Un coup simulé sur une copie de `GameState`. Le liseré rouge s'appuie sur `solve_state`. Prouver une impasse a un coût à mesurer sur téléphone ; un `Unknown` n'affiche rien.

Verdict : **simple**.

**Coût.** M. **Risque.** L'oracle d'impasse facilite trop. Le couper en Difficile et en Expert, et n'y garder que la trajectoire et la place.

### 20. Point de non-retour

**Description.**
- **Après une défaite.** Le jeu retrouve le dernier état encore gagnable, par dichotomie sur l'historique avec `solve_state` : environ 6 appels pour 40 coups. Il le marque sur une frise (« tu pouvais encore gagner 3 coups plus tôt »).
- **Reprendre là.** Le bouton est gratuit en Facile et en Normal. En Difficile et en Expert, il coûte une charge d'Annuler, ou bien seule la frise s'affiche. Sinon, il contournerait la limite d'Annuler (idée 10) et l'oracle coupé dans ces modes (idée 19).
- **Après une victoire en Expert.** Il signale les décisions clés, c'est-à-dire les moments étroits (idée 15).

**Pourquoi.**
- **Mesurer chaque coup.** Lichess, un site d'échecs, mesure la précision de chaque coup par la baisse des chances de gain qu'il provoque [S18]. C'est ce qui permet d'apprendre de ses erreurs.
- **Une erreur sans retour.** Jarušek et Pelánek modélisent explicitement les états morts des puzzles à sens unique, ceux d'où l'on ne peut plus gagner [S1]. *Bouchon !* en est un : une erreur ne s'y rattrape pas sans bonus.
- **Recommencer pour apprendre.** Le concepteur de *Puzzledorf* voit le recommencement comme une partie de la boucle d'apprentissage : après un échec, on aperçoit une autre piste et on retente [S13].
- **Le solveur dit ce que le joueur devinait.** Ici, le solveur désigne l'instant au lieu de le laisser chercher.

**Insertion et modèle.**
- **L'historique.** On rejoue celui que tient Annuler, ou une simple liste de coups. Si le budget est épuisé (`Unknown`), le jeu le dit. Le coût d'une preuve d'impasse reste à mesurer.
- **La dichotomie.** Elle suppose qu'une partie perdue le reste, ce qui est vrai sans bonus. Si + Place ou l'Aimant ont servi en cours de partie, un état postérieur peut redevenir gagnable : il faut alors parcourir l'historique état par état, chacun avec les bonus déjà utilisés à ce moment-là.

Verdict : **simple**.

**Coût.** M. **Risque.** Le spoiler : n'afficher que l'instant, pas le bon coup. L'indice reste à part.

### 21. File en paquets et bilan par couleur

**Description.**
- **La file en blocs.** Au-delà des 4 premières personnes, la file se dessine en blocs de couleur, dans l'ordre (« ●×4 ▲×2 »).
- **Le bilan par couleur.** Un bandeau donne, pour chaque couleur, les personnes restantes face aux sièges disponibles, garés et au parking. Par exemple, « ● 12 / 12, ▲ 9 / 8 » révèle d'un coup d'œil un surplus (taxi blanc) ou un siège perdu (groupes).

**Pourquoi.**
- **La mémoire de travail.** Elle tient environ 4 morceaux, pas 7 [S5]. Vingt personnes affichées une à une, c'est vingt morceaux ; cinq blocs, c'en est cinq.
- **Un aperçu court suffit.** Dans Tetris, voir les 5 prochaines pièces suffit pour planifier [S20].
- **Ce qui est nouveau.** La v0.1 montrait 12 à 20 personnes et un compteur global ; le regroupement et le bilan sont nouveaux.

**Insertion et modèle.** Affichage seul.

Verdict : **simple**.

**Coût.** S. **Risque.** Faible. Garder l'ordre exact à l'intérieur des blocs.

### 22. Musique conduite par le jeu

**Description.** Pas de morceau de fond : c'est la partie qui joue la musique.
- **Le rythme.** Les sons d'embarquement sont calés sur une pulsation.
- **L'harmonie.** Ils suivent une suite d'accords qui avance à chaque départ ; chaque nouvel accord garde des notes communes avec le précédent.
- **Les couches.** Une couche s'ajoute par couleur en cours.
- **La fin.** Le départ du dernier véhicule passe au ralenti une demi-seconde, puis une courte fanfare retentit.

**Pourquoi.**
- **Le jeu comme chef d'orchestre.** Dans *Mini Motorways*, un jeu de routes minimaliste, l'état de la partie dirige la musique. Les accords s'y enchaînent par notes communes, et les sons du joueur sont accordés à l'harmonie du moment. Seuls les klaxons, volontairement un peu faux, signalent l'embouteillage [S9].
- **Un final mémorable.** Dans *Peggle*, un jeu de billes, le final ralenti sur l'*Hymne à la joie* est né d'un empilement d'effets. L'équipe l'a gardé parce qu'elle le trouvait de plus en plus gratifiant [S21].
- **Ce qui est nouveau.** La v0.1 prévoyait des notes montantes ; ici, c'est tout un système harmonique.

**Insertion et modèle.** Hors règles. Les effets sont déjà synthétisés au démarrage, sans fichier audio : il faut pré-synthétiser les notes de chaque accord et une file de sons calée sur la pulsation. Aucun effet sur le modèle.

**Coût.** M. **Risque.** Fatigue sonore : prévoir un réglage séparé pour la musique.

### 23. Confort et sensations sobres

**Description.**
- **Vitesse** : animations ×1 ou ×2.
- **Saisie d'avance** : on peut toucher le véhicule suivant pendant une animation, puisque le moteur est déjà instantané.
- **Mouvement réduit** : ni écrasement ni rebond.
- **Haptique** : des clics de 10 à 20 ms, d'intensité croissante du toucher à l'embarquement, puis au départ et à la victoire ; jamais de vibration longue.
- **Traces** : de légères marques de pneus restent quelques secondes sur les cases quittées.

**Pourquoi.**
- **Les règles d'Android sont claires** [S17] :
  - moins, c'est mieux ;
  - la force suit l'importance de l'événement et faiblit avec sa fréquence ;
  - mieux vaut aucune vibration qu'une vibration bourdonnante ;
  - l'haptique se conçoit avec le son et l'image.
- **Les leviers du « juice ».** Les deux conférences fondatrices sur le sujet comptent l'animation interpolée et la permanence des traces parmi les leviers qui rendent un jeu vivant [S27, S28].
- **Ce qui est nouveau.** La v0.1 décrivait des niveaux d'haptique, mais le code n'en contient encore aucune.

**Insertion et modèle.** Hors règles. L'haptique est à brancher côté Android ; il n'y en a pas sur le web. Aucun effet sur le modèle.

**Coût.** S à M. **Risque.** Les traces encombrent : il faut les estomper.

### 24. Indices gradués

**Description.** Le bouton d'indice donne trois niveaux, dans l'ordre :
1. la couleur à déterrer ;
2. le véhicule à libérer d'abord, c'est-à-dire la racine de ses bloqueurs ;
3. le coup, comme aujourd'hui.

L'indice est gratuit en Facile, coûte une charge de trousse en Normal et n'existe pas en Expert. Le jeu note localement, par niveau, le niveau d'indice atteint.

**Pourquoi.**
- **L'indice qui se précise.** Dans la série *Professeur Layton*, les indices se débloquent dans l'ordre, du plus vague jusqu'au « super indice » qui donne presque la réponse [S26].
- **Un signal pour élaguer.** Les concepteurs de salles d'évasion jugent qu'une énigme qui réclame le même indice une fois sur deux est à reprendre [S31]. Le journal local dit donc quels niveaux élaguer, comme King le fait avec ses données (v0.1).

**Insertion et modèle.** Les niveaux 1 et 2 réutilisent l'analyse de l'élagage exact : la couleur X et le plus petit ensemble de bloqueurs. Le niveau 3 existe déjà.

Verdict : **simple**.

**Coût.** S à M. **Risque.** Le spoiler : garder le niveau 3 derrière une confirmation.

---

## Mes 5 préférées et pourquoi

1. **Trousse rechargée, variante B, et second par (10 et 11).**
   - Elles répondent au premier retour : des bonus jamais utilisés.
   - Elles coûtent S, ne touchent ni au solveur ni au générateur, et gardent la réserve gagnée au fil des victoires.
   - La charge gratuite de chaque niveau ôte la peur de perdre, et les étoiles en cours mettent un prix lisible sur l'usage.
   - Le second par comble le trou des niveaux durs, où `min_slots` égale déjà les places ouvertes.
2. **Barrières de couleur (2).**
   - C'est la mécanique la plus profonde pour son coût : aucun état en plus, un élagage intact.
   - Elle soude la file au parking : servir une couleur ouvre une allée.
   - Elle crée des coups que l'anticipateur à 2 coups ne voit pas, ce qui durcit le jeu sans le compliquer.
3. **Groupes de voyageurs (4).**
   - Ni élément sur la grille, ni état en plus.
   - Un vrai problème de remplissage : quelle capacité pour quel groupe. Le choix des véhicules devient aussi important que leur ordre.
4. **Joueur simulé « humain » et étroitesse (15).**
   - C'est la condition d'un mode Expert réussi : la v0.1 a montré que nos mesures sous-estiment le joueur.
   - Le modèle est sourcé, simple, et se calibre sur ses propres parties.
5. **Point de non-retour (20).**
   - C'est la finition qui change le plus l'expérience d'un niveau dur : chaque défaite devient une leçon précise, rejouable sur place.
   - Ni vies ni attente : le solveur existe déjà.

Juste derrière : la leçon par nécessité (9). Elle présente chaque bonus mieux qu'un texte, mais elle demande d'apprendre au solveur à jouer les bonus.

---

## Sources

**Lues (page, article ou résumé ouvert)**

- [S1] P. Jarušek, R. Pelánek, *What Determines Difficulty of Transport Puzzles?*, FLAIRS 2011. https://cdn.aaai.org/ocs/2518/2518-11200-1-PB.pdf
- [S2] A. M. Smith, E. Butler, Z. Popović, *Quantifying over Play: Constraining Undesirable Solutions in Puzzle Design*, FDG 2013 (résumé et introduction lus). https://grail.cs.washington.edu/wp-content/uploads/2015/08/smith2013qop.pdf
- [S3] T. Ito et al., *Sorting Balls and Water: Equivalence and Computational Complexity*, FUN 2022 (résumé lu). https://arxiv.org/abs/2202.09495
- [S4] *Lemmings is PSPACE-complete*, arXiv 1202.6581 (introduction et résumé lus). https://arxiv.org/abs/1202.6581
- [S5] N. Cowan, *The magical number 4 in short-term memory*, Behavioral and Brain Sciences, 2001 (résumé lu). https://www.cambridge.org/core/journals/behavioral-and-brain-sciences/article/magical-number-4-in-shortterm-memory-a-reconsideration-of-mental-storage-capacity/44023F1147D4A1D44BDC0AD226838496
- [S6] Game Developer, *Into the Breach dev on UI design: « Sacrifice cool ideas for the sake of clarity every time »*. https://gamedeveloper.com/design/-i-into-the-breach-i-dev-on-ui-design-sacrifice-cool-ideas-for-the-sake-of-clarity-every-time-
- [S7] Gamepressure, *Into the Breach : interface* (guide de jeu). https://www.gamepressure.com/into-the-breach/interface-battle-map/zcaa73
- [S8] J. Vogel, *Understanding the Player Brain, Pt. 1: Loss Avoidance*. https://bottomfeeder.substack.com/p/understanding-the-player-brain-pt
- [S9] Game Developer, *Turning road noise into music in Mini Motorways*. https://www.gamedeveloper.com/design/turning-road-noise-into-music-mini-motorways
- [S10] Game Developer, *The 24-hour ticket: examining daily runs*. https://gamedeveloper.com/design/the-24-hour-ticket-examining-daily-runs-
- [S11] Kotaku, *Slay the Spire's daily challenges keep getting better*. https://kotaku.com/slay-the-spires-daily-challenges-keep-getting-better-1823780588
- [S12] A. Baldiraghi, *Simple mechanics, complex puzzle creation, part 3: fun challenges*, Game Developer. https://www.gamedeveloper.com/design/simple-mechanics-complex-puzzle-creation-part-3-fun-challenges
- [S13] Game Developer, *Reflections on puzzle design in Puzzledorf*. https://www.gamedeveloper.com/game-platforms/reflections-on-puzzle-design-in-puzzledorf
- [S14] Apple Developer, *Behind the Design: Railbound*. https://developer.apple.com/news/?id=0x08hncy
- [S15] Game Developer, *Postmortem: Zachtronics Industries' SpaceChem*. https://gamedeveloper.com/design/postmortem-zachtronics-industries-i-spacechem-i-
- [S16] Game Developer, *How Zachtronics makes personality-filled puzzlers like Opus Magnum*. https://gamedeveloper.com/design/how-zachtronics-makes-personality-filled-puzzlers-like-i-opus-magnum-i-
- [S17] Android Developers, *Haptics design principles*. https://developer.android.com/develop/ui/views/haptics/haptics-principles
- [S18] Lichess, *Accuracy*. https://lichess.org/page/accuracy
- [S19] Nintendo Life, *Super Mario 3D Land director shares level design inspirations* (d'après une interview de Gamasutra). https://www.nintendolife.com/news/2012/04/super_mario_3d_land_director_shares_level_design_inspirations
- [S20] Tetrowars Wiki, *Hold & Next Queue* (wiki communautaire, source faible). https://tetrowars.com/wiki/hold-and-next-queue
- [S21] Gamezebo, *Peggle: how a spark started a fever*. https://www.gamezebo.com/news/peggle-how-a-spark-started-a-fever/

**Non ouvertes (résumé de recherche seulement)**

- [S22] M. Bockholt, K. A. Zweig, *Why Is This So Hard? Insights from the State Space of a Simple Board Game* (lien en erreur 404). https://aalab.cs.rptu.de/gruppe/Former%20Members/bockholt/PDFs/Bockholt_WhyIsThisSoHard.pdf
- [S23] Kartal, Sohre, Guy, *Data-Driven Sokoban Puzzle Generation with Monte Carlo Tree Search*, AIIDE 2016 (accès bloqué). https://ojs.aaai.org/index.php/AIIDE/article/view/12859
- [S24] Xbox Wire, *Railbound: a train on a track-bending journey*. https://news.xbox.com/en-us/2023/05/31/railbound-a-train-on-a-track-bending-journey/
- [S25] Game Developer, *Josh Wardle reflects on the unconventional road to Wordle's success*. https://www.gamedeveloper.com/marketing/josh-wardle-reflects-on-the-the-unconventional-road-to-wordle-s-success
- [S26] Professor Layton Wiki, *Hints* (wiki de fans, source faible). https://layton.fandom.com/wiki/Hints
- [S27] M. Jonasson, P. Purho, *Juice It or Lose It*, GDC Vault. https://gdcvault.com/play/1016487/contactUs
- [S28] J. W. Nijman, *The Art of Screenshake* (2013), d'après des notes de cours (source secondaire). https://medienwissenschaft.uni-bayreuth.de/wp-content/uploads/GxD-10-Game-Feel.pdf
- [S29] E. Grant, *Designing 10,000 Handcrafted Puzzles for Islands of Insight*, GDC 2025, diapositives (PDF trop lourd pour être ouvert). https://media.gdcvault.com/gdc2025/Slides/Grant_Elyot_Designing+10%2C000+Puzzles.pdf
- [S30] *Avoiding the Hoarder Trap in Game Design*, Game Wisdom (accès refusé ; attribution de la phrase reprise à vérifier). https://game-wisdom.com/?p=16614
- [S31] Room Escape Artist, *Escape room hint systems*. https://roomescapeartist.com/2019/10/24/escape-room-hint-systems/
