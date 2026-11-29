# Sélection : ce qu'on fait des deux recherches

Ce document tranche entre `recherche_claude.md` (idées C1 à C24) et `recherche_gemini.md` (idées G1 à G20).
Dans la suite, « C4 » désigne l'idée 4 du chercheur Claude, « G3 » l'idée 3 du chercheur Gemini.

**En bref.**
- **Deux mécaniques pour la v0.3** : les groupes de voyageurs, puis les barrières de couleur.
- **Un chapitre 2** (niveaux 41 à 60) pour les présenter, sans effacer la progression.
- **Six finitions et cinq réglages.**
- **Le banc** passe en tête des idées pour plus tard.

## 1. Méthode

J'ai noté chaque idée sur la profondeur des décisions, la lisibilité en portrait, le coût, l'effet sur le solveur et le générateur (élagage toujours exact, clé inchangée, pose sur le plan témoin sans toucher la disposition), l'originalité, la réponse au retour du joueur et la convergence des deux chercheurs, et à profondeur proche j'ai préféré deux mécaniques qui laissent le solveur intact à une troisième qui change le verbe du jeu.

## 2. Les mécaniques de la v0.3

### Règle commune : la défaite par absence de coup

Aujourd'hui, `is_stuck` exige que toutes les places soient prises. Avec les règles de base, c'est suffisant : si le parking et les garages sont vides, tous les véhicules restants sont garés, et la couleur de tête y trouve forcément des sièges.

Les deux mécaniques retenues peuvent créer un état sans issue alors que des places restent libres. La partie ne finirait alors jamais. La règle devient donc :

**Perdu** quand personne ne peut monter et qu'aucun coup n'est possible, c'est-à-dire qu'il n'y a aucune place libre ou aucun véhicule libre de sortir.

Les tests de défaite anticipée propres à chaque mécanique s'ajoutent à cette règle ; ils ne la remplacent pas.

**Le bouton de secours suit la cause.** Aujourd'hui, `rescue_booster` propose + Place, puis l'Aimant, puis Annuler. Il doit désormais proposer seulement ce qui peut sauver la partie :
- après un siège perdu, Annuler ou « Reprendre là » (finition 2) ;
- face à une barrière fermée avec des places libres, Annuler ou l'Aimant, mais jamais + Place, qui n'y changerait rien ;
- places pleines : l'ordre d'aujourd'hui.

Sans cela, le bonus serait dépensé et la partie reperdue à l'image suivante.

### Mécanique 1 : les groupes de voyageurs (C4 + G3, les deux chercheurs)

**Règle.**
- **Données du niveau.** Un nouveau champ `LevelDef::groups: Vec<u8>` (`#[nserde(default)]`) donne la taille des groupes de la file, dans l'ordre. Leur somme vaut `queue.len()`. Un champ vide signifie que tout le monde voyage seul. `validate()` vérifie trois points : la somme, une seule couleur par groupe, une taille de 1 à 3.
- **Couleur groupée.** Dans un niveau à groupes, une couleur est « groupée », deux sur les pics. Toutes ses personnes vont par 2 ou par 3 ; les autres couleurs voyagent seules. Le remplissage se lit alors d'un coup d'œil :
  - une voiture (4) se remplit avec 2 + 2 ;
  - une camionnette (6) avec 3 + 3 ou 2 + 2 + 2 ;
  - un bus (10) avec 3 + 3 + 2 + 2, ou 2 + 2 + 2 + 2 + 2.
