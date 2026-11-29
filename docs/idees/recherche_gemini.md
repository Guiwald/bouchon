# Brainstorming de game design pour *Bouchon !*

## Synthèse de la recherche : ce qui rend un puzzle de flux et d'embouteillage profond et durable

Les analyses de game design sur les puzzles de grille, de flux et d'embarquement (*Sokoban*, *Rush Hour*, *Mini Metro*, *Railbound*, *Cosmic Express*, ainsi que les déconstructions des *jam* et *sort games* modernes sur *Deconstructor of Fun*, *Naavik* et *Game Developer*) convergent vers cinq grands principes qui distinguent un jeu **profond et durable** d'un simple passe-temps répétitif :

1. **Le couplage de systèmes simples (« effet collisionneur »)** : la force de *Bouchon !* est déjà de coupler un graphe spatial de blocages (le parking) à un problème d'ordonnancement avec tampon borné (la file + les 5 places d'attente). Comme le soulignent Mark Brown ([*What Makes a Good Puzzle?*](https://www.youtube.com/watch?v=H0q4q1iM800)) et Jonathan Blow ([*Truth in Game Design*](http://www.gdcvault.com/play/1014982/Truth-in-Game)), la vraie profondeur naît rarement de règles compliquées ou isolées, mais de mécaniques élémentaires qui **interagissent avec les contraintes existantes** et provoquent des renversements de perspective (*moments « Aha ! »*).
2. **Le tampon borné comme moteur de tension — et de frustration** : les analyses de [Deconstructor of Fun](https://deconstructoroffun.com/blog/the-post-block-blast-playbook) et de [Naavik](https://naavik.co) montrent que les jeux de *jam/sort* tirent leur intensité d'une marge d'erreur très étroite (le *buffer* d'attente). Lorsque ce tampon est purement passif et indifférencié, la difficulté repose vite sur la punition d'une seule erreur ; lorsqu'il offre de vrais arbitrages de séquençage et une télégraphie claire, il devient un espace tactique passionnant.
3. **La difficulté définie par le raisonnement, pas par le volume** : dans les puzzles générés avec solveur (*Sokoban*, *Rush Hour*), la taille du plateau ne suffit pas à créer du challenge pour un joueur aguerri. Les meilleures approches — comme celle de Zach Gage dans [*Good Sudoku*](https://www.playgoodsudoku.com) ou les métriques académiques de décomposition en sous-buts — calibrent la difficulté sur la **profondeur d'anticipation requise** et sur la présence de coups « faux-amis » qui piègent une heuristique gloutonne.
4. **L'économie des bonus face au syndrome « Too Good to Use »** : un joueur de puzzles expérimenté n'utilise presque jamais des consommables rares accumulés sans limite, à la fois par réflexe de thésaurisation (*Megalixir syndrome*) et par « biais de pureté » (un bonus vécu comme une béquille ou une triche). Les solutions éprouvées en game design consistent à **séparer le confort** (annulation) **des outils tactiques**, à **plafonner/recharger** les charges (modèle *Estus Flask* / budgets de série) et à valoriser la maîtrise sans aide par des objectifs secondaires (comme les métriques multi-axes popularisées par Zach Barth dans [*Open-Ended Puzzle Design at Zachtronics*](https://www.youtube.com/watch?v=kU_qZkK6g20)).
5. **Lisibilité tactique et « juice » au service de la logique** : dans un puzzle, le ressenti tactile (*Game Feel* de Steve Swink ; [*Juice it or lose it*](https://www.youtube.com/watch?v=Fy0aCDmgnxg) de Martin Jonasson et Petri Purho ; [*'Mini Metro': When Less is More*](https://www.gdcvault.com/play/1024250/-Mini-Metro-When-Less-is) de Dinosaur Polo Club ; [*Building Games That Can Be Understood at a Glance*](https://www.gdcvault.com/play/1025530/Building-Games-That-Can-Be) de Zach Gage) doit réduire la friction de lecture et récompenser chaque micro-décision sans jamais encombrer l'écran ni ralentir un joueur rapide.

---

## 1. Mécaniques nouvelles

### 1. Navette bicolore
Une camionnette (6 places) ou un bus (10 places) est scindé en deux compartiments de couleurs distinctes (par exemple 3 bleus + 3 jaunes, ou 5 rouges + 5 verts), reconnaissables à une carrosserie bicolore franche et deux symboles daltoniens. Tant qu'il est garé sur une place d'attente, il embarque la personne de tête dès qu'elle correspond à l'un de ses deux compartiments non pleins, et ne repart que lorsque **les deux** sont remplis.

- **Pourquoi c'est intéressant** : crée un véritable arbitrage entre **polyvalence immédiate** (le véhicule absorbe deux couleurs et débloque deux bouchons de la file) et **inertie sur le tampon** (il immobilise une place précieuse tant que sa seconde couleur n'arrive pas). Ce couplage direct entre véhicule et file illustre le principe d'émergence combinatoire défendu par Jonathan Blow ([*Truth in Game Design*](http://www.gdcvault.com/play/1014982/Truth-in-Game)) et Alan Hazelden ([Draknek](https://draknek.org)) : zéro bouton supplémentaire, mais un nouveau type de dilemme à chaque coup.
- **Insertion, solveur et générateur** : s'intègre dans le modèle actuel en donnant au véhicule un second couple `(couleur_b, places_b)` optionnel (0 par défaut). **Simple** pour le solveur exact (toujours 100 % déterministe, règle du « plus ancien véhicule pouvant accueillir la couleur de tête » inchangée) ; **Moyen** pour le générateur à rebours (il faut ventiler les deux couleurs dans la file en cohérence avec la sortie de la navette).
- **Coût d'implémentation** : **M** (logique simple, mais rendu vectoriel bicolore + jauge de remplissage double à soigner).
- **Risque** : **Lisibilité** sur petit écran si deux couleurs et deux formes se serrent sur une camionnette de 2 cases ; réserver cette mécanique aux véhicules de 2 ou 3 cases avec une coupure visuelle nette avant/arrière.

### 2. Plaque de déviation (virage au sol)
Certaines cases du parking portent une large flèche courbée peinte au sol (tournant de 90° vers une direction fixe). Lorsqu'un véhicule sort et traverse cette case, sa trajectoire bifurque le long de la nouvelle direction jusqu'au bord du parking ; le coup n'est valide que si **les deux segments** du trajet coudé sont libres (une voiture peut aussi être garée *sur* la plaque, la rendant utilisable une fois dégagée).

- **Pourquoi c'est intéressant** : brise l'automatisme mental « chaque voiture ne regarde qu'en ligne droite » et transforme le parking en véritable labyrinthe de lignes de vue coudées, dans la lignée des puzzles vectoriels et ferroviaires (*Cosmic Express*, *Railbound*, *Mirror Isles*). Un même véhicule peut soudain être bloqué par une voiture située perpendiculairement à son axe, créant d'excellents moments *« Aha ! »* ([GMTK](https://www.youtube.com/watch?v=H0q4q1iM800)).
- **Insertion, solveur et générateur** : élément purement statique de la grille (aucun bit d'état dynamique supplémentaire !). Le test de sortie suit un rayon case par case qui pivote sur les plaques (avec coupe-circuit anti-boucle). **Simple** pour le solveur ; **Moyen** pour le générateur à rebours (tracer des couloirs coudés sans créer de boucles fermées ni de blocages triviaux).
- **Coût d'implémentation** : **M** (détection de chemin simple + animation d'un virage arrondi fluide en macroquad).
- **Risque** : **Lisibilité** de la trajectoire finale avant de taper ; indispensable d'associer cette mécanique à un marquage au sol façon circuit jouet et à la prévisualisation de trajet au maintien (idée 20).

### 3. Groupes inséparables dans la file
Dans la file d'attente, 2 ou 3 personnes de la même couleur peuvent être reliées visuellement (elles se tiennent la main ou partagent un petit socle commun). Elles refusent d'être séparées : elles ne montent que dans un véhicule garé de leur couleur qui dispose encore d'au moins *k* places libres simultanément ; sinon, elles bloquent la tête de file même si un véhicule de leur couleur n'a plus qu'une place libre.

- **Pourquoi c'est intéressant** : aujourd'hui, les capacités 4 / 6 / 10 ne changent que le temps de remplissage d'un véhicule. Avec des groupes inséparables, la **parité des sièges restants** devient une ressource tactique : laisser une voiture de 4 places avec 1 siège vide avant un duo soudé condamne cette voiture à rester bloquée jusqu'à l'arrivée d'un passager isolé, ou oblige à garer un second véhicule de la même couleur. C'est de la profondeur pure issue du croisement de deux règles déjà présentes (*Internal Logic* sur *Game Developer*).
- **Insertion, solveur et générateur** : chaque élément de la file porte une taille `group_size` (1 par défaut, 2 ou 3). La règle d'embarquement cherche le plus ancien véhicule de cette couleur ayant `places_libres >= group_size`. **Simple** pour le solveur ; **Moyen** pour le générateur à rebours (le plan témoin doit grouper des passagers déjà affectés au même véhicule lors de la construction inverse).
- **Coût d'implémentation** : **S**.
- **Risque** : **Frustration / Incompréhension** la première fois qu'une voiture bleue avec 1 place libre refuse un duo bleu ; il faut un retour visuel explicite (le duo secoue la tête + la voiture clignote « 1/2 ») et une introduction dédiée dans un niveau simple.

### 4. Bornes à bascule (rythme pair/impair)
Des bornes rétractables colorées (un seul jeu A/B par niveau, ou des barrières simples) se trouvent sur certaines cases du parking : les bornes levées bloquent le passage comme un mur, les bornes abaissées laissent passer les véhicules. À chaque fois qu'un véhicule **sort du parking** (ou variante avancée : à chaque fois qu'un véhicule plein **quitte sa place d'attente**), toutes les bornes basculent d'état.

- **Pourquoi c'est intéressant** : introduit une dimension **rythmique et temporelle** dans le graphe de blocages. On ne choisit plus seulement *quel* véhicule sortir, mais *à quel moment* : sacrifier une voiture secondaire pour faire basculer la borne au bon tour, ou au contraire enchaîner deux départs synchronisés. Cette mécanique reprend les interrupteurs déterministes analysés dans les jeux de flux et de parking modernes (*switches & triggers*), tout en restant 100 % prévisible.
- **Insertion, solveur et générateur** : un unique booléen `barriers_phase` dans l'état compact. **Simple** pour le solveur (l'espace d'état reste très compact) ; **Moyen** pour le générateur à rebours (vérifier ou imposer la parité lors de l'extraction de chaque véhicule traversant une borne).
- **Coût d'implémentation** : **S**.
- **Risque** : **Complication / Tâtonnement** (*digital switches*, défaut souvent critiqué sur *Game Developer*) si le plateau contient trop de bornes qui s'annulent mutuellement ; se limiter à un seul jeu synchronisé (ou 2 à 4 bornes maximum) et à une animation mécanique très lisible (borne qui rentre dans le sol).

### 5. Convoi remorqué (véhicules couplés)
Deux voitures adjacentes sont reliées par une barre de remorquage visible. Toucher le véhicule tracteur (celui de tête) fait sortir **les deux véhicules ensemble en un seul coup** — même si le véhicule remorqué était orienté autrement — à condition que la trajectoire du tracteur soit libre et qu'il reste au moins **2 places d'attente libres**.

- **Pourquoi c'est intéressant** : crée un dilemme risque/récompense immédiat entre le parking et le tampon. Le convoi permet de « libérer » deux cases d'un coup et d'extraire une voiture profondément enclavée, mais il consomme brutalement 2 places sur 5, pouvant saturer la zone d'attente si l'une des deux couleurs n'est pas attendue dans la file. Ce type d'arbitrage spatial/capacitaire est au cœur de la tension des *jam puzzles* analysés par [Deconstructor of Fun](https://deconstructoroffun.com/blog/the-post-block-blast-playbook).
- **Insertion, solveur et générateur** : un identifiant `towed_id: Option<u8>` sur le véhicule tracteur ; si la trajectoire du tracteur est libre et `free_slots >= 2`, les deux entrent dans le tampon (le tracteur en premier, le remorqué en second, ordre déterministe). **Simple** pour le solveur ; **Moyen** pour le générateur à rebours (placer la paire couplée à une étape où deux places se libèrent).
- **Coût d'implémentation** : **M** (animation de remorquage qui suit la trace du tracteur).
- **Risque** : **Injustice perçue** si le joueur ne remarque pas que le convoi exige 2 places libres ; afficher un cadenas ou un icône « ×2 » sur la barre dès qu'il ne reste qu'une seule place d'attente.

### 6. Place d'attente spécialisée (Réservée ou Prioritaire)
Parmi les 5 places d'attente ouvertes, une place porte un marquage particulier : soit **« Couleur réservée »** (elle n'accepte qu'une couleur donnée, peinte au sol avec son symbole daltonien), soit **« Quai prioritaire »** (le véhicule qui s'y gare embarque *avant* les véhicules plus anciens de la même couleur, contournant la règle FIFO habituelle). L'affectation reste automatique et déterministe (un véhicule compatible prend la place réservée en priorité si elle est libre, sinon la première place générique libre).

- **Pourquoi c'est intéressant** : transforme la rangée d'attente — aujourd'hui un ensemble plat de 5 cases identiques — en un **espace tactique asymétrique**. Préserver la place réservée comme soupape de secours, ou profiter du quai prioritaire pour vider rapidement une voiture de 4 places avant un bus de 10 places de la même couleur, enrichit directement le cœur du jeu sans toucher au parking.
- **Insertion, solveur et générateur** : un attribut par place d'attente (`SlotKind::Any | Color(c) | Priority`), 0 complexité d'état supplémentaire (défini par le niveau). **Simple** pour le solveur ; **Simple à Moyen** pour le générateur (pour la variante *Réservée*, s'assurer que le nombre de places génériques suffit au plan témoin).
- **Coût d'implémentation** : **S**.
- **Risque** : **Incompréhension** de la règle d'affectation automatique si la logique semble arbitraire ; surligner brièvement la place cible où va se garer le véhicule au survol/maintien (idée 20).

### 7. File à double quai
Dans les niveaux avancés, la foule se répartit en **deux files parallèles** en haut de l'écran (Quai gauche et Quai droit). À chaque instant, les **deux personnes de tête** peuvent embarquer simultanément dans les véhicules garés correspondants ; la défaite ne survient que si toutes les places sont pleines et qu'**aucune des deux têtes** ne correspond à un véhicule garé.

- **Pourquoi c'est intéressant** : sous une apparence plus généreuse (deux options d'embarquement), le double quai crée un véritable problème d'**ordonnancement de flux parallèles**, proche de *Mini Metro* ([postmortem Game Developer](https://www.gamedeveloper.com/design/postmortem-dinosaur-polo-club-s-mini-metro)) ou de *Train Valley*. Le joueur choisit quel quai faire avancer pour découvrir les couleurs cachées derrière, ou synchronise les deux quais quand deux personnes de même couleur se présentent en parallèle pour vider un bus en un éclair.
- **Insertion, solveur et générateur** : deux pointeurs `(head_a, head_b)` au lieu d'un ; résolution déterministe en boucle (embarquer Quai A puis Quai B tant qu'au moins un embarquement est possible). **Simple** pour le solveur ; **Moyen à Difficile** pour le générateur (il faut scinder la file témoin en deux sous-files dont l'entrelacement crée de vrais choix, pas simplement un jeu plus facile).
- **Coût d'implémentation** : **M** (adaptation de la mise en page du haut de l'écran en mode portrait).
- **Risque** : **Surcharge visuelle et cognitive** sur écran de téléphone en portrait ; limiter les deux files à 5–6 silhouettes visibles chacune et réserver cette mécanique aux fins de campagne / Mode Expert.

---

## 2. Progression et bonus (sans monétisation)

### 8. Déblocage progressif scénarisé + niveau-vitrine
Au lieu d'offrir tous les bonus (3/2/2) dès le premier niveau, les bonus apparaissent **un par un** à des jalons clés de la campagne (par exemple : *Annuler* après 2 victoires, *Aimant* juste avant le premier vrai pic de difficulté au niveau 5 ou 10, *+ Place* au niveau 15). À chaque apparition, une carte jouet illustrée (1 phrase claire + mini-schéma animé) explique son effet et crédite un premier usage gratuit, suivi d'un niveau où son utilité saute aux yeux sans être obligatoire.

- **Pourquoi c'est intéressant** : répond directement au retour du joueur et applique le principe d'introduction isolée (*isolated onboarding*) salué dans *Railbound*, *A Monster's Expedition* et les analyses d'onboarding de *Game Developer*. Présenter un outil au moment exact où le joueur commence à sentir la tension d'un pic crée une association immédiate « problème → outil », au lieu de noyer le joueur sous trois icônes ignorées dès la première minute.
- **Insertion, solveur et générateur** : couche campagne/progression uniquement ; les niveaux restent prouvés 100 % résolubles sans bonus. **Simple** (aucun impact solveur/générateur).
- **Coût d'implémentation** : **S**.
- **Risque** : **Frustration** si un joueur expérimenté lance immédiatement le mode Difficile ou Expert et se voit privé d'un outil qu'il connaît déjà ; débloquer les bonus sur le total cumulé de victoires (tous modes) ou les ouvrir d'emblée en Expert.

### 9. Stock plafonné + Jeton tactique rechargeable (anti-« Too Good to Use »)
Remplacer l'accumulation infinie (+1 par victoire) par un **plafond bas** (ex. maximum 3 charges par bonus), doublé d'un **« Jeton de secours » unique qui se recharge automatiquement** après chaque série de 3 victoires sans aide (ou 1 jeton par tranche de 5 niveaux). Tant que le joueur est au plafond, ses victoires convertissent l'excédent en points de collection esthétique (idée 11) au lieu de les perdre.

- **Pourquoi c'est intéressant** : attaque directement le syndrome *« Too Good to Use »* (*Megalixir syndrome*) mis en évidence dans la littérature de design sur les consommables : un joueur qui peut accumuler 40 bonus ne les utilise jamais parce que dépenser une ressource finie ressemble à une perte définitive. Avec un plafond bas (comme *Paper Mario*) et une recharge garantie (modèle *Estus Flask* de *Dark Souls*), la ressource devient une soupape pensée pour être utilisée sur les pics en dents de scie.
- **Insertion, solveur et générateur** : pure logique de sauvegarde locale et de récompense de fin de niveau. **Simple** (aucun impact solveur/générateur).
- **Coût d'implémentation** : **S**.
- **Risque** : Un puriste peut encore refuser d'utiliser un bonus s'il estime que cela « gâche » sa victoire ; il faut donc associer ce système à la distinction claire entre victoire normale et médaille **Puriste** (idée 13).

### 10. Dissocier le confort (Annuler) des outils tactiques + bonus « Pivot / Déviation »
Sortir **Annuler** de l'économie des bonus consommables : offrir l'annulation gratuitement (illimitée ou 3 retours gratuits par niveau, comptabilisés discrètement pour les médailles) afin d'encourager l'expérimentation. En échange, introduire un bonus tactique plus gratifiant intellectuellement que « + Place » : **« Pivot »** (tourne la flèche d'un véhicule choisi de 90° pour la partie en cours) ou **« Passe-droit »** (échange les deux premiers blocs de couleur en tête de file).

- **Pourquoi c'est intéressant** : comme le rappellent les articles de *Game Developer* sur l'ergonomie des puzzles (*Sokoban*, *Cosmic Express*), **Annuler** est un outil d'exploration d'hypothèses, pas un *power-up*. À l'inverse, un joueur adulte boude « + Place » parce que cela aplatit la difficulté sans réflexion, alors que « Pivot » ou « Passe-droit » lui pose un **micro-puzzle dans le puzzle** (*« quelle unique voiture faire pivoter pour dénouer tout le plateau ? »*).
- **Insertion, solveur et générateur** : l'annulation réutilise la pile d'états existante ; « Pivot » modifie simplement la direction d'un véhicule dans l'état en cours (déterministe). Les niveaux restent prouvés résolubles sans bonus. **Simple**.
- **Coût d'implémentation** : **S–M**.
- **Risque** : **Perte de tension** si l'annulation illimitée pousse au tâtonnement machinal ; indiquer discrètement le nombre de retours arrière sur l'écran de fin et réserver la médaille Puriste aux victoires « 0 annulation, 0 bonus ».

### 11. Méta-progression « Garage de collection » & thèmes jouets (sans monétisation)
Chaque victoire, pic de campagne franchi, médaille Puriste ou bonus gagné au-delà du plafond remplit progressivement un **Catalogue du régulateur** local : déblocage de thèmes vectoriels complets (Parking ensoleillé, Port de plaisance, Gare alpine, Marché de nuit, Bois peint), de variantes de carrosseries jouets (toujours avec les formes daltoniennes intactes) et de statistiques détaillées (séries de victoires, taux de réussite sans aide, records par difficulté).

- **Pourquoi c'est intéressant** : les analyses de [Naavik](https://naavik.co) sur l'approche *meta-lite* montrent qu'une méta-couche trop lourde détourne le joueur du cœur du puzzle, tandis qu'une récompense cosmétique et analytique légère renforce l'attachement au jeu sur le long terme sans jamais imposer de friction, de pub ni d'attente.
- **Insertion, solveur et générateur** : 100 % présentation et persistance locale (palettes de couleurs et quelques variantes de tracés vectoriels macroquad). **Simple** (aucun impact solveur/générateur).
- **Coût d'implémentation** : **M**.
- **Risque** : **Régression de lisibilité** (notamment daltonienne) si un thème sombre ou pastel réduit le contraste entre deux couleurs ; imposer une charte de contraste vérifiée et conserver des symboles géométriques à fort contour sur tous les thèmes.

---

## 3. Mode Expert et défis pour joueurs forts

### 12. Mode Expert calibré « Anti-Glouton » par le solveur et les bots
Créer une quatrième difficulté **Expert** (campagne de 40 niveaux + mode infini) dont la génération exploite directement les bots simulés déjà présents dans *Bouchon !* : un niveau n'est retenu pour Expert que si (1) le joueur glouton et l'anticipateur à 2 coups **échouent**, (2) le solveur exact mesure un fort taux d'impasses dès les premiers coups (« coups faux-amis » qui paraissent évidents mais bouchent le tampon 4 coups plus tard), et (3) la solution exige une anticipation d'au moins 3 à 5 coups, le cas échéant avec **4 places ouvertes** au lieu de 5.

- **Pourquoi c'est intéressant** : c'est l'avantage technique majeur de *Bouchon !*. Dans la recherche sur la génération procédurale de *Sokoban* et *Rush Hour*, les meilleurs niveaux ne sont pas les plus grands, mais ceux qui possèdent des **goulots d'étranglement cognitifs** (*state-space bottlenecks*). À l'image de [*Good Sudoku*](https://www.playgoodsudoku.com) (Zach Gage), le mode Expert garantit ainsi une vraie différence qualitative de raisonnement plutôt qu'un simple empilement de véhicules.
- **Insertion, solveur et générateur** : ajoute un filtre de scoring sur la sortie du solveur exact et des bots (taux d'échec 2-ply, profondeur du premier goulot, ratio de coups initiaux gagnants). **Moyen** à calibrer pour maintenir un bon débit de génération.
- **Coût d'implémentation** : **M**.
- **Risque** : **Temps de génération trop long** sur mobile/navigateur en mode infini ; pré-calculer les graines de la campagne Expert de 40 niveaux à la compilation et utiliser un budget de recherche borné (ou une génération en arrière-plan) pour l'infini.

### 13. Défi du jour hors-ligne + 3 médailles de maîtrise (dont « Par du tampon »)
Chaque jour, une graine déterministe dérivée de la date (`AAAAMMJJ`) génère **un puzzle quotidien calibré** (Difficile ou Expert, avec un calendrier mensuel de réussites local, sans serveur ni compte). Sur le défi du jour comme sur toute la campagne, la victoire se décline en **3 médailles** :
1. **Résolu** (niveau terminé) ;
2. **Puriste** (0 bonus, 0 annulation) ;
3. **Maestro** (niveau terminé sans jamais dépasser un **pic de places occupées** cible — par ex. `optimal_solveur + 1`, ou « jamais plus de 3 places simultanées »).

- **Pourquoi c'est intéressant** : marie le rituel quotidien sobre de [*Puzzmo*](https://www.puzzmo.com) / *Knotwords* (Zach Gage) et la philosophie d'optimisation de *Zachtronics* ([Zach Barth, GDC 2019](https://www.youtube.com/watch?v=kU_qZkK6g20)). Un joueur fort qui résout un niveau du premier coup obtient aussitôt un objectif d'élégance supplémentaire (« puis-je le passer sans jamais utiliser la 4e ni la 5e place ? »), ce qui double la durée de vie de chaque niveau sans frustrer les joueurs occasionnels.
- **Insertion, solveur et générateur** : PRNG ensemencé par la date ; une variante légère du solveur calcule le `min_peak_slots` (pic minimal de places nécessaires sur un chemin gagnant) lors de la validation du niveau. **Moyen**.
- **Coût d'implémentation** : **M**.
- **Risque** : **Découragement** si le seuil Maestro correspond à un optimum de machine inhumain ; le borner à `min_peak_slots + 1` (ou plafonner l'exigence à « ≤ 3 places » / « ≤ 4 places » selon la difficulté).

### 14. Modificateurs « Heures de pointe » (contraintes optionnelles)
En mode Expert (ou en options activables sur le mode Infini pour relever la mise), proposer 2 à 3 contraintes transparentes dès le début du niveau :
- **Quai étroit** : seulement 4 places ouvertes (prouvé résoluble à 4 places) ;
- **Visibilité réduite** : on ne voit que les 5 prochaines personnes de la file, accompagnées d'un **compteur global des couleurs restantes** (information partielle mais déductible, pas de pur hasard) ;
- **Sens strict** : aucune collision autorisée (taper un véhicule bloqué compte comme une faute, limite de 3 fautes).

- **Pourquoi c'est intéressant** : s'inspire du mode Extrême de *Mini Metro* et des *Daily Twists* de *Knotwords* : modifier une seule contrainte d'espace ou d'information renouvelle complètement la stratégie sur un socle de règles familier, et crée un terrain de jeu sur mesure pour les vétérans.
- **Insertion, solveur et générateur** : *Quai étroit* est un simple paramètre `open_slots = 4` passé au solveur ; *Sens strict* est purement côté règles/UI ; *Visibilité réduite* ne modifie pas le solveur mais mérite un filtrage évitant les niveaux dépendant d'une couleur visible uniquement à 12 rangs de distance. **Simple à Moyen**.
- **Coût d'implémentation** : **S**.
- **Risque** : **Injustice** sur *Visibilité réduite* si une couleur surprise détruit une partie bien menée ; le compteur total de couleurs restantes atténue nettement ce biais, et il faut garder une fenêtre de 5–6 personnes visibles.

### 15. Série « Service de 5 » (mini-marathon à budget fixe)
Un mode de défi court (5 niveaux enchaînés de difficulté croissante, du Normal tendu jusqu'à un niveau « boss » Expert au rang 5) avec un **budget fixe et visible de bonus** pour toute la série (par exemple : 1 Aimant, 1 + Place, 2 Annuler, point final). Les bonus ne se renouvellent pas entre les plateaux : les économiser sur les niveaux 1 à 4 pour survivre au 5e devient une gestion de risque à l'échelle de la session.

- **Pourquoi c'est intéressant** : c'est la réponse la plus élégante au double problème de la profondeur Expert et des bonus inutilisés. En remplaçant un horizon infini (« peut-être que j'en aurai besoin au niveau 38 ») par un **horizon fermé de 5 niveaux** (comme un run court d'*Into the Breach*), chaque bonus devient une vraie décision stratégique planifiable.
- **Insertion, solveur et générateur** : réutilise le générateur de campagne/infini avec 5 profils de difficulté prédéfinis ; suivi d'état de série très léger. **Simple**.
- **Coût d'implémentation** : **S–M**.
- **Risque** : **Frustration** en cas d'échec au 5e niveau sur une étourderie ; garder les séries courtes (5 à 10 minutes) et afficher clairement le profil du boss à venir (nombre de couleurs, garages, taille de grille) avant de lancer la manche.

---

## 4. Finitions : juice, lisibilité, confort, retours visuels et sonores

### 16. Physique « jouet » expressive (ressorts, collisions et sillage)
Enrichir les animations vectorielles macroquad avec des courbes à ressort (*overshoot* / *squash & stretch*) : au toucher, le véhicule se tasse brièvement avant d'accélérer avec un petit nuage rond ; en cas de blocage, il avance, cogne le véhicule obstacle qui encaisse une **micro-secousse élastique** (avec une petite étoile ou bulle « poc »), puis revient se caler. Lorsqu'un véhicule plein quitte sa place d'attente, il rebondit légèrement, clignote de ses phares et file hors écran.

- **Pourquoi c'est intéressant** : application directe de [*Juice it or lose it*](https://www.youtube.com/watch?v=Fy0aCDmgnxg) (Jonasson & Purho) et de *Game Feel* (Steve Swink). Dans un puzzle au rendu « jouet » vectoriel, la physicalité douce transforme un déplacement logique abstrait en plaisir tactile immédiat — sans jamais noyer la grille sous des particules parasites.
- **Insertion, solveur et générateur** : 100 % couche rendu/animation, découplée de l'état logique (important : autoriser l'*input buffering*, c'est-à-dire taper la voiture suivante pendant que la précédente roule encore). **Aucun effet** sur le solveur ou le générateur.
- **Coût d'implémentation** : **S–M**.
- **Risque** : **Ralentissement du rythme** pour un joueur expert qui enchaîne les coups vite ; garder des transitions très sèches (120 à 220 ms) et ne jamais verrouiller les entrées pendant l'embarquement.

### 17. Audio harmonique et gamme ascendante d'embarquement
Donner à chaque action une signature sonore douce de type « jouet en bois / marimba » : lorsqu'une rafale de passagers monte dans un véhicule, chaque embarquement joue la **note suivante d'une gamme pentatonique ascendante**, conclue par un petit accord joyeux quand le véhicule est plein et démarre. Une collision joue un « toc » mat (jamais un buzzer agressif), et l'occupation de la 4e place sur 5 ajoute une légère note de tension basse.

- **Pourquoi c'est intéressant** : le design sonore des grands puzzles minimalistes (*Mini Metro* — [GDC](https://www.gdcvault.com/play/1024250/-Mini-Metro-When-Less-is), *Threes*) utilise la **progression de hauteur (*pitch progression*)** pour rendre les chaînes d'actions musicalement gratifiantes et transmettre de l'information à l'oreille (on *entend* qu'un bus de 10 places arrive au bout de son remplissage sans compter les sièges).
- **Insertion, solveur et générateur** : 0 impact logique ; implémentable en macroquad avec quelques petits sons pitch-shiftés dynamiquement (léger en mémoire sur Web/WASM et Android). **Aucun effet**.
- **Coût d'implémentation** : **S–M**.
- **Risque** : **Lassitude sonore** ou blocage de l'autoplay audio sur navigateur web avant la première interaction ; déverrouiller le contexte audio au premier tap et proposer un bouton muet discret à 1 tap.

### 18. Surbrillance de couleur à la demande et repérage des bloqueurs
Permettre de maintenir le doigt (ou de toucher) une couleur dans la file — ou un véhicule en attente — pour **mettre instantanément en relief** tous les véhicules de cette même couleur sur le parking (léger halo lumineux + pulsation de leur symbole daltonien, tandis que le reste s'estompe très légèrement). Lors d'une collision, flasher brièvement en rouge/ambre **l'obstacle exact** qui bloque le passage (y compris un coin de bus de 3 cases). En option de confort (désactivable en Expert), un discret allumage de phares signale les véhicules actuellement libres de sortir.

- **Pourquoi c'est intéressant** : Zach Gage ([*Building Games That Can Be Understood at a Glance*](https://www.gdcvault.com/play/1025530/Building-Games-That-Can-Be)) montre que réduire la charge de recherche visuelle (« où sont passées mes deux voitures vertes dans ce parking 7×9 ? ») libère la mémoire de travail du joueur pour la **vraie planification logique**.
- **Insertion, solveur et générateur** : calcul d'affichage pur à partir de l'état courant. **Aucun effet** sur le solveur ou le générateur.
- **Coût d'implémentation** : **S**.
- **Risque** : **Assistanat excessif** si l'indicateur de véhicules libres est permanent dans les modes durs ; activer la surbrillance de couleur uniquement à la demande et désactiver les « phares de sortie libre » par défaut en Difficile et Expert.

### 19. Télégraphie de l'état critique et « Diagnostic de défaite »
Dès qu'il ne reste qu'une seule place d'attente libre (4/5 occupées), la dernière place vide pulse doucement en ambre avec un contour pointillé d'alerte afin d'éviter la défaite par simple inattention. Si la défaite survient, au lieu d'un écran opaque qui masque aussitôt le plateau, laisser le parking visible derrière un bandeau compact qui met en évidence la **couleur de tête bloquée**, et proposer au choix : *Recommencer*, *Annuler les 2 derniers coups* (en mode entraînement, sans valider la médaille Puriste) ou *Nouvelle graine*.

- **Pourquoi c'est intéressant** : les retours joueurs sur les jeux de *jam/sort* identifient le remplissage surprise du dernier emplacement (*near-miss rage*) comme la première source de frustration injuste. Une télégraphie limpide (à la manière d'*Into the Breach*) et un retour immédiat sur la cause de l'impasse transforment l'échec en compréhension tactique.
- **Insertion, solveur et générateur** : exploite l'historique des états déjà mémorisés pour l'annulation. **Aucun effet** sur le solveur ou le générateur.
- **Coût d'implémentation** : **S**.
- **Risque** : **Confusion sur la valeur de la victoire** si le joueur revient 2 coups en arrière après une défaite ; afficher clairement que la reprise passe la tentative en « Victoire assistée » (hors médaille Puriste).

### 20. Prévisualisation de trajectoire au toucher (Drag-to-peek) et confort tactile portrait
Sur mobile en mode portrait, le doigt masque facilement une petite voiture de 1 case. En déclenchant l'action au **relâchement** sur le même véhicule : un tap rapide joue instantanément comme aujourd'hui, tandis qu'un maintien court (~120 ms) affiche une ligne pointillée du trajet jusqu'au bord (verte si libre, rouge jusqu'à l'obstacle si bloqué — et mettant en évidence la place d'attente cible ainsi que les virages des plaques de déviation). Glisser le doigt hors du véhicule annule le geste sans rien jouer ; un bref retour haptique sur Android souligne les sorties et collisions.

- **Pourquoi c'est intéressant** : inspiré de la conférence GDC 2012 de Zach Gage (*Controls You Can Feel: Putting Tactility Back Into Touch Controls*), ce schéma élimine les erreurs de doigt (*misclicks*) particulièrement punitives dans un puzzle à 5 places d'attente, tout en rendant les nouvelles mécaniques géométriques (plaques de déviation, bornes, convois) immédiatement lisibles au bout du doigt.
- **Insertion, solveur et générateur** : purement gestion d'entrées tactiles/souris et dessin d'overlay en macroquad (haptique Android optionnel via JNI/miniquad). **Aucun effet** sur le solveur ou le générateur.
- **Coût d'implémentation** : **S** (prévisualisation + annulation au glisser) à **M** (avec retour haptique Android).
- **Risque** : **Sensation de latence** si le jeu attend trop longtemps avant d'accepter un tap rapide ; déclencher immédiatement au `touch_end` tant que le doigt n'a pas quitté la hitbox du véhicule, et ne faire apparaître le tracé d'aperçu qu'après un court délai de maintien (~120 ms).

---

## Tableau récapitulatif et piste d'ordonnancement

| # | Idée | Famille | Solveur / Générateur | Coût | Priorité suggérée |
|---|---|---|---|---|---|
| 1 | Navette bicolore | Mécanique | Simple / Moyen | M | v0.4 (cœur de profondeur) |
| 2 | Plaque de déviation | Mécanique | Simple / Moyen | M | v0.3 (grand « Aha ! » visuel) |
| 3 | Groupes inséparables | Mécanique | Simple / Moyen | S | v0.3 (fort ratio profondeur/coût) |
| 4 | Bornes à bascule | Mécanique | Simple / Moyen | S | v0.4 |
| 5 | Convoi remorqué | Mécanique | Simple / Moyen | M | v0.4 |
| 6 | Place d'attente spécialisée | Mécanique | Simple / Simple–Moyen | S | v0.3 |
| 7 | File à double quai | Mécanique | Simple / Moyen–Difficile | M | v0.5 (fin Difficile / Expert) |
| 8 | Déblocage progressif scénarisé | Progression | Simple (aucun) | S | **v0.3 (retour joueur prioritaire)** |
| 9 | Stock plafonné + Jeton rechargeable | Progression | Simple (aucun) | S | **v0.3** |
| 10 | Annuler confort + bonus Pivot | Progression | Simple (aucun) | S–M | v0.3 / v0.4 |
| 11 | Catalogue & thèmes jouets | Progression | Simple (aucun) | M | v0.5 |
| 12 | Mode Expert « Anti-Glouton » | Expert | Moyen | M | **v0.3 (retour joueur prioritaire)** |
| 13 | Défi du jour + 3 médailles (Par tampon) | Expert | Moyen | M | v0.4 |
| 14 | Modificateurs « Heures de pointe » | Expert | Simple–Moyen | S | v0.4 |
| 15 | Série « Service de 5 » à budget fixe | Expert | Simple | S–M | v0.4 / v0.5 |
| 16 | Physique « jouet » expressive | Finitions | Aucun | S–M | **v0.3** |
| 17 | Audio harmonique ascendant | Finitions | Aucun | S–M | v0.3 / v0.4 |
| 18 | Surbrillance couleur & bloqueurs | Finitions | Aucun | S | **v0.3** |
| 19 | Télégraphie critique & diagnostic | Finitions | Aucun | S | **v0.3** |
| 20 | Prévisualisation au toucher (Drag-to-peek) | Finitions | Aucun | S–M | v0.3 / v0.4 |

### Combinaison « v0.3 » à plus fort impact immédiat
Pour répondre d'un bloc aux retours du joueur avec un risque technique minimal :
1. **Bonus & confort** : Déblocage progressif scénarisé (**#8**) + Stock plafonné (**#9**) + Annuler séparé des jokers (**#10**).
2. **Deux mécaniques très rentables** : **Groupes inséparables (#3)** et **Plaque de déviation (#2)** (ou **Place spécialisée #6**), qui enrichissent immédiatement la réflexion sans alourdir l'état du solveur.
3. **Vrai défi** : **Mode Expert « Anti-Glouton » (#12)**, calibré grâce aux bots simulés existants.
4. **Sensation « jouet » & confort** : **Physique expressive (#16)** + **Surbrillance à la demande (#18)** + **Télégraphie critique (#19)**.

---

## Références principales

- Mark Brown (Game Maker's Toolkit), [*What Makes a Good Puzzle?*](https://www.youtube.com/watch?v=H0q4q1iM800)
- Jonathan Blow, [*Truth in Game Design*](http://www.gdcvault.com/play/1014982/Truth-in-Game) (GDC Europe)
- Zach Barth (Zachtronics), [*Open-Ended Puzzle Design at Zachtronics*](https://www.youtube.com/watch?v=kU_qZkK6g20) (GDC 2019)
- Zach Gage, [*Building Games That Can Be Understood at a Glance*](https://www.gdcvault.com/play/1025530/Building-Games-That-Can-Be) (GDC 2018), *Controls You Can Feel* (GDC 2012), [*Good Sudoku*](https://www.playgoodsudoku.com) et [*Puzzmo*](https://www.puzzmo.com)
- Dinosaur Polo Club, [*'Mini Metro': When Less is More*](https://www.gdcvault.com/play/1024250/-Mini-Metro-When-Less-is) (GDC) et [*Postmortem: Dinosaur Polo Club's Mini Metro*](https://www.gamedeveloper.com/design/postmortem-dinosaur-polo-club-s-mini-metro) (*Game Developer*)
- Martin Jonasson & Petri Purho, [*Juice it or lose it*](https://www.youtube.com/watch?v=Fy0aCDmgnxg) (2012) et Steve Swink, *Game Feel: A Game Designer's Guide to Virtual Sensation* (2008)
- Alan Hazelden / [Draknek & Friends](https://draknek.org) (*Cosmic Express*, *A Monster's Expedition*)
- Deconstructor of Fun, [*The Post-Block Blast Playbook*](https://deconstructoroffun.com/blog/the-post-block-blast-playbook) et analyses [Naavik](https://naavik.co) sur les sous-genres *Sort / Jam / Match-3* et la progression *meta-lite*
