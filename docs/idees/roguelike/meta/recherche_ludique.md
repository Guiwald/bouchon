# La Tournée jubilatoire : ce qui fait le plaisir des meilleurs roguelikes, et une méta qui fait aller plus loin

Cette recherche répond à une demande du joueur-propriétaire. Il veut qu'on puisse **récupérer des choses entre deux runs**, et que ces choses permettent **d'aller plus loin** ensuite. Il veut aussi les éléments les plus ludiques des meilleurs roguelikes.

**Comment lire ce document.**
- **MB1 à MB21** sont mes éléments pour la Tournée (§2).
- **[1], [2]…** renvoient aux sources du §5. Je n'y cite que des pages que j'ai ouvertes moi-même. Les citations passent par un outil de lecture qui résume : je paraphrase donc, sans guillemets.
- **(calcul)** signale un chiffre que j'ai calculé. **(hypothèse)** signale un chiffre que rien ne mesure encore.
- **« Le plan »** désigne `../plan.md`. Les familles (a), (a′), (b) et (c) sont celles de son §4.2 : (a) avant la génération, (a′) morsure jusqu'au par, (b) marge, (c) verbe nouveau.
- **M2-1 à M2-20** désignent les éléments de Gemini (`gemini/m2_elements_ludiques.md`).

**Ce que cette proposition change au plan.** Le plan a choisi une méta **horizontale** : elle élargit le choix, elle ne rend pas plus fort (§1, §5.16, verdict de C20 au §10). La demande du joueur la renverse. Je propose une méta **verticale et bornée**, entièrement dans la famille (b), la marge. Chaque niveau reste prouvé gagnable sans rien. Le §1.13 dit ce que cela change à la cible de deux runs gagnées sur trois (question 2 du §9 du plan). `plan.md` n'est pas modifié : c'est une proposition.

---

## 1. Synthèse pédagogique : d'où vient le plaisir

### 1.1 Le vocabulaire

- **Run** : une partie longue, qu'on gagne ou qu'on perd en entier. Ici, une Tournée de 8 niveaux.
- **Méta-progression** (ou « méta ») : ce qui reste d'une run à l'autre.
  - **Verticale** : elle rend plus fort (plus de vie, plus d'outils au départ).
  - **Horizontale** : elle donne plus de choix (nouvelles reliques, nouveaux départs), sans rendre plus fort.
- **Build** : l'ensemble cohérent qu'on assemble pendant une run (reliques, bonus, style de jeu).
- **Synergie** : deux éléments qui valent plus ensemble que séparément. Un **build cassé** est un build dont les synergies dépassent ce que le jeu semblait prévoir.
- **Hub** : l'écran ou le lieu où l'on revient entre deux runs.
- **Compendium** : le catalogue de tout ce qu'on a découvert.
- **Juice** : la cascade de petits retours (son, rebond, particules, pause) qui rend une action vivante.
- **Boucle de maîtrise** : on joue pour devenir meilleur. **Boucle de compulsion** : on joue pour la prochaine récompense.

### 1.2 Deux boucles : la maîtrise et la compulsion

**La théorie de l'autodétermination.** Elle dit que la motivation durable vient de trois besoins : la **compétence** (sentir qu'on progresse), l'**autonomie** (choisir) et le **lien** (aux autres, à un monde). Ryan, Rigby et Przybylski l'ont appliquée au jeu vidéo en 2006 [30]. L'autonomie et la compétence ressenties vont avec le plaisir, les préférences et le bien-être ; elles prédisent aussi le jeu futur. Leur questionnaire, PENS, nomme ce qui nourrit chaque besoin [29] :
- la compétence : un retour clair et constant, des commandes qu'on maîtrise vite ;
- l'autonomie : des choix sur les buts et les stratégies.

**La boucle de compulsion.** Joseph Kim la définit comme une chaîne d'activités répétée pour une récompense chimique : anticipation, action, récompense [32]. Elle vient du conditionnement en cage de Skinner. Les récompenses à ratio variable la renforcent. Kim range les machines à sous et *Farmville* parmi les jeux qui ne tiennent que par elle. Son texte vise la rétention et la monétisation ; il déconseille quand même les minuteurs de rendez-vous.

**Pourquoi la compulsion seule s'use.** Alexandre Mandryka la résume ainsi : on baisse l'efficacité des outils du joueur, on lui montre la solution, et on recommence [33]. Si les adversaires montent au même rythme que les améliorations, le joueur qui cherche la maîtrise trouve la boucle vide de sens. **C'est le piège n° 1 d'une méta verticale** : une Tournée qui durcirait toute seule à mesure qu'on s'améliore rendrait la méta inutile.

**Ce que dit la recherche sur les récompenses.** La méta-analyse de Deci, Koestner et Ryan (1999, 128 études) est nette [31] :
- les récompenses données pour avoir simplement participé minent l'intérêt spontané pour la tâche (d = −0,40) ; celles données pour avoir fini (−0,36) ou bien réussi (−0,28) aussi, un peu moins ;
- les récompenses tangibles et attendues font de même ;
- **le retour positif, lui, augmente l'intérêt** (d = +0,33).

Ces études portent sur des tâches de laboratoire, pas sur des jeux. Elles donnent quand même une règle simple : **une récompense de méta doit ressembler à une mesure de ce qu'on a fait, pas à un salaire pour être venu.**

**Les règles que j'en tire pour la Tournée.**
1. Ne jamais récompenser la présence : ni bonus de connexion, ni « joue 10 runs ».
2. Mesurer la distance et les prouesses, et le montrer clairement (compétence).
3. Laisser choisir : réglages, départs, difficulté (autonomie).
4. Ne jamais durcir la Tournée en silence quand le joueur s'améliore. C'est lui qui choisit de souffrir (§1.3).
5. Garder le hasard **avant** les décisions, jamais en récompense surprise du genre machine à sous.

### 1.3 La méta verticale qui fait plaisir

**Progresser même en perdant.** C'est le point commun des meilleurs exemples.
- *Slay the Spire* : chaque run, finie ou ratée, donne des points qui ouvrent de nouveaux personnages, cartes et reliques [12].
- *Hades* : l'histoire avance sans qu'il faille gagner. Après une défaite, on revient à la Maison, on entend de nouveaux dialogues, on débloque armes et améliorations [19].
- *Dead Cells* : Sébastien Bénard veut une vraie sensation de progrès même quand la run s'arrête plus tôt qu'on l'aurait voulu. Il veut aussi que la force du personnage suive l'adresse du joueur, et que le défi soit de maîtriser ce qu'on a déjà [25].

**Une puissance douce, qui ne remplace pas l'apprentissage.** Le mode Dieu de *Hades* rend Zagreus un peu plus solide après chaque mort : 20 % de dégâts en moins au départ, 2 % de plus à chaque mort, 80 % au plus. On l'active ou on le coupe quand on veut. Greg Kasavin explique pourquoi : les ennemis ne sont pas affaiblis ; le joueur étudie toujours ce qui l'a battu [21].

**Un filet pour le débutant.** Au départ d'une run de *Slay the Spire*, Neow offre quatre bénédictions si la run précédente a atteint le boss du premier acte. Sinon, elle n'en offre que deux, toutes deux sûres : des points de vie en plus, ou trois combats où les ennemis n'ont qu'un point de vie [13].

**Une méta réversible.**
- *Vampire Survivors* vend des améliorations permanentes contre l'or ramassé. Chaque achat renchérit tous les autres. Un bouton rend tout l'or, ou presque. Une amélioration au maximum peut être désactivée [16].
- *Hades* : une clé chthonienne remet le Miroir de la Nuit à zéro et rend toute l'Obscurité dépensée [22].
- *Hades II* a des cartes d'Arcanes. On les active avec une capacité limitée, la Prise, qui monte jusqu'à 30. Certaines cartes s'éveillent à une condition. On peut enregistrer et nommer plusieurs jeux de cartes [24]. La puissance devient un petit puzzle de composition.

**La méta aide les joueurs du milieu.** Scott LaGrasta répond à une critique de Mark R. Johnson : les déblocages affaibliraient la boucle « mourir, analyser, recommencer » [28]. Il cite *FTL*, où les joueurs se polarisent : beaucoup ne battent pas le mode facile, d'autres battent le difficile ; un petit groupe ne gagne en normal qu'avec des vaisseaux débloqués. Pour lui, une boucle un peu affaiblie vaut mieux qu'un joueur qui abandonne. Les déblocages servent de panneaux indicateurs. Et la présence de parties faciles ne retire rien au plaisir des difficiles.

**On choisit soi-même de souffrir.** Le Pacte de *Hades* s'ouvre après la première victoire. Il durcit le jeu au choix du joueur, et paie en récompenses rares [20]. C'est la réponse au piège de Mandryka [33] : la méta rend plus fort ; le joueur décide ensuite où remettre de la difficulté.

**Les leçons pour la Tournée.**
- La méta rapporte à chaque run, même perdue, en proportion de la distance parcourue.
- Elle est **bornée** : une poignée de rangs, atteints vite (§1.13).
- Elle est **réversible** : remise à zéro gratuite, interrupteur pour jouer sans.
- Elle n'est jamais mangée par un durcissement automatique.
- Elle donne surtout de la **marge** et des **options**, pas des chiffres sans visage.

### 1.4 Les synergies et les builds cassés

- **Balatro.** Le score multiplie des jetons par un multiplicateur depuis le premier prototype, fin 2021. LocalThunk dit que l'idée lui a semblé naturelle ; elle vient du jeu de score de *Luck be a Landlord* [3]. Il cherche des synergies qui orientent le joueur vers des directions intéressantes [1]. Il a retouché chaque Joker au moins une fois. Un Joker trop fort écrase les stratégies voisines ; il le règle à l'instinct, en changeant un nombre [1]. Un Joker peut être trop fort de façon amusante. Mais s'il devient le chemin le plus facile, le joueur cesse d'explorer [2]. Ce qui le réjouit, ce sont les stratégies émergentes auxquelles il n'avait pas pensé [2].
- **The Binding of Isaac.** Environ 70 % des objets se cumulent, et chacun modifie Isaac. McMillen voulait un jeu qui paraisse sans fin et vivant [9].
- **Slay the Spire.** Anthony Giovannetti dit que les combos et les synergies fortes sont une marque de fabrique de Mega Crit. Le jeu est solo : un combo très fort ne frustre aucun adversaire. L'équipe voulait aussi qu'aucune stratégie ne domine [11].
- **Vampire Survivors.** Une arme évolue quand elle est au maximum, qu'on possède un objet passif précis et qu'on ouvre un coffre [15]. On ne cherche plus un bon objet isolé : on cherche la moitié qui manque.

**Ce qui produit le plaisir.** On a l'impression d'avoir *trouvé* la combinaison, pas de l'avoir reçue. Le jeu doit donc laisser de la place à l'excès, tant que l'excès reste un choix parmi d'autres.

**La traduction pour la Tournée.** On ne casse jamais la physique du parking : la preuve du solveur en dépend. On peut casser **l'économie** : les tickets, les cascades, le kiosque. Et le plateau offre déjà une vraie tension entre deux styles (MB15) :
- **tenir le par**, c'est garder peu de places occupées ;
- **faire des cascades**, c'est garder plusieurs véhicules prêts à partir ensemble, donc occuper plus de places.

Deux familles de reliques peuvent tirer chacune d'un côté. Le build naît alors du plateau lui-même.

### 1.5 La découverte et les premières fois

- **Le jeu qui grandit.** Les joueurs d'*Isaac* croient avoir fini en battant Mom. Ils découvrent un nouveau chapitre, six nouveaux boss et un nouveau boss final. Chaque personnage débloqué ouvre encore plus de contenu. McMillen voulait retrouver le sentiment de découverte du premier *Zelda* [9].
- **Ce qu'on n'a pas encore vu.** Dans la collection de *Balatro*, un Joker débloqué reste « non découvert » tant qu'on ne l'a pas tenu en main au moins une fois [4].
- **L'histoire qui avance à chaque retour.** Dans *Hades*, chaque défaite ramène à la Maison et à de nouveaux dialogues [19].
- **Un contre-exemple.** Dans *Blue Prince*, Mark Brown a parfois la solution d'une énigme sans pouvoir l'appliquer, faute d'avoir tiré les bonnes pièces. Une mauvaise journée finit alors en queue de poisson. Il trouve que le jeu ne respecte pas son temps [27].

**Ce qui produit le plaisir.** Une première fois est un petit cadeau : il faut la marquer. Et la découverte doit venir de ce qu'on fait, pas d'un tirage qui empêche d'agir. *Bouchon !* a ici un avantage : l'information est parfaite, donc ce qu'on comprend, on peut toujours l'appliquer.

### 1.6 La collection et le compendium

- **Balatro.** Une page de collection montre chaque Joker, avec son état. Un Joker gagne un autocollant de la mise jouée s'il était en main quand on a battu l'Ante 8 (le 8ᵉ palier, celui qui fait gagner la run) [7]. L'autocollant d'or marque la mise la plus dure. Un succès demande l'or sur chaque Joker [7].
- **L'effet du but proche.** Kivetz, Urminsky et Zheng ont suivi une carte de café « dix achetés, un offert ». Les clients achètent plus souvent à mesure que le café gratuit approche. Une carte de 12 cases dont 2 déjà tamponnées se remplit plus vite qu'une carte de 10 cases vides [34].
- **Le progrès offert.** Nunes et Drèze ont fait la même expérience dans une station de lavage. Avec 2 tampons offerts sur une carte plus longue, 34 % des clients vont au bout, contre 19 % avec une carte vide [35].
- **Une idée à ne plus citer comme acquise.** L'effet Zeigarnik dit qu'on retient mieux une tâche inachevée. Sa fiabilité est contestée. Des répliques n'ont trouvé aucune différence. Une méta-analyse de 2025 (Ghibellini et Meier) ne trouve aucun avantage de mémoire. Elle confirme en revanche une tendance générale à **reprendre** une tâche interrompue : l'effet Ovsiankina [37].