- **État.** La file devient une suite d'éléments (couleur, taille). Rien d'autre ne s'ajoute.
- **Coup.** Il ne change pas : on touche un véhicule.
- **Embarquement.** L'élément de tête monte d'un bloc dans le plus ancien véhicule garé de sa couleur qui a au moins `taille` sièges libres. Ses membres sont animés l'un après l'autre, comme aujourd'hui. S'il n'y a pas de tel véhicule, il attend en tête, même si un véhicule de sa couleur a des sièges en nombre insuffisant. Un véhicule plein part.
- **Siège perdu (défaite anticipée).** Prenons un véhicule garé à qui il reste r sièges. Si r ne s'obtient pas en additionnant des tailles d'éléments restants de sa couleur, ce véhicule ne partira jamais. La partie est alors perdue sur-le-champ, et le véhicule porte un badge rouge « siège perdu ».
- **Affichage.**
  - Les membres d'un groupe se tiennent la main, sous une bulle « ×2 » ou « ×3 ».
  - La bulle de tête montre aussi la taille de son groupe.
  - Un trait relie la tête au véhicule qu'elle vise : avec les groupes, ce n'est plus toujours le plus ancien. Un « ? » s'affiche quand elle attend.

**Pourquoi c'est une vraie décision.**
- **La capacité devient une contrainte.** Aujourd'hui, la capacité (4, 6, 10) ne joue que sur la durée d'occupation d'une place. Avec les groupes, elle devient une contrainte de remplissage : quel véhicule de la couleur garer, et dans quel ordre, pour quels paquets.
- **Un exemple.** Les verts arrivent en 3, 3, puis 2, 2. Une voiture verte et une camionnette verte sont libres.
  - Camionnette d'abord : les deux 3 la remplissent, puis les deux 2 remplissent la voiture.
  - Voiture d'abord : le premier 3 lui laisse 1 siège, que personne ne remplira. La partie est perdue.
- **Le piège a l'air évident.** Il consiste à prendre un véhicule libre de la couleur de tête, exactement le coup que joue le glouton.
- **Un problème difficile en soi.** C'est un problème de sous-somme, le même qui rend les jeux de tri difficiles (Ito et al., cité en C4).
- **Rien de plus sur la grille.** La file et les capacités suffisent.

**Solveur.**
- **Embarquement.** Le modèle range la file en éléments (couleur, taille). `board_color(c, g)` prend le plus ancien véhicule garé de couleur c qui a encore `cap − montés ≥ g` sièges.
- **Clé.** Elle ne change pas. Les places sont déjà décrites par couleur, gabarit et passagers montés, et la tête désigne désormais un élément.
- **L'élagage exact tient.** Après l'embarquement, l'élément de tête (X, g) ne trouve aucun véhicule garé qui ait g sièges. Personne ne montera donc avant qu'un véhicule X se gare, et un véhicule encore au parking ou au garage est vide, avec 4 sièges ou plus. La condition actuelle reste donc exacte : il faut un véhicule X qui tienne, avec tous ses bloqueurs, dans les places libres.
- **Un nouvel élagage, lui aussi exact : le siège perdu.** On précalcule, pour chaque position de tête et chaque couleur, le masque des sommes atteignables avec les éléments restants. Un `u16` suffit, puisque les sommes utiles ne dépassent pas 10. Le calcul se fait en remontant la file : `S[i] = S[i+1] | (S[i+1] << taille_i)`.
- **Tests et joueurs simulés.** Le test différentiel modèle/moteur doit couvrir la nouvelle règle. Les trois joueurs simulés en héritent sans changement.

**Générateur.**
- **Disposition à rebours.** Elle ne change pas.
- **Couleurs.** La couleur groupée est choisie parmi celles qui ont au moins deux véhicules de capacités différentes ; sinon, aucun piège n'est possible.
- **Plan témoin.**
  - Quand le plan gare un véhicule de la couleur groupée, il découpe sa capacité en parts de 2 et 3.
  - `emit` écrit ensuite ces parts comme des groupes, entrelacées avec les autres couleurs comme aujourd'hui.
  - Chaque groupe écrit vise le plus ancien véhicule garé de sa couleur qui a de la place (`first_room`). Il lui reste une somme de parts, donc au moins `taille` sièges : le moteur fait le même choix, et le témoin reste valable.