**Ce qui produit le plaisir.** Une collection rend visible le chemin parcouru et celui qui reste. Une barre presque pleine attire. Mais ces outils viennent du marketing de fidélité : ils sont efficaces, donc à doser. Rien de puissant ne doit se cacher derrière les 100 %.

### 1.7 Les déblocages célébrés et les quêtes

- **Balatro.** 45 Jokers sur 150 sont verrouillés au départ. Chacun a sa condition, affichée, avec la progression quand elle se cumule [4]. Quelques exemples :
  - gagner une run sans jouer de paire ;
  - atteindre l'Ante 4 ;
  - **perdre 5 runs**. Cette condition ouvre Mr. Bones, le Joker qui sauve d'une défaite. La consolation devient un outil.
- **Isaac.** Ses secrets se débloquent par des défis, des jalons et des objectifs cachés : 178 dans *Rebirth*, 641 avec les extensions [10]. Magdalene demande d'avoir 7 cœurs rouges à la fois, et Cain d'avoir 55 pièces à la fois. J'y lis, c'est mon interprétation, des conditions qui annoncent ce qu'elles ouvrent.
- **Hades.** La Liste des prophéties s'achète à la Maison. Elle demande par exemple de prendre tous les dons d'un dieu, ou d'obtenir les six armes, et paie en ressources rares [23].
- **Vampire Survivors.** Une longue liste de succès pousse à essayer d'autres personnages et d'autres stratégies [18]. Les défis ouvrent des niveaux, des armes, des personnages, et même des modes, dont le mode sans fin [15].

**Ce qui produit le plaisir.** Une quête bien faite est un **conseil déguisé** : elle fait essayer une manière de jouer qu'on n'aurait pas tentée. Et sa récompense a la forme de ce qu'elle a fait pratiquer. C'est le contraire d'une quête de présence (§1.2).

### 1.8 Le choix d'un départ

- **Balatro.** 15 jeux de cartes, chacun avec une règle. Le Rouge donne une défausse de plus par manche. Le Noir donne une place de Joker de plus, mais une main de moins. Le Jaune donne 10 $ de plus au départ [5]. On en ouvre de nouveaux en découvrant des objets de la collection, en gagnant avec un jeu précis ou sur une mise précise [5]. Les 8 mises (les paliers de difficulté) progressent **jeu par jeu** : il faut gagner la mise courante avec ce jeu pour ouvrir la suivante [6].
- **Slay the Spire.** Des personnages différents, et 20 niveaux d'Ascension cumulatifs, chacun ouvert par une victoire [12].
- **Ce qui produit le plaisir.** Un départ différent change la valeur de tout ce qu'on trouve ensuite. La même relique devient bonne ou mauvaise selon le départ. On rejoue le même jeu avec d'autres yeux.

### 1.9 La fin qui s'emballe

- **Balatro.** Battre l'Ante 8 gagne la run. On peut ensuite continuer en mode sans fin pour battre son record. Les exigences montent beaucoup plus vite ; à l'Ante 39, le score déborde et le jeu ne peut plus comparer [8].
- **Vampire Survivors.** Un mode sans fin fait partie des modes qu'on débloque [15].
- **La règle du pic et de la fin.** On juge une expérience surtout sur son moment le plus fort et sur sa fin, presque pas sur sa durée. Dans l'expérience de l'eau froide (Kahneman et al., 1993), la plupart choisissent de refaire l'essai le plus long, qui finit un peu moins froid. La règle a ses limites : elle prédit moyennement, et vaut surtout pour des expériences au début et à la fin nets [36]. Une run en est une.

**Ce qui produit le plaisir.** Un build qui tourne enfin à plein mérite un tour d'honneur. Sans lui, la run s'arrête au moment précis où elle devenait grisante.

### 1.10 Les runs quotidiennes

- **Spelunky.** Un seul essai, les mêmes niveaux pour tous, un classement. Mike Rose s'est mis à jouer le jeu normal comme un entraînement pour la quotidienne. Les joueurs partageaient leurs vidéos : un jeu solo devenait social [26].
- **Slay the Spire.** Chaque jour, trois modificateurs tirés d'une douzaine, jamais les mêmes deux jours de suite. Par exemple, deux cartes d'une autre classe au départ, ou une malédiction après chaque boss contre trois reliques au départ. L'auteur y voit des arbitrages intéressants plutôt qu'une punition [14].

**Ce qui produit le plaisir.** Un rendez-vous court, égal pour tous, avec une règle qu'on ne croise pas ailleurs. Le plan prévoit déjà la Tournée du jour (§3.5 du plan) ; la méta doit s'y effacer, pour l'équité (MB21).

### 1.11 La montée en puissance ressentie, et l'alternance tension–soulagement

- **Pendant la run.** Dans *Isaac*, les objets sont tirés au hasard, mais conçus pour que le personnage grandisse au fil de la run [9]. Dans *Vampire Survivors*, des phases où l'on domine confortablement alternent avec des vagues plus tendues ; c'est ce rythme qui tient le joueur dans le flow, l'état où défi et adresse s'équilibrent [18].
- **Une jauge basse et unique.** Dans *Into the Breach*, le réseau électrique ne compte que 7 points. Chaque ville perdue en coûte un ; à zéro, la partie est finie. Les robots, eux, se réparent après chaque combat [41]. La tension se concentre sur une seule chose qu'on voit.
- **Entre les runs.** La puissance se ressent quand on voit d'un coup ce qu'on n'aurait pas pu faire avant : atteindre l'heure de pointe pour la première fois, finir avec un klaxon de rab.

**Ce qui produit le plaisir.** Le soulagement n'existe que s'il y a eu de la tension. Et la puissance n'a de goût que si le joueur se souvient d'avoir été plus faible.

### 1.12 Le juice des écrans de méta

- **Les deux conférences de référence.** *Juice it or lose it*, de Martin Jonasson et Petri Purho [38]. *The Art of Screenshake*, de Jan Willem Nijman (Vlambeer), en novembre 2013 : une trentaine de petits réglages, ajoutés un à un à un jeu de tir simple [39].
- **L'avertissement.** Folmer Kelly, en 2014 : à force de soigner l'effet visuel, on perd en immersion, et on oublie le contexte [40].
- **Balatro.** Un ami a suggéré à LocalThunk un score en flammes pour les grosses mains. Il a d'abord détesté l'idée, puis l'a trouvée parfaite pour le jeu [3].
- **Vampire Survivors.** L'animation d'ouverture des coffres reprend le savoir-faire des graphismes de machines à sous de Luca Galante [15]. Selon lui, son passé dans le jeu d'argent n'a influencé que ces ouvertures de coffre [17].

**La règle pour *Bouchon !*.** Le plateau reste sobre pendant qu'on réfléchit. Le juice se déclenche aux moments de récompense : un départ en cascade, la fin d'un niveau, le kiosque, le bilan, un déblocage. Et le juice de méta montre **ce que le joueur a fait**, pas un tirage au sort.

### 1.13 Ce que cela veut dire pour la Tournée

**Une méta verticale sans toucher la preuve.** Tout ce que la méta donne entre dans la famille (b), la marge : des klaxons, des bonus, des tickets, des articles au kiosque, des sondes. La promesse du plan tient donc telle quelle : **chaque niveau est prouvé gagnable avec les seules places ouvertes et sans aucun bonus**. La méta ne change ni le générateur, ni le solveur. Elle change seulement ce que le joueur a en poche.

**Ce que pèse chaque marge** (calcul ; 8 niveaux ; un échec fait rejouer le niveau ; essais indépendants, comme au §4.3 du plan).

| p par niveau | 3 klaxons (2 échecs permis) | 4 klaxons (3 échecs permis) |
|---|---|---|
| 0,70 | 38 % | 57 % |
| 0,72 | 44 % | 63 % |
| 0,74 | 50 % | 68 % |
| 0,76 | 56 % | 74 % |
| 0,80 | 68 % | 84 % |

- **Un klaxon de plus vaut environ 19 points de réussite de run.** C'est la marge la plus lourde, et la plus lisible.
- **Une place ouverte de plus pèse encore plus.** Le plan l'a mesurée (v0.3.1) : l'anticipateur passe de 0,59 à 0,81 par niveau en Difficile, de 0,34 à 0,71 en Expert (§4.3 du plan). **Aucune amélioration permanente n'ouvre donc de place.** Les places restent des récompenses de run, rares (§5.14 du plan).
- **Ce que vaut une réserve plus riche n'est pas mesuré.** J'en fais l'hypothèse : +0,04 par niveau pour le Dépôt de base, +0,08 pour le Dépôt plein. Ce sont des **hypothèses**, à mesurer aux étapes 1 et 2 du plan. Le plan vise d'ailleurs que la réserve ajoute 10 à 25 points de réussite (§7.4).

**Le joueur vise deux runs gagnées sur trois. Cela se lit de deux façons.**