- **Vérifier que la mécanique compte.**
  - On compte les *pièges de remplissage* le long du témoin : des états où un véhicule libre de la couleur groupée, autre que le coup du témoin, mène à un siège perdu dans les embarquements suivants.
  - Seuil : au moins 1 piège sur un niveau normal, 2 sur un pic.
  - En campagne seulement, `lookahead_win` doit aussi baisser d'au moins 0,05 par rapport au même niveau dont la file est dégroupée. En mode infini, on se contente du compte de pièges.
  - Les bandes `look_band` et `slot_band` restent celles d'aujourd'hui.

**Interactions.**
- **Aimant.** Il fait passer devant des groupes entiers. Pour chaque véhicule garé, dans l'ordre d'arrivée, il prend les premiers éléments de sa couleur dont la taille tient dans les sièges restants. Aucun groupe n'est coupé.
- **Garages.** Rien ne change.
- **Par.** `compute_par` le calcule avec les groupes, comme aujourd'hui.
- **Mode infini.** Les groupes apparaissent à partir de n = 10 (15 en Facile, 1 en Expert), un niveau sur deux, choisi par (n, difficulté) seulement. Le coût de génération est négligeable.

**Introduction.**
- **Niveau 41.** Respiration faite main, identique dans les quatre campagnes. Une grille 4×5 ; une voiture et une camionnette de la couleur groupée, toutes deux libres ; une file 3, 3, puis 2, 2. Une bannière dit « Les groupes montent ensemble », et la main se pose sur la camionnette. En cas d'erreur, le siège perdu s'affiche et « Reprendre là » est offert (finition 2).
- **Niveaux 42 à 44.** Pratique : une couleur groupée, une marge d'au moins 2 places, au moins un piège.
- **Niveau 45.** Un pic, avec deux couleurs groupées.
- **Mode infini.** La même bannière s'affiche au premier niveau à groupes, avec une clé `seen` « groups », comme les conseils sur les garages ou les véhicules longs.

**Risque et parade.**
- **Le risque.** Un siège perdu qui tombe sans explication paraîtra injuste. Une tête qui « saute » un véhicule plus ancien surprend.
- **La parade.**
  - Un badge rouge et une défaite expliquée sur place (finition 2).
  - Le trait de la tête vers sa cible.
  - La pastille « +3 » de l'aperçu au doigt (finition 1).
  - Des groupes de 2 et 3 seulement, et une couleur entière groupée plutôt que des groupes épars.

**Coût.** M.

### Mécanique 2 : les barrières de couleur (C2, chercheur Claude)

**Règle.**
- **Données du niveau.** Un nouveau champ `LevelDef::barriers: Vec<BarrierDef { x, y, color, k }>` (`#[nserde(default)]`). Au plus 2 barrières par niveau ; k vaut 1 ou 2 (jusqu'à 3 en Expert). `validate()` exige une case dans la grille, libre, qui ne soit ni un garage ni la case de sortie d'un garage.
- **État.** Le compteur d'une barrière vaut k moins le nombre de véhicules de sa couleur déjà partis pleins. La barrière reste fermée tant que ce compteur est positif. On le déduit de l'état, sans rien stocker.
- **Coup.** Il ne change pas. Une barrière fermée est un obstacle comme un véhicule : un véhicule dont la voie la traverse avance, cogne et revient. Le moteur renvoie `TapResult::Blocked` avec un nouveau `Blocker::Barrier`.
- **Embarquement.**
  - Il ne change pas.
  - Chaque départ d'un véhicule plein de couleur C fait baisser d'un cran toutes les barrières C. Les voitures sorties d'un garage comptent comme les autres.
  - À 0, la barrière se lève pour de bon et sa case devient vide.
- **Défaite.** La règle commune couvre le cas nouveau. Toutes les voies restantes sont coupées, des places sont libres, et la tête n'a aucun véhicule garé : personne ne monte, donc rien ne part, donc rien ne s'ouvre, et la partie est perdue.
- **Ce qui la distingue de la « chaîne » du genre** (§1 de `design_recherche.md`). La chaîne pend à un véhicule et compte n'importe quel départ. La barrière est une case colorée qui peut couper plusieurs voies : servir une couleur y ouvre de l'espace.
- **Affichage.**
  - Une barrière levante, façon jouet, posée en travers de la case, peinte de la couleur C avec sa forme, et le chiffre k sur un panneau.
  - Le chiffre saute à chaque départ C. À 0, la barrière bascule avec un « clac ».
  - Quand un véhicule la cogne, les voies qu'elle coupe se hachurent pendant une seconde.

**Pourquoi c'est une vraie décision.**
- **Elle soude les deux couches du jeu, la file et le parking.**
- **Premier arbitrage : attendre l'ouverture, ou creuser tout de suite** un autre véhicule de la couleur voulue, plus enfoui et plus cher en places.
- **Second arbitrage : quel véhicule C garer pour ouvrir vite.**
  - Une voiture C (4) part bien avant un bus C (10) nourri par la même file.
  - Comme le plus ancien véhicule garé se remplit d'abord, garer le bus avant la voiture retarde l'ouverture.
- **L'anticipateur à 2 coups ne voit pas venir l'ouverture.** `lookahead_win` doit baisser, ce qui sert Difficile et Expert sans grossir le plateau.

**Solveur.**
- **Modèle.** Il garde, pour chaque barrière, le masque de sa case, et pour chaque véhicule, les barrières qui coupent sa voie. Dans `free_mask`, la voie doit être libre de `occ` et des barrières fermées.
- **Clé.** Elle ne change pas. Le nombre de départs de C se déduit de l'état : total des véhicules C, moins ceux du parking et des garages, moins ceux qui sont garés. Pour aller vite, `St` peut garder un masque des barrières fermées, mis à jour dans `board_color` au départ d'un véhicule ; ce masque n'entre pas dans la clé.
- **L'élagage reste exact, et devient plus fort.** Quand la tête X n'a aucun véhicule garé, personne ne monte, donc personne ne part. Aucune barrière ne s'ouvre donc avant qu'un véhicule X se gare. Dans `closure`, un véhicule dont la voie traverse une barrière fermée compte donc comme « jamais » pour ce calcul.
- **Le graphe reste sans cycle.** Une barrière se comporte comme un bloqueur qui partirait au k-ième départ de C. Le témoin la respecte (voir le générateur), et le solveur vérifie.

**Générateur.** La barrière se pose après le plan, sans toucher ni la disposition ni la file.
1. **Mesurer le témoin.** On le rejoue dans le modèle. On note t(C, k), le coup après lequel a lieu le k-ième départ de C, et e(v), le rang de sortie de chaque véhicule.
2. **Choisir une case.** Une case vide reçoit une barrière (C, k) à trois conditions :
   - tous les véhicules dont la voie la traverse sortent après t(C, k) ;
   - elle coupe au moins une voie ;
   - elle n'est pas la case de sortie d'un garage.

   Le témoin reste alors valable tel quel.
3. **Préférer** :
   - une case qui coupe la voie d'un véhicule libre au départ, d'une couleur demandée avant t(C, k) : c'est le leurre « libre mais barré » ;
   - une couleur C différente de celle des véhicules barrés ;
   - un t(C, k) placé dans les deux premiers tiers du témoin.
4. **Vérifier et mesurer.** On relance le solveur et les mesures. La mécanique compte si `lookahead_win` avec barrière ne dépasse pas sa valeur sans barrière moins 0,05, ou si `min_slots` monte. Ensuite, les bandes habituelles s'appliquent.

En mode infini, cela fait un placement, un appel au solveur et 12 parties de l'anticipateur de plus par tentative : quelques millisecondes, bien sous le budget de 300 ms. Avec 12 parties, `lookahead_win` avance par pas d'environ 0,08 : le seuil de 0,05 n'y a pas de sens. On y garde seulement le test structurel : la barrière doit couper la voie d'un véhicule « libre mais barré ».

**Interactions.**
- **Aimant.** Rien ne change : il réordonne la file, pas les départs déjà faits.
- **Annuler.** L'état restauré se déduit de lui-même.
- **Garages.** Jamais de barrière sur un garage ni sur sa case de sortie. Elle peut en revanche couper la voie d'une voiture de garage, d'après son rang de sortie dans le témoin.
- **Par.** Le solveur le calcule avec les barrières.
- **Groupes.** Les deux mécaniques sont compatibles : une couleur groupée peut être celle d'une barrière.
- **Mode infini.** Les barrières apparaissent à partir de n = 20 (25 en Facile, 5 en Expert).

**Introduction.**
- **Niveau 46.** Respiration faite main. Une grille 4×5 :
  - une barrière rouge, k = 1, coupe la voie de la seule voiture bleue ;
  - une voiture rouge est libre ;
  - la file : rouges ×4, puis bleus ×4.

  Une bannière dit « Fais partir un rouge pour lever la barrière ». Toucher la voiture bleue d'abord la fait cogner : c'est la leçon.
- **Niveaux 47 à 49.** Pratique, avec une barrière k = 1.
- **Niveau 50.** Un gros pic, avec groupes et barrière.

**Risque et parade.**
- **Le risque.** On peut ne pas voir qu'une voie est coupée. Une couleur C trop enfouie peut aussi n'ouvrir jamais à temps, ce qui frustre.
- **La parade.**
  - Les hachures au cognement.
  - L'aperçu au doigt, qui montre la barrière comme obstacle.
  - Un compteur toujours visible.
  - Au plus 2 barrières par niveau, et un t(C, k) dans les deux premiers tiers du témoin.

**Coût.** M.

### Où les introduire : un chapitre 2

Insérer ces mécaniques dans les niveaux 1 à 40 obligerait à régénérer les campagnes et à monter `CAMPAIGN_VERSION`. Cela effacerait la progression et les étoiles par niveau de chaque campagne. Le portefeuille et `stars_earned` restent, si bien que les mêmes étoiles se regagneraient. Ce serait le deuxième effacement de Normal et de Difficile, et le joueur devrait rejouer quinze niveaux avant de voir la nouveauté.

Je propose plutôt d'ajouter les **niveaux 41 à 60** à chaque campagne, ouverts selon le réglage 2. Les niveaux 41 et 46 sont faits main et identiques partout, comme les tutoriels 1 à 3. Les autres viennent de `campaign_params(41..=60)`, sur une progression de 0,6 à 1,0, avec les mêmes dents de scie. Il faut aussi :
- passer `CAMPAIGN_LEN` à 60 ;
- ajouter une deuxième page à la grille des niveaux ;
- étendre `genlevels` et les tests.

| Niveaux | Rôle | Contenu |
|---|---|---|
| 41 | respiration, fait main | Groupes : présentation |
| 42–44 | pratique | une couleur groupée, marge d'au moins 2 |
| 45 | pic | deux couleurs groupées |
| 46 | respiration, fait main | Barrières : présentation |
| 47–49 | pratique | une barrière, k = 1 |
| 50 | gros pic (pas en Facile) | groupes et barrière |
| 51–59 | jeu libre, pic au 55 | au plus 2 mécaniques par niveau |
| 60 | gros pic (pas en Facile) | les deux, k = 2 |

**Une variante moins chère.** Introduire les mécaniques aux respirations 16 et 21, régénérer les campagnes et monter `CAMPAIGN_VERSION`, au prix de l'effacement décrit plus haut.

**Ordre de travail conseillé.**
1. La règle commune de défaite et les groupes : moteur, modèle et test différentiel.
2. Les barrières.
3. Le chapitre 2 et `genlevels`.
4. Les finitions 1 à 3, dont les deux mécaniques ont besoin pour rester lisibles.

## 3. Les finitions, par ordre d'importance

Ce que `play.rs` fait déjà n'est pas reproposé : alerte de la dernière place, secousse du bloqueur, note d'embarquement qui monte, tolérance du toucher, indice après plusieurs échecs, rebonds d'apparition et de départ.

1. **Aperçu au doigt** (C19 + G20, S–M). Sur le parking, maintenir 150 ms un véhicule montre sa route (pointillés verts jusqu'au bord, ou rouges jusqu'à l'obstacle éclairé : véhicule, garage, barrière), la place visée et une pastille « +n » des passagers qui monteront. Relâcher sur le véhicule joue, glisser dehors annule, un tap court joue au relâchement : le coup part aujourd'hui à l'appui (`is_mouse_button_pressed`, `main.rs`), à changer.
2. **Défaite expliquée et point de non-retour** (C20 + G19, M). À la défaite, la carte opaque devient un bandeau en bas, le plateau reste visible, la cause s'éclaire en place (tête et bloqueurs, « il fallait 3 places, il en restait 1 », siège perdu, barrière fermée). Une frise sous le titre marque le dernier état gagnable, par dichotomie avec `solve_state` sur l'historique d'Annuler (6 appels de 50 000 nœuds environ ; il remonte au plus au dernier Aimant, qui le vide, et 60 états) ; bouton « Reprendre là », qui compte comme un Annuler (réglage 1), gratuit en Facile et Normal, une charge d'Annuler en Difficile et Expert.
3. **Lecture de la file** (C21 + G18, S). Dans la foule, un petit écart sépare les séries de couleurs et une bulle « ×n » avec la forme coiffe chaque série de 3 ou plus, en permanence. Un appui long sur une personne ou un véhicule garé éclaire tous les véhicules de sa couleur au parking et les garages dont la prochaine voiture l'a ; le reste passe à 60 %.
4. **Indices gradués** (C24, S). L'indice automatique (après 2, 3, 4 ou 5 échecs) donne d'abord la couleur à déterrer et le véhicule que vise `feasible`, à l'échec suivant le véhicule à libérer en premier, ensuite seulement la suite de coups d'aujourd'hui, avec la banderole et le halo existants. En Expert, seulement les deux premiers temps.
5. **Vibrations et confort** (C23 + G20, S–M). Trois interrupteurs dans l'écran des réglages, à côté du son : vibrations Android (10 ms au toucher, 20 ms au départ plein, un motif court à la victoire, rien sur un cognement répété ; aucune sur le web), vitesse des animations ×1 ou ×2, mouvement réduit (ni rebond ni secousse). Sans les traces de pneus, qui encombrent la grille.
6. **Cascades et tassement** (G16, en partie, S). Quand deux départs ou plus s'enchaînent en moins d'une seconde, une pastille « ×2 », « ×3 » monte au-dessus des places et le klaxon grimpe d'un demi-ton ; au toucher, le véhicule se tasse 60 ms avant de partir.

## 4. Réglages qui valent le coup

1. **Annuler ne coûte plus que la 3ᵉ étoile** (C10, G10).
   - **Aujourd'hui.** Tout bonus ramène à ★ (`boosted`).
   - **Proposé.**
     - + Place ou Aimant : ★.
     - Annuler, ou « Reprendre là » : ★★ au mieux.
     - ★★★ : aucun bonus, et le par tenu.
   - **L'effet.** Annuler redevient un outil d'exploration qu'un bon joueur ose utiliser, sans qu'on puisse forcer ★★★ à coups d'essais.
   - **Le trou de l'Expert se comble aussi** (C11). Là, le par vaut souvent les 4 places ouvertes, si bien que ★★★ y égale ★★. Avec ce réglage, la 3ᵉ étoile y redevient « aucune annulation », sans second par.
2. **Le chapitre 2 s'ouvre par les étoiles de la campagne.**
   - **La condition.** Les niveaux 41 à 60 s'ouvrent au premier des deux : le niveau 40 fini, ou 60 étoiles sur 120 dans les niveaux 1 à 40 (somme des `level_stars`).
   - **Le compteur.** Il est propre à la campagne, contrairement à `stars_earned` : une sauvegarde migrée a déjà `stars_earned = 2 × victoires` et passerait n'importe quel seuil global.
   - **Un index à part.** Le chapitre 2 a son propre index de progression, par exemple `unlocked2` par difficulté. Aujourd'hui, `set_done(i)` monte `unlocked` à `i + 1`, et la grille ouvre tout niveau d'index inférieur ou égal. Une victoire au niveau 41, atteint par le raccourci des étoiles, ouvrirait donc tous les niveaux sautés du chapitre 1. `set_done` doit, au-delà du 40, monter `unlocked2` seul.
3. **Articles de prestige gagnés par une prouesse** (C13, version légère).
   - **Le constat.** Aujourd'hui, les articles apparaissent après 38 à 50 victoires, un seuil qu'un joueur ayant fini deux campagnes a déjà franchi.
   - **Le réglage.** Le dernier article de chaque rayon s'obtient par une prouesse plutôt que par un nombre de victoires :
     - motif Étoiles : un niveau Expert ★★★ ;
     - thème Bonbon : un chapitre 2 fini ;
     - Couronnes : 10 niveaux ★★★ en Difficile ;
     - Feu d'artifice : un niveau « très difficile » ★★★.
   - **Le reste.** Les prix ne changent pas, un article déjà acheté reste acquis, et la condition s'affiche sur l'article grisé. Les compteurs viennent de `stars` par campagne. Le carnet complet de C13 viendra après, s'il le faut.
4. **Une réserve pleine rapporte une étoile** (G9). Quand `record_win` n'a rien à donner, parce que les trois réserves sont à 5, la victoire crédite 1 étoile. Seul `star_wallet` augmente, pas `stars_earned`, pour n'avancer ni l'ouverture de l'Expert ni celle du chapitre 2.
5. **L'Expert mêle les mécaniques plus tôt.**
   - **Chapitre 2.** Une seule pratique par mécanique (42 et 47), puis des mélanges dès le niveau 48.
   - **Mode infini.** Groupes dès n = 1, barrières dès n = 5, au plus 2 mécaniques par niveau.
   - **Le reste ne change pas.** Les 4 places ouvertes et les bandes de l'anticipateur restent. L'Expert se distingue ainsi par le raisonnement qu'il demande, pas seulement par une place de moins.

## 5. Pour plus tard

- **Le banc (C1)** : la plus riche en décisions (asseoir la tête fait de la file un choix), mais un second verbe : coups non-véhicules dans `Solve`, `replay`, l'indice et les trois bots, élagage sur deux couleurs, bandes à remesurer, recoupe l'Aimant ; première candidate de la v0.4.
- **Défi du jour (C16 + G13, avec un modificateur de G14)** : graine tirée de la date, essais libres, archive, partage sans spoiler, même niveau en natif et en WASM.
- **Plaque de déviation (G2)** : voies coudées fixes, élagage et clé intacts, mais il faut toucher la disposition à rebours.
- **Plaque tournante cadencée (C3)** : le temps compté en sorties sur une seule voiture, avec un blocage mutuel nouveau à signaler.
- **Covoiturage bicolore (C6 + G1)** : convergent, mais la clé déborde (environ 7 bits de plus par place, pour 28 libres) et l'effet tient surtout à plus de pression sur les places.
- **Taxi blanc (C5)** : joker de comptage qui reprend la règle du siège perdu, mais exige le bandeau de bilan par couleur (seconde moitié de C21).
- **Places courtes (C7)** : levier de réglage fin pour l'Expert, qui crée peu de décisions par lui-même.
- **Leçons de bonus et niveaux à outils (C9 + C18)** : niveaux qu'on ne gagne pas sans bonus, une fois le solveur capable de jouer + Place et l'Aimant.
- **Marche arrière (C12)** : bonus de décision qui renvoie au parking un véhicule garé vide, compatible avec les barrières.
- **Série « Service de 5 » (G15)** : cinq niveaux avec une réserve de bonus fixe, le meilleur cadre pour rendre les bonus décisifs.
- **Joueur simulé « humain » et étroitesse (C15, avec la mesure de G12)** : régler l'Expert sur un humain plutôt que sur l'anticipateur, en calcul hors ligne.
- **Histogramme local (C17)** : situer sa partie parmi des parties simulées gagnantes, ancré sur `min_slots`.
- **Musique conduite par le jeu (C22 + G17)** : une harmonie qui avance à chaque départ, avec son propre volume.
- **Second par sur l'occupation moyenne (C11)** : seulement si la 3ᵉ étoile reste trop facile en Expert malgré le réglage 1.

## 6. Écartées

- **Chariots poussables (C8)** : coût L, et ils cassent la garantie d'un graphe de blocage sans cycle.
- **Convoi remorqué (G5)** : déjà dans le genre (§1 de `design_recherche.md`), et la décision est pauvre : prendre deux places d'un coup.
- **File à double quai (G7)** : surcharge l'écran en portrait, le générateur serait difficile à écrire, et l'embarquement automatique sur deux têtes facilite le jeu sans créer de choix.
- **Bornes à bascule (G4)** : toutes basculent à chaque sortie, ce qui pousse à compter la parité et à tâtonner ; la plaque tournante sert mieux le temps.
- **Place réservée ou prioritaire (G6)** : l'affectation automatique ne laisse aucune décision, et la priorité casse la règle « le plus ancien d'abord ».
- **Pivot, Passe-droit, Annuler illimité (G10)** : Pivot soulage trop et change les voies, Passe-droit double l'Aimant, un Annuler illimité forcerait ★★★ ; l'idée de séparer le confort passe dans le réglage 1.
- **Trousse rechargée (C10)** : redondante avec la réserve plafonnée (v0.2.1) et le prix en étoiles (v0.2.3) ; sa part sur Annuler passe dans le réglage 1.
- **Expert certifié par paliers (C14)** : retirer les bonus palier par palier double les étoiles (★★★ = sans bonus) ; les mécaniques en plus, c'est le chapitre 2 et le réglage 5.
- **Phares des véhicules libres (G18, en option)** : ils montrent ce que le joueur doit lire lui-même, ce qui retire la lecture du plateau, cœur du jeu.
- **Liseré rouge d'impasse dans l'aperçu (C19, en option)** : oracle trop fort en cours de partie ; le point de non-retour (finition 2) apprend la même chose après coup.
- **Déjà faits (G8, G9, G11, G12, médailles de G13)** : déblocage présenté et réserve plafonnée (v0.2.1), Expert réglé sur les bots (v0.2.2), étoiles et Boutique (v0.2.3) ; de G9 ne reste que l'excédent (réglage 4).

## Annexe : où est passée chaque idée

- **Retenues** : C4 et G3 (groupes) ; C2 (barrières).
- **Finitions** : C19 et G20 ; C20 et G19 ; C21 et G18 ; C24 ; C23 (avec G20) ; G16.
- **Réglages** : C10 et G10 (Annuler) ; C13 (prestige) ; G9 (excédent). Le chapitre 2 et le réglage de l'Expert viennent de la supervision.
- **Plus tard** : C1 ; C16 et G13 (défi) ; G14 ; G2 ; C3 ; C6 et G1 ; C5 ; C7 ; C9 et C18 ; C12 ; G15 ; C15 et G12 (mesure) ; C17 ; C22 et G17 ; C11.
- **Écartées** : C8, G5, G7, G4, G6, G10 (Pivot, Passe-droit, Annuler illimité), C10, C14, G18 (phares), C19 (liseré).
- **Déjà faites** : G8, G9, G11, G12, G13 (médailles).