| | Lecture A : 2 sur 3 dès la 1ʳᵉ run | Lecture B : 2 sur 3 avec le Dépôt de base |
|---|---|---|
| Réglage de la Tournée nue | p ≈ 0,80 : 68 % | p ≈ 0,72 : 44 % (il atteint l'heure de pointe une run sur deux) |
| Après le 4ᵉ klaxon | 84 % | 63 % |
| Avec le Dépôt de base (hypothèse +0,04) | environ 90 % | 74 % |
| Avec le Dépôt plein (hypothèse +0,08) | plus de 93 % | 84 % |
| Rôle des panneaux | ils doivent reprendre 20 à 25 points dès la 10ᵉ run | ils reprennent environ 15 points, une fois le Dépôt plein |
| Ce que veut dire « aller plus loin » | monter en affluence | atteindre puis dominer l'heure de pointe, puis monter en affluence |

**Ma recommandation : la lecture B.**
- Elle répond mot pour mot à la demande : les premières runs s'arrêtent vers le 6ᵉ niveau (5,8 niveaux gagnés en moyenne, calcul). Après le Dépôt de base, l'heure de pointe devient l'ordinaire.
- La cible de deux sur trois vaut pour le joueur qui a son Dépôt de base, en 6 à 8 runs (§2, MB2). C'est le régime où il passera presque tout son temps.
- Les 44 % du départ sont une **borne basse**. Le calcul suppose des essais indépendants. Or Guillaume rejoue un niveau en connaissant son piège : son second essai réussit plus souvent (§4.3 du plan).
- Avec la lecture A, la méta verticale se réduit à acheter des panneaux d'affluence. La puissance gagnée serait aussitôt reprise.

**Attention.** Le fichier de Gemini note comme décision du joueur « une cible de base à environ 2 victoires sur 3 ». La lecture B en change le sens : la cible vaut avec le Dépôt de base, pas avec une méta vide. **C'est à Guillaume de trancher.** Si la lecture A est retenue, tous les éléments du §2 restent valables ; seuls les prix et le rôle du thermostat (MB7) changent.

**La coexistence avec les étoiles et la Boutique** (§4.4 du plan).
- Il y aura quatre choses à compter : les **étoiles** (campagne et Boutique), les **bonus** de campagne, les **tickets** (dans la run) et les **kilomètres** (méta de la Tournée, MB1).
- Les kilomètres ne s'échangent jamais contre des étoiles, ni l'inverse. Les étoiles gardent leur rôle : cosmétiques et seuils de la campagne. La Tournée continue de verser 1 à 3 étoiles au porte-monnaie, comme le prévoit le plan (§5.16).
- L'état de méta vit sous sa propre clé de sauvegarde, à côté de `bouchon_run_v1` : c'est la brique B13 du plan. Il contient les kilomètres, les rangs et réglages du Dépôt, les Lignes, les drapeaux de l'Album, les missions, les positions du Rétroviseur et le résumé des runs.

---

## 2. Vingt et un éléments pour la Tournée (MB1 à MB21)

Les éléments sont rangés en six familles :
- **A.** Ce qui reste et rend plus fort (MB1 à MB7) ;
- **B.** Le choix d'un départ (MB8, MB9) ;
- **C.** Découvrir, collectionner, débloquer (MB10 à MB14) ;
- **D.** Pendant la run : builds et montée en puissance (MB15 à MB18) ;
- **E.** La fin qui s'emballe (MB19, MB20) ;
- **F.** Le rendez-vous du jour (MB21).

Chaque élément donne sa règle, pourquoi il est ludique, sa place dans le plan, son effet sur le solveur, le générateur et la garantie, sa taille et son risque. Les tailles suivent le plan : **S**, quelques jours ; **M**, une à deux semaines ; **L**, plus. Tous les chiffres de prix et de gains sont **à régler** par simulation et par les parties de Guillaume.

### A. Ce qui reste et rend plus fort

#### MB1 — Le compteur kilométrique

- **La règle.** Chaque Tournée, gagnée ou perdue, fait tourner un compteur de kilomètres. Par exemple : 10 km par niveau gagné, 5 de plus par pic, 10 de plus pour l'heure de pointe, et +10 % par point d'affluence. Une run perdue au 5ᵉ niveau rapporte 45 km ; une run gagnée, 100 km, plus le Service de nuit (MB19). Les kilomètres se dépensent au Dépôt (MB2). Le total parcouru ne baisse jamais : c'est le « kilométrage » du joueur, affiché sur le Plan du réseau (MB13).
- **Pourquoi c'est ludique.**
  - On progresse même en perdant, comme dans *Slay the Spire* [12], *Hades* [19] et *Dead Cells* [25].
  - Le compteur mesure une **distance**, c'est-à-dire ce que le joueur a réussi. C'est un retour sur sa compétence [29], pas un salaire de présence. Deci et ses collègues montrent que le retour positif nourrit l'intérêt, et que la récompense pour avoir simplement participé l'use [31].
  - « Aller plus loin » devient littéral : on voit les kilomètres de cette run, et le total qui grimpe.
- **Où dans le plan.** Le bilan de l'étape 1 affiche déjà le compteur, sans rien à acheter. Le Dépôt vient à l'étape 2.
- **Solveur, générateur, garantie.** Rien. Le compteur s'écrit dans la sauvegarde de méta (B13) au moment du bilan, et aussi en cas d'abandon, pour la distance déjà faite.
- **Taille.** S.
- **Risque.**
  - Une monnaie de plus. Parade : un compteur à rouleaux, jamais montré pendant un niveau, et une icône qui ne ressemble ni à l'étoile ni au ticket.
  - Le grind, c'est-à-dire la répétition forcée. Parade : les prix de MB2, réglés pour que l'essentiel s'achète en 6 à 8 runs.

#### MB2 — Le Dépôt

- **La règle.** Entre deux runs, on dépense ses kilomètres au Dépôt, l'écran des améliorations permanentes. Il a sept postes, qui totalisent 10 rangs. Les prix sont fixes et affichés (exemple à régler) :

  | Poste | Rang 1 | Rang 2 | Réglage B (au choix, gratuit) |
  |---|---|---|---|
  | **Klaxon de réserve** (MB3) | 4ᵉ point de patience — 300 km | – | – |
  | **Trousse de bord** | +1 Annuler au départ — 60 km | +1 bonus tiré au départ — 120 km | on choisit ce bonus parmi Aimant, Mélanger et Grue |
  | **Fonds de caisse** | +3 tickets au départ — 50 km | +6 tickets — 100 km | +1 ticket par niveau gagné, au lieu du fonds de départ |
  | **Étal du kiosque** | +1 article au kiosque — 80 km | une relance gratuite par kiosque — 160 km | – |
  | **Carnet de route** | une sonde au départ — 120 km | – | le 1ᵉʳ ticket de reprise de la run coûte moitié prix |
  | **Carrefour éclairé** | une fois par run, on relance les deux rues proposées — 150 km | – | – |
  | **Boîte à gants** | deux reliques de marge actives au lieu d'une — 200 km | – | – |

  - Le **Dépôt de base** est formé du Klaxon de réserve et du premier rang de la Trousse, du Fonds et de l'Étal : 490 km, soit 6 à 8 runs (hypothèse).
  - Le **Dépôt plein** coûte 1 340 km, soit 15 à 20 runs (hypothèse).
  - Chaque poste acheté garde ses deux réglages : on passe de A à B gratuitement, entre deux runs.
  - Une **remise à zéro** gratuite rend tous les kilomètres.
  - Un **interrupteur « Tournée nue »** permet de jouer sans le Dépôt, avec son propre record.
- **Pourquoi c'est ludique.**
  - C'est le modèle de *Vampire Survivors* : des améliorations permanentes, remboursables, qu'on peut désactiver [16]. *Hades* aussi rend tout le Miroir contre une clé [22]. Le joueur peut se tromper sans regret.
  - *Hades II* fait de la méta un jeu de composition, avec des configurations qu'on enregistre [24]. Les réglages A et B en sont une version minimale, lisible en portrait.
  - *Vampire Survivors* renchérit tous les achats à chaque achat [16]. Je préfère des prix fixes et visibles : la variété des builds vient des réglages, pas d'une taxe cachée.
  - Les rangs sont peu nombreux et chers en haut : c'est une méta qui sert de panneau indicateur, pas d'escalier sans fin [28].
- **Où dans le plan.** Il remplace la règle « rien ne rend le joueur plus fort » du §5.16. L'étape 2 apporte trois postes (Trousse, Fonds, Étal), l'étape 4 les autres.
- **Solveur, générateur, garantie.**
  - Tout est dans la famille (b) : la preuve « sans rien » ne change pas.
  - Les bots ne jouent pas les bonus. La réserve se mesure en borne haute, comme le prévoit l'étape 2 du plan. Les klaxons se calculent par la formule du §1.13.
  - **La relance du carrefour** doit rester déterministe. La rue relancée sort d'une suite fixée par la graine de run, la profondeur et le numéro de relance. Elle ne dépend jamais du chemin.
  - **La Boîte à gants** ne permet pas deux reliques qui ouvrent une place. Une place de plus vaut +0,22 à +0,37 par niveau (§4.3 du plan).
  - Le Dépôt est neutralisé dans la Tournée du jour (MB21).
- **Taille.** M.
- **Risque.**
  - Une Tournée trop facile une fois le Dépôt plein : environ 84 % de réussite dans la lecture B (§1.13). Parade : le thermostat (MB7) et les panneaux.
  - Un « ordre d'achat optimal » qui tue le choix. Parade : les réglages A/B, et la remise à zéro gratuite.

#### MB3 — Le quatrième klaxon

- **La règle.** C'est le poste le plus cher du Dépôt : un 4ᵉ point de patience pour toute la run. Il s'achète dès que l'une de ces deux conditions est remplie : avoir atteint une fois l'heure de pointe, ou avoir fini 6 Tournées. Son installation est une petite scène : le 4ᵉ klaxon, en laiton, vient se visser à côté des trois autres en haut de l'écran. Le kiosque continue de rendre des points perdus, jusqu'à 4 au plus.
- **Pourquoi c'est ludique.**
  - C'est **un seul gros pas**, visible, attendu. On le voit approcher sur la jauge de kilomètres : c'est l'effet du but proche [34].
  - Il change le ressenti de toute la run : la peur du 3ᵉ échec recule d'un cran. C'est la logique du mode Dieu de *Hades* : un peu plus solide, avec les mêmes niveaux [21].
  - Son poids se chiffre : à 0,72 par niveau, la run passe de 44 % à 63 %, et l'heure de pointe est atteinte 7 fois sur 10 au lieu d'une sur deux (calcul).
  - La seconde condition, 6 Tournées, évite qu'un joueur bloqué ne l'obtienne jamais.
- **Où dans le plan.** §5.2 (patience). Étape 2.
- **Solveur, générateur, garantie.** Rien. Le calcul de run du plan s'applique tel quel, avec 3 échecs permis au lieu de 2.
- **Taille.** S.
- **Risque.** C'est le plus gros saut de puissance. Dans la lecture A (§1.13), il pousse la base à 84 % dès son achat. Il faut donc trancher la lecture avant de régler son prix.

#### MB4 — Le rodage des bonus

- **La règle.** Chaque bonus garde un compteur d'usage en Tournée. Après 5 usages, toutes runs confondues, il est **rodé** : il gagne une variante, qu'on active ou non. Une ligne par bonus :
  - **Annuler rodé** : une charge peut défaire jusqu'à 2 coups d'un coup.
  - **+ Place rodée** : la charge est rendue si la place est de nouveau vide à la fin du niveau.
  - **Aimant rodé** : +2 tickets par véhicule qu'il remplit jusqu'au départ.
  - **Mélanger rodé** : on choisit entre deux permutations avant de valider.
  - **Grue rodée** : +3 tickets si le véhicule levé repart plein dans le même niveau.

  Seul un usage qui change l'état compte. Une jauge à 5 crans s'affiche sur l'icône. Elle part à 1 cran, offert par l'usage guidé de la carte de présentation du bonus.
- **Pourquoi c'est ludique.**
  - Le joueur n'a **jamais utilisé un bonus** (brief). Ici, s'en servir fait progresser l'outil.
  - Un retour clair et constant nourrit la compétence [29]. Une jauge qui approche du but accélère l'effort [34]. Le cran offert au départ aide à aller au bout [35].
  - La + Place rodée récompense l'usage bref et précis, celui qu'on veut enseigner : un tampon qu'on rend dès qu'on peut.
- **Où dans le plan.** §5.4 (réserve de run). Étape 4.
- **Solveur, générateur, garantie.**
  - Annuler rodé ramène un état passé : il est représentable, l'indice et la frise restent justes.
  - Mélanger rodé dépend de la forme que la 1.0 donnera à Mélanger. Le plan recommande déjà une permutation choisie (question 11 du §9).
  - Les autres variantes ne touchent que l'économie.
  - La preuve « sans rien » ne bouge pas.
- **Taille.** S–M.
- **Risque.**
  - Gemini propose une idée voisine, à trois grades (M2-11). Il faut n'en garder qu'une à la fusion des deux recherches.
  - Une variante qui retire une décision. Par exemple, une + Place qui ne coûterait plus rien rendrait son usage automatique. Chaque variante garde donc un prix.

#### MB5 — Le bon de départ

- **La règle.** À l'accueil de la Tournée, on choisit un bon parmi trois. Par exemple : +4 tickets, une Grue, une place de secours au niveau 1, une relique de gain commune, ou une rue fluide garantie au niveau 2.
  - Si la run précédente s'est arrêtée **avant le 6ᵉ niveau**, l'accueil propose à la place deux **bons de réconfort**, plus sûrs. Par exemple : un point de patience pour cette run seulement, ou une place de secours pour tout le premier quartier.
  - Le point de patience ne fait jamais dépasser 4 klaxons. Si le joueur a déjà le quatrième (MB3), ce bon devient un ticket de reprise.
  - La place de secours pour un quartier est le bon le plus fort. Une place ouverte de plus vaut +0,22 à +0,37 par niveau (§4.3 du plan), ici sur trois niveaux. Elle n'existe donc qu'en réconfort, jamais parmi les bons ordinaires, qui n'ouvrent une place que pour le niveau 1.
  - Un abandon dans les deux premiers niveaux ne donne pas droit au réconfort.
  - On peut couper le réconfort dans les réglages.
- **Pourquoi c'est ludique.**
  - Une décision dès la première seconde, prise avant de jouer : c'est du hasard d'entrée, au sens du plan (§4.1 du plan).
  - Le réconfort reprend deux idées éprouvées : Neow, qui offre deux bénédictions sûres à qui n'a pas atteint le premier boss [13], et le mode Dieu, un peu plus solide après une défaite [21]. Il aide sans montrer du doigt, et il disparaît dès que ça va mieux.
- **Où dans le plan.** L'accueil de la Tournée (§3.4 du plan, 0:00). Les bons arrivent à l'étape 3, le réconfort à l'étape 4.
- **Solveur, générateur, garantie.** La place de secours, la Grue, les tickets et le point de patience sont dans la famille (b). La rue fluide déplace la bande visée : c'est la famille (a). Rien ne change dans la preuve. Dans la Tournée du jour, le bon est fixé par la date.
- **Taille.** S.
- **Risque.** Perdre exprès pour obtenir le réconfort. Parade : une run perdue coûte du temps et rapporte peu de kilomètres, et l'abandon précoce n'y donne pas droit.

#### MB6 — Les objets trouvés

- **La règle.** À la fin de chaque Tournée, gagnée ou perdue, on dépose une des reliques qu'on avait au **Bureau des objets trouvés**. À la Tournée suivante, elle attend au premier kiosque : à moitié prix si la run précédente était perdue, offerte si elle était gagnée. Une relique ne peut pas être déposée deux runs de suite.
- **Pourquoi c'est ludique.**
  - On quitte une run en ayant déjà une idée pour la suivante. Une intention laissée en suspens pousse à reprendre : c'est l'effet Ovsiankina, la version solide de l'idée de Zeigarnik [37].
  - Une défaite laisse quelque chose dans la main.
- **Où dans le plan.** Entre le bilan et le premier kiosque (§5.6 du plan). Étape 4.
- **Solveur, générateur, garantie.** Rien : une relique de gain ou de marge ne change pas la preuve. Pour une relique qui ouvre une place, la règle « une seule relique de marge active » du plan (§5.14) s'applique.
- **Taille.** S.
- **Risque.** Toujours la même relique d'ouverture. Parade : l'interdiction de deux dépôts de suite. Gemini propose un casier voisin, après une victoire seulement (M2-13).

#### MB7 — Le thermostat

- **La règle.** L'accueil montre les six dernières Tournées sous forme de six petits klaxons, verts pour une victoire, gris pour une défaite.
  - Si 5 des 6 dernières sont gagnées, une ligne propose un panneau d'affluence : « La Tournée vous trouve à l'aise. Des Travaux ? »
  - Si 2 au plus sont gagnées, elle propose de retirer un panneau.
  - Rien n'est automatique. La proposition se ferme d'un toucher et ne revient pas avant la session suivante.
  - Chaque point d'affluence ajoute 10 % de kilomètres (MB1) et compte pour les galons de ligne (MB9).
- **Pourquoi c'est ludique.**
  - C'est la réponse au piège de Mandryka : une montée automatique rendrait les améliorations inutiles [33]. Ici, c'est le joueur qui remet de la difficulté, comme avec le Pacte de *Hades*, qui paie en récompenses rares [20].
  - Il garde le joueur près de sa cible, deux sur trois, sans le lui imposer. Les parties faciles et difficiles coexistent sans se gâcher [28].
- **Où dans le plan.** §5.15 (panneaux). Étape 4. Il s'appuie sur la mesure de l'étape 1 : la part de runs perdues.
- **Solveur, générateur, garantie.** Rien de nouveau. Les panneaux sont déjà simulés en 32 combinaisons à l'étape 4 du plan.
- **Taille.** S.
- **Risque.** Un jeu qui fait la leçon. Parade : une seule ligne, rare, jamais pendant une run.

### B. Le choix d'un départ

#### MB8 — Les Lignes

- **La règle.** Avant la run, on choisit sa **Ligne** : c'est le « personnage » de la Tournée. Chaque Ligne a une livrée (une couleur et un motif de véhicule, repris des cosmétiques de la Boutique), une réserve de départ, une règle et un penchant pour certaines rues. Cinq Lignes pour commencer :

  | Ligne | Départ et règle | Elle se débloque en… |
  |---|---|---|
  | **L'Omnibus** | 2 Annuler, 1 + Place, 1 bonus tiré. Pas de règle. | ouverte au départ |
  | **La Navette des écoles** | Démarre avec la relique Gros porteurs, 1 Annuler seulement. Le quartier Écoles (beaucoup de bus) sort plus souvent. | faisant partir 3 bus pleins dans un même niveau |
  | **Le Car du marché** | 2 Aimants, 1 Annuler. Le quartier Marché (sept couleurs) sort plus souvent. | gagnant un niveau à sept couleurs sans Annuler |
  | **La Ligne de nuit** | Aucun Annuler, 2 sondes, +50 % de tickets. | atteignant le 10ᵉ arrêt du Service de nuit (MB19) |
  | **L'Express** | 6 niveaux au lieu de 8, une bande visée plus serrée, +30 % de kilomètres par niveau. | gagnant 3 Tournées |

  Chaque condition **annonce** la Ligne qu'elle ouvre. Avec l'Express, une run courte et serrée tient dans une pause de 10 minutes. À 0,65 par niveau et 3 klaxons, elle se gagne environ 4 fois sur 10 (calcul).
- **Pourquoi c'est ludique.**
  - Un départ différent change la valeur de chaque relique et de chaque rue. Les jeux de cartes de *Balatro* le font avec une seule règle chacun : une défausse de plus, ou une place de Joker de plus contre une main de moins [5].
  - Dans *Isaac*, Cain s'ouvre avec 55 pièces en poche à la fois, et Magdalene avec 7 cœurs rouges [10]. J'y lis des conditions qui annoncent ce qu'elles ouvrent. Ici, les bus ouvrent la Navette.
  - Le joueur choisit son style : c'est l'autonomie [29].
- **Où dans le plan.** Le plan renvoyait les profils de départ de Gemini (G16) à l'étape 7. Je les remonte à l'étape 4 avec deux Lignes, l'Omnibus et la Navette ; les autres viennent après.
- **Solveur, générateur, garantie.**
  - Les réserves de départ sont dans la famille (b).
  - Le penchant pour un quartier est un jeu de paramètres avant la génération : la famille (a). Le générateur recale alors la difficulté (§4.3 du plan) ; la bande visée reste celle de la run.
  - L'Express change la longueur et la bande. Il faut refaire le calcul de run pour 6 niveaux et mesurer sa bande avec les bots.
  - Aucune Ligne ne ferme ni n'ouvre de place. Si l'on en veut une plus tard, elle reste une morsure jusqu'au par, jamais en dessous. Une place fermée après coup fait tomber l'anticipateur de 0,53 à 0,21 en Difficile (§4.5 du plan).
  - Dans la Tournée du jour, la Ligne est imposée par la date, et le penchant des rues est donc fixé par la date.
- **Taille.** M.
- **Risque.** Une Ligne qui domine les autres. Parade : un record par Ligne, et la politique gloutonne des bots, déjà prévue à l'étape 3 du plan, lancée Ligne par Ligne.

#### MB9 — Les galons de ligne

- **La règle.** Chaque Ligne porte des galons, comme un uniforme. On en gagne un en finissant une Tournée avec cette Ligne à une affluence donnée : 2, puis 4, 6 et 8. Les galons se voient sur la livrée de la Ligne et sur les reliques tenues au moment de la victoire, qui reçoivent un tampon de la couleur de la Ligne dans l'Album (MB12). Ils n'apportent aucune puissance.
- **Pourquoi c'est ludique.** *Balatro* fait progresser ses mises jeu par jeu [6]. Chaque Joker tenu lors d'une victoire reçoit l'autocollant de la mise, jusqu'à l'or [7]. Le joueur expert a ainsi des buts longs, choisis, sans rien de puissant au bout.
- **Où dans le plan.** §5.15 et §5.16 du plan. Étape 4.
- **Solveur, générateur, garantie.** Rien.
- **Taille.** S.
- **Risque.** Une chasse aux tampons qui devient une corvée. Parade : rien d'utile derrière, et des galons comptés en affluence, pas en nombre de runs.

### C. Découvrir, collectionner, débloquer

#### MB10 — L'inauguration

- **La règle.** La première fois qu'un élément apparaît (relique, quartier, Ligne, panneau, mécanique dans une rue), il porte un ruban tricolore. Le choisir lance une scène d'une seconde et demie : des ciseaux coupent le ruban, et trois klaxons sonnent une petite fanfare. Une carte d'une ligne dit ce qu'il fait. Pendant un niveau, on ne voit qu'un petit ruban sur l'icône ; la scène attend la fin du niveau.
- **Pourquoi c'est ludique.**
  - Un jeu qui grandit à mesure qu'on le bat, c'est le souvenir de *Zelda* que McMillen voulait retrouver dans *Isaac* [9]. *Balatro* garde « non découvert » ce qu'on n'a pas encore tenu [4].
  - Le juice tombe au moment de la récompense, jamais pendant la réflexion [40].
  - Le ruban coupé est une image française, familière et drôle, qui convient au ton « jouet » du jeu.
- **Où dans le plan.** Le tirage (§5.8 du plan) et les quartiers (§5.12). Étape 3.
- **Solveur, générateur, garantie.** Rien.
- **Taille.** S.
- **Risque.** La lassitude. Parade : la scène n'existe que pour une vraie première fois, et un toucher la passe.

#### MB11 — Les missions de la Régie

- **La règle.** Chaque élément verrouillé affiche sa condition, avec sa progression. Trois missions sont épinglées à l'accueil ; on en change une gratuitement entre deux runs. Les conditions apprennent une technique, et la récompense a la forme de la technique. Exemples :

  | Mission | Ce qu'elle apprend | Ce qu'elle ouvre |
  |---|---|---|
  | Gagner un niveau sans jamais occuper plus de 3 places | garder un tampon libre | la relique Sobriété (MB15) |
  | Faire partir 3 véhicules sur un seul toucher | préparer une cascade | la relique Effet domino (MB15) |
  | Ouvrir une barrière avant la moitié de la file | lire la file pour la barrière | le quartier Stade |
  | Gagner un pic avec un groupe de 3 en tête de file | réserver les sièges d'un groupe | le quartier Gare |
  | Utiliser chacun des cinq bonus dans une même Tournée | les essayer tous | le rodage visible (MB4) |
  | **Perdre 3 fois à l'heure de pointe** | rien : c'est une consolation | la relique Deuxième souffle (§5.14 du plan) |

  Quatre missions restent secrètes, affichées « ????? » avec un indice d'une phrase. Après 15 runs sans succès, l'indice se précise : l'idée vient de Gemini (M2-19).
- **Pourquoi c'est ludique.**
  - Les conditions de *Balatro* sont visibles, avec leur progression [4]. Ses 45 Jokers verrouillés s'ouvrent par des prouesses, et Mr. Bones s'ouvre par la défaite [4].
  - Les conditions d'*Isaac* semblent annoncer ce qu'elles ouvrent : c'est ma lecture de [10]. *Hades* fait de ses prophéties une liste de buts variés [23]. Les succès de *Vampire Survivors* poussent à essayer d'autres personnages et d'autres stratégies [18].
  - **Aucune mission ne récompense la simple présence** : ni « joue 10 runs », ni « reviens demain ». C'est la règle tirée de Deci au §1.2 [31].
- **Où dans le plan.** Le catalogue qui s'élargit (§5.16 du plan) devient des missions. Étape 4. Elles nourrissent l'axe instructif : les techniques nommées (C22) et le carnet (§6.3 du plan).
- **Solveur, générateur, garantie.**
  - Les missions lisent le journal de run (B8) et l'occupation coup par coup.
  - Une mission qui nomme une technique suit la règle de l'étape 6 du plan : on ne nomme une technique que si l'autre coup menait à une impasse prouvée.
  - Le reste est un compteur.
- **Taille.** S–M, surtout à cause des textes en six langues.
- **Risque.**
  - Une mission qui pousse à mal jouer. Faire une cascade remplit les places, et éloigne donc du par. C'est voulu, c'est un choix (MB15), mais il faut le dire.
  - Le coût des traductions. Parade : des conditions courtes, avec des icônes.

#### MB12 — L'Album

- **La règle.** Le compendium de la Tournée. Une page par famille : reliques Sobres, reliques de Convoi, reliques de marge, correspondances, quartiers, Lignes, panneaux. Chaque carte a quatre états :
  - **verrouillée** : silhouette grise et condition ;
  - **débloquée** : en couleur, avec un ruban ;
  - **découverte** : fiche complète, combien de fois prise, meilleur gain en un niveau ;
  - **tamponnée** : tampons de Ligne (MB9).

  Chaque page a une barre de progression. Le premier jour, l'Album n'est pas vide : la première Tournée y pose deux tampons d'office.
- **Pourquoi c'est ludique.**
  - La collection de *Balatro* et ses autocollants [4] [7].
  - Une barre qui se remplit attire de plus en plus fort à mesure qu'elle approche du but [34]. Deux tampons offerts aident à aller au bout [35].
  - Je n'invoque pas l'effet Zeigarnik : il est contesté [37].
- **Où dans le plan.** Le catalogue de l'étape 4 (§5.16 du plan). Il peut partager un onglet avec le carnet de l'axe instructif (§6.3).
- **Solveur, générateur, garantie.** Rien : des drapeaux et des compteurs dans la sauvegarde de méta (B13).
- **Taille.** S–M.
- **Risque.** La collection pour la collection, une récompense extérieure de plus. Parade : rien de puissant derrière 100 %, seulement une plaque dorée sur le Plan du réseau.

#### MB13 — Le Plan du réseau

- **La règle.** C'est le hub de la Tournée : un plan de ville dans le style « jouet » du jeu.
  - Chaque run y trace sa ligne. Elle part du Dépôt, traverse les trois quartiers visités et s'arrête là où la run s'est arrêtée.
  - Une run gagnée finit au **Terminus**, avec une étoile. Le Service de nuit (MB19) prolonge la ligne en pointillés.
  - Les quartiers débloqués apparaissent comme de nouveaux pâtés de maisons.
  - Des panneaux indicateurs portent les records : plus longue cascade, plus gros niveau en tickets, plus loin en Service de nuit.
  - Toucher une ligne rouvre le bilan de cette run, et propose de la **rejouer** pour s'entraîner, avec la même graine. Une run rejouée ne rapporte ni kilomètres, ni missions, ni galons : ses niveaux sont connus d'avance.
- **Pourquoi c'est ludique.**
  - Le retour au hub fait partie du plaisir de *Hades* [19].
  - Le chemin parcouru se voit d'un coup d'œil : c'est le kilométrage (MB1) dessiné.
  - La dernière ligne tracée est la fin de l'expérience, celle dont on se souvient [36].
- **Où dans le plan.** L'écran d'accueil de la Tournée (menu, §4.4 du plan). Étape 4.
- **Solveur, générateur, garantie.**
  - Rejouer une run ne pose pas de problème : la graine d'une rue dépend de sa case, pas du chemin (§5.10 du plan). On garde les graines et les choix de chaque run.
  - Un résumé de run tient en quelques centaines d'octets (hypothèse). On en garde 200 ; au-delà, les plus anciennes se fondent dans un trait.
- **Taille.** M.
- **Risque.** Un écran chargé en portrait. Parade : des traits simples, et seules les 20 dernières lignes en couleur vive.

#### MB14 — Le Rétroviseur

- **La règle.** Après chaque défaite, le jeu connaît déjà le dernier état encore gagnable : la frise le montre. Le Rétroviseur garde cette position, « le moment où tout a basculé », dans une petite collection.
  - Depuis le Plan ou l'Album, on peut rejouer cette position exacte, hors run, sans patience ni bonus.
  - La réussir rapporte quelques kilomètres, une seule fois par position, et la raye de la liste.
  - On en garde 10 au plus ; la plus ancienne part quand une nouvelle arrive.
- **Pourquoi c'est ludique.**
  - Le savoir du joueur est la vraie progression d'un puzzle à runs : c'est la thèse de l'article *Good Sudoku is a roguelike*, que le plan cite au §5.16. Le Rétroviseur en fait une méta visible.
  - Dead Cells veut que le défi soit de maîtriser ce qu'on a [25]. Ici, on maîtrise son propre piège.
  - C'est l'inverse de *Blue Prince*, où l'on peut savoir sans pouvoir agir [27]. Dans *Bouchon !*, l'information est parfaite : la position revient à l'identique, et ce qu'on a compris s'applique.
- **Où dans le plan.** L'axe instructif : l'autopsie et l'auto-école (§6 et étape 6 du plan).
- **Solveur, générateur, garantie.** Rien de nouveau. La position est un état que `solve_state` sait déjà prouver gagnable : c'est ce que fait « Reprendre là ». On la stocke sous forme de `LevelDef` et de journal de coups (B8), environ 1,3 Ko par position selon le §4.4 du plan.
- **Taille.** S–M.
- **Risque.** Que cela ressemble à des devoirs. Parade : rien n'y oblige, et la liste reste courte.

### D. Pendant la run : builds et montée en puissance

#### MB15 — Sobre ou Convoi : les deux écoles

- **La règle.** Les reliques de gain (§5.13 du plan) se rangent en deux familles, qui tirent le plateau dans deux sens opposés.
  - **Les Sobres** paient quand on garde peu de places occupées. Exemples : Sobriété (la prime du par passe de 2 à 4 tickets) ; Rotation (+1 ticket par véhicule reparti au plus 2 coups après s'être garé) ; Place nette (+1 ticket par place restée vide pendant tout le niveau).
  - **Les Convois** paient quand plusieurs véhicules partent ensemble. Exemples : Covoiturage (+1 ticket par départ en cascade) ; Gros porteurs (un bus parti plein rapporte 2 tickets) ; Effet domino (une cascade de 3 départs ou plus double ses tickets).
  - Quelques reliques **passerelles** paient les deux, moins fort.

  La tension est réelle. Tenir le par demande peu de véhicules garés. Une cascade demande plusieurs véhicules prêts à partir, donc plus de places prises. Les rues penchent aussi : une rue riche en bus sert le Convoi, une rue à 4 places sert la Sobriété. Le build de la run naît de ces choix.
- **Pourquoi c'est ludique.**
  - LocalThunk cherche des synergies qui orientent vers des directions intéressantes [1]. Le trop fort peut amuser, mais pas devenir le chemin le plus facile [2].
  - Mega Crit voulait qu'aucune stratégie ne domine [11]. Ici, deux styles opposés, et le plateau décide lequel paie le mieux ce jour-là.
  - La synergie se lit sur le plateau, pas seulement dans un menu : on joue *pour* son build.
- **Où dans le plan.** §5.13 (reliques de gain). Étape 3.
- **Solveur, générateur, garantie.**
  - Rien dans la preuve : les gains se calculent sur l'historique des coups.
  - Mais il faut des bots pour l'équilibre. La politique gloutonne de l'étape 3 du plan doit jouer chaque famille. Si l'une gagne toujours plus de tickets, on la recale. Si l'une fait perdre trop de niveaux, personne ne la prendra.
  - Une relique ne vise jamais mieux que le par (§5.13 du plan).
- **Taille.** S–M.
- **Risque.** Ne pas comprendre pourquoi une relique paie. Parade : l'étiquette « +1 Covoiturage » au moment du gain (§5.13 du plan), et une icône de famille : une feuille pour les Sobres, des wagons pour les Convois.

#### MB16 — Le compteur de cascade

- **La règle.** Les tickets d'un niveau se comptent en deux parts, montrées à l'écran :
  - une **base** : chaque départ rapporte, et les reliques ajoutent (« + ») ;
  - un **multiplicateur** de cascade : ×1 pour le premier départ d'un même toucher, ×2 pour le deuxième, ×3 pour le troisième… Certaines reliques ajoutent au multiplicateur (« × »).

  Pendant la cascade, chaque palier fait monter le klaxon d'un demi-ton et grossir le compteur. Il n'y a pas de plafond aux tickets. Ils ne sortent pas de la run (§5.5 du plan) : un build qui s'emballe se dépense au kiosque, puis se montre dans le Service de nuit (MB19) et sur les records du Plan (MB13).
- **Pourquoi c'est ludique.**
  - Le score de *Balatro* multiplie des jetons par un multiplicateur depuis son premier prototype [3]. Les flammes autour d'un gros score ont été ajoutées pour qu'on sente le coup [3].
  - Le plaisir de voir un nombre exploser au-delà de ce que le jeu semblait prévoir, comme dans le mode sans fin de *Balatro* [8].
  - Les klaxons en cascade existent déjà dans le jeu (brief) : on leur donne une valeur.
- **Où dans le plan.** §5.5 (tickets) et §5.13 (reliques). Étape 3.
- **Solveur, générateur, garantie.** Rien. Tout se calcule sur l'historique.
- **Taille.** M, à cause de l'équilibrage.
- **Risque.** L'inflation rend le kiosque gratuit. Parades :
  - un stock limité à cinq articles (§5.6 du plan) ;
  - une place pour toute la run, proposée une seule fois et chère ;
  - des prix qui montent d'un quartier à l'autre ;
  - la distribution des tickets mesurée par les bots.

#### MB17 — Les correspondances

- **La règle.** Certaines paires de reliques forment une **correspondance**. Quand on tient les deux, le kiosque suivant propose une carte dorée : la relique combinée, qui remplace la première et garde la seconde.
  - Exemple, Gros porteurs et Covoiturage donnent **Bus de ville** : chaque bus dans une cascade compte double.
  - Exemple, Sobriété et Rotation donnent **Navette** : un véhicule reparti au plus 2 coups après s'être garé rapporte aussi la prime du par.

  Dans l'Album, les correspondances sont des traits entre deux cartes. Dès qu'on tient une moitié, la carte de l'autre moitié porte un petit signe « cherche ».
- **Pourquoi c'est ludique.**
  - Dans *Vampire Survivors*, une arme évolue avec un passif précis : on chasse la moitié qui manque [15].
  - La combinaison est visible avant d'être trouvée : la surprise vient du moment, pas d'une recette cachée qu'il faudrait lire sur un wiki.
  - Le mot convient au jeu : une correspondance, c'est un changement de ligne.
- **Où dans le plan.** Le kiosque (§5.6 du plan) et l'Album (MB12). Étapes 3 et 4.
- **Solveur, générateur, garantie.** Rien. Le sac de tirage du plan (§5.8) évite d'attendre trop longtemps la seconde moitié.
- **Taille.** M.
- **Risque.** Trop de règles à lire. Parade : six à huit correspondances au plus, une ligne chacune. Gemini propose des fusions voisines (M2-2) : il faut n'en garder qu'une version.

#### MB18 — Le dernier klaxon

- **La règle.** Une mise en scène de la tension, puis du soulagement.
  - Quand il ne reste qu'un point de patience, le dernier klaxon tremble légèrement à chaque coup où les places sont presque pleines, et le murmure de la foule monte.
  - Si l'on gagne le niveau dans cet état : un silence d'un cinquième de seconde, puis la foule applaudit et lance ses chapeaux (les cosmétiques de la Boutique), avec un tampon « Ouf ! ».
  - L'heure de pointe a sa propre ambiance sonore : klaxons lointains, foule plus dense.
  - **Aucun ticket** ne récompense le danger lui-même. Sinon, on pousserait à remplir les places exprès.
- **Pourquoi c'est ludique.**
  - Le soulagement fait souvent le pic dont on se souviendra [36].
  - *Vampire Survivors* alterne domination et tension [18]. *Into the Breach* concentre la tension sur une seule jauge basse [41].
  - Le juice vient au bon moment : quand la tension retombe, pas pendant qu'on réfléchit [40].
- **Où dans le plan.** §5.2 (patience) et §5.9 (heure de pointe). Étape 2.
- **Solveur, générateur, garantie.** Rien.
- **Taille.** S.
- **Risque.** Du stress, ou du bruit en public. Parade : un réglage « sobre » qui garde seulement le tampon.

### E. La fin qui s'emballe

#### MB19 — Le Service de nuit

- **La règle.** Après la victoire à l'heure de pointe, la Tournée est **gagnée** : kilomètres, galons, missions et records sont enregistrés. Un bouton propose alors de « prendre le Service de nuit ».
  - La palette passe à la nuit : lampadaires, phares, vitres éclairées.
  - Les arrêts de nuit s'enchaînent après le 8ᵉ niveau : 1ᵉʳ arrêt, 2ᵉ arrêt… La bande visée baisse de 0,03 par arrêt (à régler), avec un plancher.
  - Un mini-kiosque ouvre tous les deux arrêts. La patience n'est pas rendue : on part avec ce qui reste.
  - Les reliques continuent de payer. Le record est le nombre d'arrêts de nuit.
  - Chaque arrêt rapporte 5 km. C'est peu : le Service de nuit n'est jamais nécessaire pour avancer.
  - Le 10ᵉ arrêt de nuit ouvre la Ligne de nuit (MB8).
- **Pourquoi c'est ludique.**
  - Après l'Ante 8, *Balatro* laisse continuer en mode sans fin pour battre son record [8]. *Vampire Survivors* fait aussi du mode sans fin un déblocage [15].
  - Le build qui tourne enfin à plein a son tour d'honneur. La victoire est déjà acquise : on ne risque rien.
  - La nuit change l'image sans changer les règles : on sent qu'on est allé « plus loin que la Tournée ».
- **Où dans le plan.** Le plan renvoyait les prolongations (G3) à plus tard. Je les place à l'étape 4, une fois les reliques et la méta en place.
- **Solveur, générateur, garantie.**
  - Chaque arrêt est généré à la volée et prouvé gagnable sans rien, comme les autres niveaux.
  - La grille plafonne à 7×9 : la difficulté vient de la bande visée et des mécaniques, pas de la taille.
  - La règle « au plus 2 mécaniques par niveau » reste (§5.9 du plan).
  - Une bande très basse pourrait faire échouer le générateur plus souvent, ou lui faire livrer des niveaux de secours. Ce n'est pas mesuré : d'où le plancher.
  - Le temps de génération sur téléphone est à mesurer (étape 0 du plan). On génère derrière une transition.
- **Taille.** S–M.
- **Risque.** Une session trop longue sur téléphone. Parade : la pause entre deux arrêts, et une sauvegarde comme pour la run (B7).

#### MB20 — Le défilé et le tableau des départs

- **La règle.** Le bilan devient une petite cérémonie de 6 à 8 secondes, qu'un toucher accélère ou passe.
  1. **Le défilé.** Tous les véhicules partis pendant la run passent en accéléré, rangés par couleur : par exemple « 143 véhicules, 1 012 passagers ». Les bus de l'heure de pointe ferment la marche.
  2. **Le tableau des départs.** Un panneau à lettres pivotantes, comme dans une gare, affiche les 8 niveaux : la rue, l'allure, le par tenu ou non, les tickets. Puis le compteur kilométrique tourne (MB1). Les missions réussies reçoivent leur tampon. Les inaugurations suivent.
  3. **Le Plan du réseau** trace la ligne de la run (MB13).

  Une run perdue a son propre tableau : « Terminus anticipé : arrêt Gare, niveau 5 ». La frise montre le moment décisif, avec la mention « ajouté au Rétroviseur » (MB14).
- **Pourquoi c'est ludique.**
  - La fin colore le souvenir de toute l'expérience [36]. Une défaite qui finit sur des kilomètres et un tampon pique moins.
  - Le juice d'un écran de méta, à la manière de *Juice it or lose it* [38] et des petits réglages de Nijman [39]. Mais il montre ce que le joueur a fait, pas un tirage : ce n'est pas une ouverture de coffre façon machine à sous [15].
  - Le tableau des départs donne le contexte que réclame Folmer Kelly [40] : on revoit sa run, pas des étincelles.
- **Où dans le plan.** Le bilan (§3.2 et §5.16 du plan). Une version simple, le tableau seul, entre à l'étape 1 ; la version complète, à l'étape 4.
- **Solveur, générateur, garantie.** Rien.
- **Taille.** S–M.
- **Risque.** La lenteur à la 50ᵉ run. Parade : 8 secondes au plus, un toucher pour passer, et le défilé raccourci quand rien de nouveau n'est arrivé.

### F. Le rendez-vous du jour

#### MB21 — La Tournée du jour, côté méta

- **La règle.** La Tournée du jour du plan (§3.5) gagne quatre choses.
  - **Une Ligne imposée** par la date.
  - **Une règle du jour**, tirée d'une courte liste, jamais la même deux jours de suite. Exemples : « Journée bus », « Kiosque à moitié prix », « Zéro Annuler, double tickets ».
  - **Le Dépôt neutralisé** : tout le monde part avec la même chose.
  - **Un calendrier** : un tampon par jour joué, doré si la run est gagnée au premier essai. Il n'y a **pas** de compteur de jours d'affilée.

  Le premier essai, l'essai officiel, rapporte des kilomètres comme une run normale, et un tampon dans l'Album. Les essais suivants et les jours de l'archive ne rapportent rien : la graine est connue, ce serait des kilomètres gratuits.
- **Pourquoi c'est ludique.**
  - Les trois modificateurs du jour de *Slay the Spire* donnent des combinaisons qu'on ne croise pas ailleurs [14].
  - La quotidienne de *Spelunky* fait du reste du jeu un entraînement, et un jeu solo devient un sujet de conversation [26].
  - Sans compteur de série, on ne joue pas par peur de perdre sa série. Ce serait une récompense de présence (§1.2).
- **Où dans le plan.** Étape 5.
- **Solveur, générateur, garantie.** La graine de la date fixe les niveaux. La Ligne et la règle du jour sont fixées par la date, jamais par les choix du joueur. Le Dépôt est neutralisé : c'est la condition pour que la même rue donne le même niveau pour tous (étape 5 du plan). Les règles du jour sont des familles (a) et (b), simulées à l'avance.
- **Taille.** S.
- **Risque.** Une règle du jour trop dure un jour donné. Parade : une liste courte, testée par les bots, et une archive des jours passés, jouable à tout moment.

### Le tableau d'ensemble

| N° | Élément | Famille du plan | Preuve | Taille | Étape du plan | Élément voisin chez Gemini |
|---|---|---|---|---|---|---|
| MB1 | Le compteur kilométrique | méta | intacte | S | 1 (affiché), 2 | M2-10 (Jetons de service) |
| MB2 | Le Dépôt | (b) | intacte | M | 2, 4 | M2-10 (Dépôt) |
| MB3 | Le quatrième klaxon | (b) | intacte | S | 2 | M2-10, poste « Sang-froid » |
| MB4 | Le rodage des bonus | (b) | intacte ; Mélanger à vérifier | S–M | 4 | M2-11 (grades) |
| MB5 | Le bon de départ | (a), (b) | intacte | S | 3, 4 | – |
| MB6 | Les objets trouvés | (b) | intacte | S | 4 | M2-13 (casier) |
| MB7 | Le thermostat | panneaux | intacte | S | 4 | M2-14 (escalier), en partie |
| MB8 | Les Lignes | (a), (b) | intacte ; l'Express à mesurer | M | 4 | M2-12 (postes) |
| MB9 | Les galons de ligne | méta | intacte | S | 4 | M2-15 (tampons or), en partie |
| MB10 | L'inauguration | interface | intacte | S | 3 | M2-9 (« Nouveau ») |
| MB11 | Les missions de la Régie | méta | intacte | S–M | 4 | M2-16 (missions), M2-19 |
| MB12 | L'Album | méta | intacte | S–M | 4 | M2-15 (catalogue) |
| MB13 | Le Plan du réseau | interface | intacte | M | 4 | M2-20 (Dépôt miniature), en partie |
| MB14 | Le Rétroviseur | axe instructif | intacte | S–M | 6 | – |
| MB15 | Sobre ou Convoi | reliques de gain | intacte | S–M | 3 | – |
| MB16 | Le compteur de cascade | tickets | intacte | M | 3 | M2-1 (+ et ×), M2-8 |
| MB17 | Les correspondances | reliques | intacte | M | 3, 4 | M2-2 (fusions) |
| MB18 | Le dernier klaxon | interface | intacte | S | 2 | M2-7 (sauvetage) |
| MB19 | Le Service de nuit | génération | prouvée, à mesurer en bande basse | S–M | 4 | M2-5 (heures supp') |
| MB20 | Le défilé et le tableau des départs | interface | intacte | S–M | 1, 4 | M2-17 (cérémonie) |
| MB21 | La Tournée du jour, côté méta | graine du jour | intacte | S | 5 | M2-18 |

**Aucun élément ne touche au moteur ni au solveur.** Deux demandent une mesure nouvelle : la bande de l'Express (MB8) et la bande basse du Service de nuit (MB19). Un dépend de la 1.0 : Mélanger rodé (MB4).

### Le noyau que je construirais d'abord

Si l'on ne garde que sept éléments, ce sont ceux-ci, dans l'ordre :
1. **MB1 et MB20** à l'étape 1 : le compteur et le tableau des départs. La Tournée nue a déjà un bilan qui fait envie.
2. **MB2 et MB3** à l'étape 2 : le Dépôt de base et le quatrième klaxon. C'est la réponse directe à la demande.
3. **MB15 et MB16** à l'étape 3 : les deux écoles et le compteur de cascade. C'est le plaisir du build.
4. **MB19** à l'étape 4 : le Service de nuit, le tour d'honneur.

---

## 3. La Tournée vue par le joueur

### 3.1 Sa 6ᵉ Tournée, minute par minute

Un téléphone, en portrait. On suit la lecture B du §1.13. **Les durées, les prix et les gains sont des hypothèses** ; aucun n'est mesuré. Les étapes 1 et 2 du plan les régleront.

**Avant de partir.** Guillaume a 405 km au compteur, sur cinq Tournées : trois perdues (aux niveaux 6, 7 et 8), deux gagnées. Il a déjà acheté au Dépôt le premier rang de la Trousse de bord (60 km). Il lui reste 345 km.

| Temps | Écran | Ce qu'il voit et ce qu'il fait | Ce qu'il ressent |
|---|---|---|---|
| 0:00–0:30 | Dépôt | Il a atteint l'heure de pointe à sa 3ᵉ Tournée : le Klaxon de réserve est à vendre. Il l'achète (300 km ; il lui en reste 45). Le 4ᵉ klaxon, en laiton, se visse à côté des trois autres. | Le gros achat attendu depuis deux runs. |
| 0:30–1:00 | Accueil | Le Plan du réseau montre cinq lignes, dont deux arrivées au Terminus. Le thermostat ne propose rien (2 victoires sur 5). Trois missions épinglées : « 3 bus pleins dans un même niveau », « un niveau sans dépasser 3 places », « perdre 3 fois à l'heure de pointe » (1 sur 3). La run précédente était gagnée : trois bons de départ. Il prend la Grue. Quartiers tirés : Écoles, Zone d'activités, Gare. Heure de pointe annoncée : « 4 places ouvertes, une couleur en groupes ». | Il prépare son plan avant le premier coup. |
| 1:00–2:40 | Niveau 1, Écoles, fluide | Réserve : 3 Annuler, 1 + Place, 1 Aimant, 1 Grue ; aucun ticket. Beaucoup de bus. Il gagne au par. | Un départ facile, pour se chauffer. |
| 2:40–3:00 | Relevé et récompense | Trois cartes : Gros porteurs, 1 Annuler, 5 tickets. Gros porteurs porte un ruban : il ne l'a jamais vue. Il la prend. Les ciseaux coupent le ruban, trois klaxons sonnent. | Une première fois, marquée. |
| 3:00–3:15 | Carrefour | Deux rues : 6×7 fluide (+3 tickets) ou 6×8 dense, riche en bus (+6). Avec Gros porteurs, il prend la dense. | La synergie choisit pour lui, ou presque. |
| 3:15–5:30 | Niveau 2, dense | Il garde trois véhicules presque pleins, puis un seul toucher les fait partir l'un après l'autre : ×1, ×2, ×3. Le klaxon monte d'un demi-ton à chaque départ. 14 tickets. Le 3ᵉ bus plein valide une mission : un petit ruban s'allume dans un coin. | Le plan a marché, et ça se voit. |
| 5:30–5:45 | Récompense | Il prend 5 tickets, pour le kiosque. | |
| 5:45–8:10 | Niveau 3, pic | Bouchon : il perd un klaxon (il en reste 3). La frise montre que tout restait gagnable quatre coups plus tôt. Il rejoue et gagne. | « Je vois mon erreur. » |
| 8:10–9:00 | Kiosque 1 | Aux objets trouvés l'attend Covoiturage, déposé à la fin de la run 5 : offert, puisqu'elle était gagnée. Avec Gros porteurs, la carte de Covoiturage s'allume : une correspondance est possible. Il achète aussi une + Place. | « Au prochain kiosque, peut-être… » |
| 9:00–10:50 | Niveau 4, Zone d'activités | Deux garages. Victoire au par. En récompense, il prend Place nette, une relique Sobre, avec un ruban. | Il essaie l'autre école. |
| 10:50–12:50 | Niveau 5, rue bouchée | Il a pris la rue bouchée pour ses 8 tickets. Une cascade de 4 départs, avec Covoiturage et Gros porteurs : 23 tickets. Le compteur grossit, des étincelles sautent. | Le build s'emballe. |
| 12:50–15:10 | Niveau 6, pic | Premier essai perdu (il reste 2 klaxons). Au second, à 4 places sur 5, il ouvre la + Place, puis la libère deux coups plus tard. Victoire. | Il a dépensé un bonus au bon moment. |
| 15:10–15:50 | Kiosque 2 | La carte dorée attend : la correspondance **Bus de ville** (chaque bus dans une cascade compte double). Il l'achète ; elle remplace Gros porteurs. | La moitié qui manquait. |
| 15:50–17:20 | Niveau 7, Gare, fluide | Une couleur en groupes, deux bus en cascade, Bus de ville paie. | La puissance, gagnée par ses choix. |
| 17:20–20:00 | Niveau 8, heure de pointe | Premier essai perdu : il reste **1 klaxon**. Sans le 4ᵉ, la run s'arrêtait là. Le dernier klaxon tremble, la foule murmure. Au second essai, la Grue sort un bus enfoui, l'Aimant remplit deux camionnettes. Victoire. Un silence, puis les chapeaux volent : « Ouf ! » | Le pic de la run. |
| 20:00–20:10 | Victoire | La Tournée est gagnée et enregistrée. Il prend le Service de nuit. | Plus rien à perdre. |
| 20:10–23:30 | Service de nuit | La palette passe à la nuit. 1ᵉʳ arrêt de nuit : Bus de ville fait une cascade de 5. 2ᵉ arrêt : perdu, la patience tombe à zéro. Record : 1 arrêt de nuit. | Le tour d'honneur. |
| 23:30–24:00 | Bilan | Le défilé : 151 véhicules. Le tableau des départs pivote, niveau par niveau. Le compteur tourne : 80 km pour les huit niveaux, +10 pour les deux pics, +10 pour l'heure de pointe, +5 pour la nuit, soit 105 km. La mission des bus ouvre la Navette des écoles : un nouveau ruban à couper. Trois positions entrent au Rétroviseur. Une ligne s'ajoute au Plan, avec ses premiers pointillés de nuit. | Il ferme le téléphone avec une idée pour la suivante. |
| après | Dépôt | Il dépose Place nette aux objets trouvés : Covoiturage y était la dernière fois, il ne peut pas l'y remettre. Avec 150 km (45 + 105), il achète le Fonds de caisse (50 km) et l'Étal du kiosque (80 km). **Son Dépôt de base est complet.** | |

**Ce que la méta a fait dans cette run.**
- Le 4ᵉ klaxon a sauvé la run à l'heure de pointe.
- Le bon de départ a donné la Grue qui a sorti le bus enfoui.
- Les objets trouvés ont amorcé la correspondance.
- La Trousse a donné un Annuler de plus dès le premier niveau.

Rien de tout cela n'a rendu un niveau plus facile à prouver. Chaque niveau restait gagnable sans rien ; la méta a donné de la marge pour ses erreurs.

### 3.2 Ce qui change à la 10ᵉ, à la 30ᵉ et à la 100ᵉ run

Les taux de réussite sont des ordres de grandeur, calculés avec les hypothèses du §1.13 ; ils ne sont pas mesurés.

| Repère | Ce que la méta a changé | Ce qu'il vit | Pourquoi il revient |
|---|---|---|---|
| **10ᵉ run** (environ 800 km parcourus) | Dépôt de base complet, plus le Carnet de route (une sonde au départ). Deux Lignes : l'Omnibus et la Navette des écoles. Album rempli au quart. Effet domino débloqué. Une correspondance connue. Quatre positions du Rétroviseur réussies. | Il atteint l'heure de pointe environ 8 fois sur 10 et gagne environ 7 Tournées sur 10 (calcul, p = 0,76 et 4 klaxons). Le thermostat lui propose pour la première fois un panneau : Travaux. Il l'accepte, et retombe vers 2 sur 3. | **La montée en puissance et la découverte.** Chaque run rapporte de quoi acheter ou débloquer quelque chose ; l'Album a encore beaucoup de silhouettes. |
| **30ᵉ run** (environ 2 300 km) | Dépôt plein depuis la 18ᵉ ou la 20ᵉ run. Il change ses réglages selon la Ligne : avec la Navette, la Trousse en réglage B pour choisir la Grue. Quatre Lignes, dont l'Express. Galons 2 et 4 sur deux Lignes. Album aux trois cinquièmes. | Il joue à l'affluence 4 ou 5 pour rester près de deux sur trois. Il ne joue plus pour finir : il joue pour monter une machine, une Ligne, une école, une correspondance. Son record en Service de nuit est de 6 à 8 arrêts. Le Rétroviseur se remplit moins vite : il retombe moins dans les mêmes pièges. | **La maîtrise et l'expression.** La verticale a fait son travail ; le plaisir passe aux builds, aux galons et aux records. |
| **100ᵉ run** | La verticale est finie depuis longtemps. Il joue parfois la Tournée nue, Dépôt coupé, pour son record de puriste. Galons 6 et 8. Tampons or sur la moitié des reliques. Les quatre missions secrètes. Environ 60 tampons au calendrier de la Tournée du jour. | Trois plaisirs alternent : un galon 8 avec une Ligne difficile ; un build qui va loin dans la nuit ; la Tournée du jour, dix minutes, à armes égales. Le Plan du réseau est devenu une ville dense de cent lignes. | **Le rituel et l'expertise.** Il ne lui reste rien à acheter ; il lui reste tout à réussir. |

---

## 4. La comparaison avec Gemini

Gemini a travaillé sur la même demande (`gemini/m2_elements_ludiques.md`). Je l'ai lu au début de ce travail, avant ma propre recherche. Les ressemblances du §4.2 ne sont donc pas des confirmations indépendantes : sa liste a pu orienter la mienne. J'ai vérifié ses 17 liens : dix moi-même (dont un avec le sous-agent), sept par un sous-agent seul, qui a ouvert les pages que je n'ai pas lues. La colonne « Vérifié par » le dit pour chaque lien.

### 4.1 Ce que Gemini apporte en plus

Sept idées que je n'ai pas, ou qu'il traite mieux :
- **La relance de l'étal, à prix croissant** (M2-4). C'est un bon débouché pour les tickets en trop d'un build qui s'emballe : la meilleure parade à l'inflation de mon MB16.
- **La valise de service aux pics** (M2-4). Une récompense à trois paliers, dont le meilleur est garanti si l'on a tenu le par ou fini sans annuler. Elle a le plaisir du coffre, mais elle paie l'adresse, pas la chance.
- **Les offres à double tranchant** (M2-6) : une rue « zone rouge », ou un contrat qui donne tout de suite et coûte plus tard (un kiosque fermé, un panneau qui s'allume). Je n'ai aucun choix de ce genre. Il enrichit le carrefour.
- **Le recyclage des bonus** (M2-3). Un beau coup recharge un bonus, ce qui ôte la peur de le dépenser. Il irait bien avec l'école du Convoi (MB15).
- **L'escalier entre l'affluence et le Dépôt** (M2-14). Les derniers rangs du Dépôt s'ouvrent en gagnant à une affluence donnée. Le lien entre puissance et difficulté choisie y est plus fort que dans mon thermostat (MB7).
- **L'ordre des reliques** (M2-1). On les range avant le décompte, et l'ordre change le résultat. C'est une décision spatiale de plus, lisible au doigt.
- **L'indice qui se précise** après 15 runs pour une mission secrète (M2-19). Je l'ai repris dans MB11.

Gemini propose aussi des **emplacements de reliques** limités (M2-10, de 2 à 5). Le plan n'a pas de limite, sauf pour les reliques de marge. Une limite rendrait chaque relique plus chère à prendre, mais c'est une règle nouvelle : il faudrait la décider à part.

### 4.2 Ce qui converge : à ne pas compter deux fois

Quatorze paires couvrent dix-huit de mes éléments. À la fusion des deux recherches, il faut garder une seule version de chaque paire :

| Le mien | Celui de Gemini | Ce qui diffère |
|---|---|---|
| MB1 et MB2 (kilomètres, Dépôt) | M2-10 (Jetons, Dépôt) | Le mien a des prix chiffrés, la lecture A/B et aucune place permanente. |
| MB3 (quatrième klaxon) | M2-10, poste « Sang-froid » | Le mien en fait un palier à part, avec son poids calculé. |
| MB4 (rodage) | M2-11 (grades) | Le mien progresse par l'usage, en un seul cran. |
| MB6 (objets trouvés) | M2-13 (casier) | Le mien marche aussi après une défaite. |
| MB8 (Lignes) | M2-12 (postes) | Le mien annonce la Ligne par sa condition de déblocage. |
| MB11 (missions) | M2-16, M2-19 | Le mien interdit les missions de présence et ouvre une relique par la défaite. |
| MB12 (Album) | M2-15 (catalogue) | Le mien ne s'appuie pas sur l'effet Zeigarnik. |
| MB13 (Plan du réseau) | M2-20 (Dépôt miniature) | Le mien trace l'histoire des runs et permet de les rejouer. |
| MB16 et MB17 (cascade, correspondances) | M2-1, M2-2, M2-8 | Le mien part de la cascade, qui existe déjà sur le plateau. |
| MB18 (dernier klaxon) | M2-7 (sauvetage) | Le mien ne donne aucun ticket pour le danger. |
| MB7 (thermostat) | M2-14 (escalier), en partie | Le mien suggère un panneau ; celui de Gemini verrouille les derniers rangs du Dépôt. |
| MB9 et MB10 (galons, inauguration) | M2-15 (tampons or) et M2-9 (ruban « Nouveau »), en partie | Les miens comptent les galons par Ligne, et coupent le ruban. |
| MB19 (Service de nuit) | M2-5 (heures supp') | Presque identiques. |
| MB20 et MB21 (bilan, Tournée du jour) | M2-17, M2-18 | Presque identiques. |

Trois éléments n'ont pas de jumeau : **MB5** (le bon de départ et son réconfort), **MB14** (le Rétroviseur) et **MB15** (les deux écoles, Sobre et Convoi).

### 4.3 Ce qui est fragile dans son raisonnement

1. **Aucun chiffre sur la verticale.** Gemini affirme que les deux premiers rangs de son Dépôt suffisent pour rester à deux runs gagnées sur trois (M2-14). Rien ne le calcule. Or ce Dépôt cumule une patience de 4, jusqu'à deux bonus de plus au départ, jusqu'à 10 tickets, des articles 15 % moins chers, jusqu'à cinq reliques actives et des relances gratuites. La patience de 4, à elle seule, fait passer une base à deux sur trois de 68 % à 84 % (§1.13, calcul). La question de la lecture A ou B n'est pas posée.
2. **Récompenser le danger.** M2-7 donne +2 tickets quand on gagne après trois coups avec toutes les places sauf une prises. Cela pousse à remplir les places exprès, à l'inverse de la prime du par.
3. **Des grades qui vident un choix.** La Grue au grade or « ne brise pas le contrat sans bonus » une fois par run, et la + Place au grade or « ne fait plus perdre la prime de par » (M2-11). Un contrat qui ne contraint plus n'est plus une décision.
4. **Les relances doivent rester déterministes.** La relance gratuite du carrefour et de la récompense (M2-10, poste « Passe-droit ») doit sortir d'une suite fixée par la graine. Gemini ne le dit pas. Il neutralise bien le Dépôt dans la Tournée du jour.
5. **L'effet Zeigarnik** sert de fondement à son catalogue (§1.4 et M2-15). Or l'effet est contesté, et une méta-analyse de 2025 ne trouve aucun avantage de mémoire (§1.6, [37]).
6. **Les sources d'autorité sont souvent mal attribuées** (§4.4 et §4.5). Les idées tiennent souvent, mais pas les citations : plusieurs affirmations sur *Balatro*, *Isaac* et *Slay the Spire* ne sont pas dans les pages citées.

### 4.4 Ses liens, vérifiés un par un

| # | Lien cité par Gemini | État | Ce que dit la page | Verdict | Vérifié par |
|---|---|---|---|---|---|
| 1 | Wikipédia, *Compulsion loop* | s'ouvre | un cycle en trois temps, renforcé par le ratio variable ; Skinner. Rien sur une boucle qui « finit en corvée ». | en partie | sous-agent |
| 2 | DOI de Ryan, Rigby et Przybylski (2006) | le DOI mène chez Springer, qui bloque l'outil | la notice de l'université Ewha : autonomie, compétence et lien prédisent le plaisir et le jeu futur | soutenu | moi (notice Ewha [30]) et le sous-agent |
| 3 | selfdeterminationtheory.org, …/player-experience-of-need-satisfaction-pens/ | **404** ; la bonne adresse dit *needs* au pluriel [29] | la présentation de PENS | soutenu, à la bonne adresse | moi |
| 4 | The Guardian, histoire de *Vampire Survivors* (2023) | l'outil est refusé ; le même article existe sur un agrégateur | Galante a codé des machines à sous ; le passage sur la monétisation est derrière un mur payant | invérifiable en partie | sous-agent |
| 5 | Game Developer, …/pc/…open-sourced-fueled-fever-dream | **mauvaise adresse** (page de liste) ; la bonne est …/design/…open-source-fueled-fever-dream [17] | seulement l'ouverture des coffres. Rien sur les évolutions, les déblocages, les succès. | en partie | moi |
| 6 | Game Informer, entretien avec LocalThunk (21 mars 2024) | s'ouvre [2] | il recale les Jokers trop forts, retire les faibles ; le trop fort peut amuser s'il ne devient pas le chemin le plus facile. Rien sur « + » et « × », les redéclenchements, le mode sans fin, la relance. | non soutenu, et en partie contredit | moi et le sous-agent |
| 7 | LocalThunk, *The Balatro Timeline* | s'ouvre [3] | la flamme du score, suggérée par un ami : oui. Rien sur un refus de rééquilibrer. | en partie | moi |
| 8 | Game Developer, postmortem d'*Isaac* | **mauvaise adresse** (il manque « -i- ») ; la bonne est [9] | 70 % d'objets qui se cumulent : oui. Le *Zelda* et le jeu qui grandit : oui. Les objets risqués défendus pour les anecdotes : non. | en partie | moi |
| 9 | Game Developer, *Road to the IGF : Slay the Spire* | **mauvaise adresse** ; la bonne est …/disciplines/…-i-slay-the-spire-i- [11] | synergies fortes, aucune stratégie dominante. Rien sur des mots-clés qui se recoupent. | en partie | moi |
| 10 | YouTube F1Wf75xACq4, « GDC 2019 *Slay the Spire* » | **cet identifiant n'existe pas** ; la conférence est sous 7rqfbvnO_H0 | aucune transcription | invérifiable | sous-agent |
| 11 | PC Gamer, troisième personnage de *Slay the Spire* | la page s'ouvre, le texte est illisible | – | invérifiable | sous-agent |
| 12 | Washington Post, entretien avec Greg Kasavin (2020) | **403** | – | invérifiable ; GameSpot [19] soutient le retour au hub et le progrès sans victoire | sous-agent |
| 13 | YouTube, podcast de la GDC avec Greg Kasavin | le titre correspond, sans « Ép. 16 » | aucune transcription | invérifiable | sous-agent |
| 14 | YouTube, *Juice it or lose it* | le titre correspond [38] | – | soutenu (l'identité seulement) | moi |
| 15 | Game Developer, Folmer Kelly, …-quot-juice-it-or-lose-it-quot- | **mauvaise adresse** ; la bonne est …-juice-it-or-lose-it- [40] | l'excès de juice coûte de l'immersion, et le contexte est négligé. Pas un mot sur la lisibilité. | en partie | moi |
| 16 | YouTube, GMTK, *Roguelikes, Persistency, and Progression* | le titre correspond | aucune transcription | invérifiable | sous-agent |
| 17 | Wikipédia, *Zeigarnik effect* | s'ouvre [37] | la définition, mais aussi la controverse, les répliques ratées et la méta-analyse de 2025 | la définition est soutenue ; l'usage comme fait acquis ne l'est pas | moi |

**Le bilan.** Sur 17 liens :
- **5 adresses sont fausses** telles que citées (n° 3, 5, 8, 9, 15) ; on retrouve la bonne à chaque fois ;
- **1 identifiant de vidéo n'existe pas** (n° 10) ;
- **3 pages sont bloquées** (n° 2 chez l'éditeur, 4 et 12) et **1 est illisible** (n° 11) ;
- **3 vidéos** n'ont pas de transcription : on ne peut vérifier que leur titre (n° 13, 14, 16) ;
- seuls les n° 2, 3 (à la bonne adresse) et 14 soutiennent pleinement ce que Gemini leur fait dire ; le n° 17 ne soutient que la définition.

### 4.5 Le vrai mal sourcé, et le non soutenu

**Vrai, mais pas dans la page citée.**
- Le mode sans fin après l'Ante 8 de *Balatro* : vrai (Balatro Wiki [8]), absent de Game Informer.
- Le score de *Balatro* en jetons × multiplicateur : vrai (LocalThunk [3]), absent de Game Informer.
- Les évolutions et les coffres de *Vampire Survivors* : vrais (Wikipédia [15]), absents de l'article de Game Developer.
- Les succès de *Vampire Survivors* qui poussent à essayer d'autres personnages : vrai (The Conversation [18]).
- Le refus de la monétisation mobile par poncle : The Conversation le dit [18].
- La remise à zéro du Miroir de *Hades* : vraie (GameSkinny [22]).
- Les trois modificateurs du jour de *Slay the Spire* : vrais (Kotaku [14]) ; Gemini ne cite rien.
- Le pilote d'*Into the Breach* qui passe à la ligne temporelle suivante : vrai selon le wiki lu par le sous-agent ; Gemini ne cite rien. Je ne l'ai pas lu moi-même, et je ne m'en sers pas.

**Non soutenu, ou contredit.**
- LocalThunk « évite un équilibrage trop policé » : contredit. Il a retouché chaque Joker et recale ceux qui écrasent les stratégies voisines [1] [2]. La nuance juste : un Joker trop fort peut amuser, tant qu'il ne devient pas le chemin le plus facile [2].
- McMillen « défend les objets volatils parce qu'ils font les meilleures anecdotes » : absent du postmortem [9].
- Mega Crit « conçoit des mots-clés qui se recoupent ; le joueur croit avoir inventé son combo » : absent [11].
- La conférence de 2019 de *Slay the Spire* sur les déblocages contre la surcharge : invérifiable, l'identifiant de vidéo est faux.
- L'effet Zeigarnik présenté comme acquis : contesté [37].
- La boucle de compulsion qui « finit en corvée » : absente de Wikipédia. Une idée voisine est chez Mandryka [33].
- Folmer Kelly et la « lisibilité » : il parle d'immersion et de contexte [40].
- Mark Brown et la persistance qui « écrase l'adresse » : invérifiable sans transcription.

---

## 5. Les sources

J'ai ouvert chaque page de la liste 5.1 pendant cette recherche, le 30 novembre 2026. Je dis ce qu'elle soutient ici. Les paraphrases sont les miennes. Les wikis de joueurs décrivent des règles de jeu ; ils ne disent rien des intentions des auteurs.

### 5.1 Les sources ouvertes et utilisées

**Balatro**
- [1] Mike Holmes, *Balatro Interview – LocalThunk on an "indie take on solitaire with a poker coat of paint"*, Rogueliker, 7 mars 2024. Chaque Joker retouché ; le trop fort écrase les stratégies voisines ; l'équilibrage à l'instinct ; des synergies qui orientent. https://rogueliker.com/balatro-interview/
- [2] Marcus Stewart, *Balatro Was Almost Called Joker Poker And Other Details From Its Creator*, Game Informer, 21 mars 2024. Le trop fort retouché, le faible retiré ; le trop fort amusant, sauf s'il devient le chemin le plus facile ; le goût des stratégies émergentes. https://www.gameinformer.com/interview/2024/03/21/balatro-was-almost-called-joker-poker-and-other-details-from-its-creator
- [3] LocalThunk, *The Balatro Timeline*, blog de l'auteur, 6 mars (année non affichée ; le billet couvre jusqu'à la sortie de février 2024). Jetons × multiplicateur dès le prototype de fin 2021, d'après *Luck be a Landlord* ; la flamme du score suggérée par un ami. https://localthunk.com/blog/balatro-timeline-3aarh
- [4] Balatro Wiki, *Jokers*. 45 Jokers verrouillés sur 150 ; conditions affichées avec leur progression ; Mr. Bones ouvert en perdant 5 runs ; « non découvert » dans la collection. https://balatrowiki.org/w/Jokers
- [5] Balatro Wiki, *Decks*. 15 jeux, chacun avec une règle ; leurs conditions de déblocage ; 20 jeux de défi. https://balatrowiki.org/w/Decks
- [6] Balatro Wiki, *Stakes*. 8 mises cumulatives, qui progressent jeu par jeu. https://balatrowiki.org/w/Stakes
- [7] Balatro Wiki, *Stake Stickers*. L'autocollant gagné par un Joker tenu lors de la victoire ; l'or ; le succès qui demande l'or partout. https://balatrowiki.org/w/Stake_Stickers
- [8] Balatro Wiki, *Endless Mode*. La victoire à l'Ante 8, puis le mode sans fin pour le record, jusqu'au débordement de l'Ante 39. https://balatrowiki.org/w/Endless_Mode

**The Binding of Isaac**
- [9] Edmund McMillen, *Postmortem: McMillen and Himsl's The Binding of Isaac (2011)*, Game Developer, 28 novembre 2012. 70 % d'objets cumulables ; un jeu qui paraît sans fin ; le *Zelda* d'enfance ; un nouveau chapitre après la fin supposée. https://www.gamedeveloper.com/business/postmortem-mcmillen-and-himsl-s-i-the-binding-of-isaac-i-
- [10] The Binding of Isaac: Rebirth Wiki, *Achievements*. 178 secrets dans *Rebirth*, 641 au total ; Magdalene et ses 7 cœurs, Cain et ses 55 pièces. https://bindingofisaacrebirth.wiki.gg/wiki/Achievements

**Slay the Spire**
- [11] Joel Couture, *Road to the IGF: Mega Crit Games' Slay the Spire*, Game Developer, 22 janvier 2020. Les synergies fortes comme marque de fabrique ; aucune stratégie dominante ; récompenser la maîtrise. https://www.gamedeveloper.com/disciplines/road-to-the-igf-mega-crit-games-i-slay-the-spire-i-
- [12] Wikipédia (anglais), *Slay the Spire*. Des points à chaque run, finie ou ratée ; 20 niveaux d'Ascension ; la montée quotidienne. https://en.wikipedia.org/wiki/Slay_the_Spire
- [13] Slay the Spire Wiki, *First Blessing*. Quatre bénédictions si le boss du premier acte a été atteint, sinon deux, sûres. https://slaythespire.wiki.gg/wiki/First_Blessing
- [14] Ethan Gach, *Slay the Spire's Daily Challenges Keep Getting Better*, Kotaku, 14 mars 2018. Trois modificateurs par jour, jamais les mêmes deux jours de suite ; des arbitrages plutôt que des punitions. https://kotaku.com/slay-the-spires-daily-challenges-keep-getting-better-1823780588

**Vampire Survivors**
- [15] Wikipédia (anglais), *Vampire Survivors*. Les évolutions, les coffres, l'or entre deux runs, les défis qui ouvrent des modes, dont le sans fin ; les animations de coffre inspirées des machines à sous. https://en.wikipedia.org/wiki/Vampire_Survivors
- [16] Vampire Survivors Wiki, *PowerUps*. Des améliorations permanentes ; chaque achat renchérit les autres ; le remboursement ; la désactivation au maximum. https://vampire.survivors.wiki/w/PowerUps
- [17] Bryant Francis, *Vampire Survivors development sounds like an open source-fueled fever dream*, Game Developer, 14 août 2024. Le passé dans le jeu d'argent n'a influencé que l'ouverture des coffres. https://www.gamedeveloper.com/design/vampire-survivors-development-sounds-like-an-open-source-fueled-fever-dream
- [18] Peter Howell, *Vampire Survivors: how developers used gambling psychology to create a Bafta-winning game*, The Conversation, 13 avril 2023. L'alternance domination–tension ; les succès qui font essayer ; l'or entre deux runs ; poncle et la monétisation mobile évitée. https://theconversation.com/vampire-survivors-how-developers-used-gambling-psychology-to-create-a-bafta-winning-game-203613

**Hades et Hades II**
- [19] Aron Garst, *Hades Changes What It Means To Be A Roguelike*, GameSpot, 16 octobre 2020. Un progrès qui ne dépend pas de la victoire ; le retour à la Maison. https://www.gamespot.com/articles/hades-changes-what-it-means-to-be-a-roguelike/1100-6483420/
- [20] Wikipédia (anglais), *Hades (video game)*. Le Pacte, ouvert après la première victoire, et ses récompenses rares ; le mode Dieu. https://en.wikipedia.org/wiki/Hades_(video_game)
- [21] Tomas Franzese, entretien avec Greg Kasavin sur le mode Dieu, Inverse, 11 août 2021 (mis à jour le 20 février 2024). 20 % au départ, +2 % par mort, 80 % au plus ; activable à tout moment ; les ennemis ne sont pas affaiblis. https://inverse.com/gaming/hades-god-mode-interview
- [22] Jonathan Moore, *How to Reset the Mirror of Night in Hades*, GameSkinny, 16 août 2021. Une clé chthonienne rend toute l'Obscurité dépensée. https://www.gameskinny.com/tips/how-to-reset-the-mirror-of-night-in-hades/
- [23] David Lennard, guide de la Liste des prophéties de *Hades*, Screen Rant, 24 août 2021. Les types de prophéties et leurs récompenses. https://screenrant.com/hades-unlock-fated-list-minor-prophecies-guide/
- [24] Mobalytics, *Hades 2 Arcana Cards System Guide*, 15 septembre 2025 (mis à jour le 8 octobre 2025). La Prise, jusqu'à 30 ; les cartes qui s'éveillent ; les configurations enregistrées. https://mobalytics.gg/hades-2/guides/arcana-cards-system

**Autres roguelites**
- [25] Sébastien Bénard, billet sur *Dead Cells*, PlayStation Blog, 25 janvier 2018. Le progrès même quand la run finit tôt ; une force à la mesure de l'adresse ; maîtriser ce qu'on a. https://blog.playstation.com/archive/2018/01/25/gorgeous-rogue-lite-action-platformer-dead-cells-is-battling-onto-ps4-this-year
- [26] Mike Rose, *The understated genius of the Spelunky Daily Challenge*, Game Developer, 29 août 2013. Un essai, les mêmes niveaux pour tous ; le jeu normal devient un entraînement. https://www.gamedeveloper.com/design/the-understated-genius-of-the-i-spelunky-i-daily-challenge
- [27] Mark Brown, *Blue Prince: can a random puzzle game work?*, Game Maker's Toolkit, 8 mai 2025. Savoir sans pouvoir agir ; un hasard peu contrôlable ; un jeu qui ne respecte pas son temps. https://gmtk.substack.com/p/blue-prince-can-a-random-puzzle-game
- [28] Scott LaGrasta, *On Roguelikes and Metagames*, Game Developer, 28 mai 2015. La critique de Mark R. Johnson ; les joueurs polarisés de *FTL* ; la méta comme panneau indicateur. https://gamedeveloper.com/design/on-roguelikes-and-metagames
- [41] Alex Wiltshire, *Reimagining failure in strategy game design in Into the Breach*, Game Developer, 28 février 2018. Le réseau électrique de 7 points ; une ville perdue en coûte un ; les robots réparés après chaque combat. https://www.gamedeveloper.com/design/reimagining-failure-in-strategy-game-design-in-i-into-the-breach-i-

**La motivation**
- [29] Center for Self-Determination Theory, *Player Experience of Needs Satisfaction (PENS)*. Les trois besoins, ce qui les nourrit, leur lien avec le plaisir et la persistance. https://selfdeterminationtheory.org/player-experience-of-needs-satisfaction-pens/
- [30] Ryan, Rigby et Przybylski, *The motivational pull of video games: A self-determination theory approach*, *Motivation and Emotion* 30(4), 347–363, 2006. Notice et résumé lus sur le portail de l'université Ewha. https://pure.ewha.ac.kr/en/publications/the-motivational-pull-of-video-games-a-self-determination-theory-/ (DOI : https://doi.org/10.1007/s11031-006-9051-8)
- [31] Deci, Koestner et Ryan, *A meta-analytic review of experiments examining the effects of extrinsic rewards on intrinsic motivation*, *Psychological Bulletin* 125(6), 627–668, 1999. Résumé lu sur le portail de l'université Ewha. https://pure.ewha.ac.kr/en/publications/a-meta-analytic-review-of-experiments-examining-the-effects-of-ex/
- [32] Joseph Kim, *What Is The Compulsion Loop?*, GameAnalytics, mis à jour le 21 mars 2025. https://www.gameanalytics.com/blog/the-compulsion-loop-explained
- [33] Alexandre Mandryka, *Compulsion loop is withdrawal driven*, Game Developer, 10 août 2016. https://www.gamedeveloper.com/design/compulsion-loop-is-withdrawal-driven
- [34] Kivetz, Urminsky et Zheng, *The Goal-Gradient Hypothesis Resurrected*, *Journal of Marketing Research* 43, 39–58, 2006. Résumé lu sur le site de Columbia. https://business.columbia.edu/faculty/research/goal-gradient-hypothesis-resurrected-purchase-acceleration-illusionary-goal
- [35] Changing Minds, *Endowed progress*. L'expérience de Nunes et Drèze (2006) : 34 % contre 19 %. Le site ne donne pas la référence complète de l'article. https://www.changingminds.org/explanations/theories/endowed_progress.htm
- [36] Wikipédia (anglais), *Peak–end rule*. La règle, l'expérience de l'eau froide, ses limites. https://en.wikipedia.org/wiki/Peak%E2%80%93end_rule
- [37] Wikipédia (anglais), *Zeigarnik effect*. La définition, la controverse, la méta-analyse de Ghibellini et Meier (2025), l'effet Ovsiankina. https://en.wikipedia.org/wiki/Zeigarnik_effect

**Le juice**
- [38] *Juice it or lose it – a talk by Martin Jonasson & Petri Purho*, vidéo YouTube. Je n'ai vérifié que le titre. https://www.youtube.com/watch?v=Fy0aCDmgnxg
- [39] Game Developer, *Vlambeer co-founder shares advice on building better action games*, 2 janvier 2014. *The Art of Screenshake*, Control Conference, Amsterdam, novembre 2013. https://gamedeveloper.com/design/vlambeer-co-founder-shares-advice-on-building-better-action-games
- [40] Game Developer, *Video: Indies, resist the urge to "juice it or lose it"*, 17 octobre 2014 (Folmer Kelly, GDC Europe). https://www.gamedeveloper.com/design/video-indies-resist-the-urge-to-juice-it-or-lose-it-

**Les chiffres du jeu** viennent du plan (`../plan.md`, §4.3, §4.5 et §7.4), qui les tient de `../faisabilite.md` (mesures sur la v0.3.1). Les calculs de run sont les miens, avec la méthode du §4.3 du plan.

### 5.2 Les pages trouvées mais pas lues, ou illisibles

Je ne m'appuie sur aucune d'elles.
- Teddy et Kenny Lee, *Rogue Legacy Design Postmortem: Budget Development*, GDC 2014. La page de session ne donne que le titre (https://www.gdcvault.com/play/1020541/). J'ai trouvé un texte des notes d'orateur dans un dossier de travail partagé, sans pouvoir en retrouver l'adresse d'origine : je ne le cite pas.
- Tom's Guide, entretien de Supergiant sur les roguelikes, et GamesRadar+, le directeur de *Hades II* sur les runs inachevées : le corps des articles n'est pas lisible par l'outil.
- PC Gamer, *Balatro* « fini » en faisant déborder le score : corps illisible. Le Balatro Wiki [8] dit la même chose.
- Destructoid, guide des Arcanes de *Hades II* : refusé (403). Les wikis Fandom de *Balatro*, *Hades* et *Vampire Survivors* : refusés (402).
- Hardcore Gaming 101 et l'aperçu de PC Gamer sur *Into the Breach* : site en maintenance, corps illisible.
- Amara, sous-titres de la vidéo de GMTK *Roguelikes, Persistency, and Progression* : page de connexion.
- Le PDF de Ryan, Rigby et Przybylski sur le site de l'université de Rochester : illisible par l'outil. J'ai lu la notice [30].
- PubMed, résumé de Deci et al. (1999) : page bloquée. J'ai lu la notice [31].
- Pages lues par le sous-agent seulement, pour la vérification du §4.4 : Wikipédia *Compulsion loop* ; l'article du Guardian, sur un agrégateur ; PC Gamer sur le Defect ; le Washington Post ; les vidéos de la GDC et de GMTK ; le wiki d'*Into the Breach* sur les pilotes.
