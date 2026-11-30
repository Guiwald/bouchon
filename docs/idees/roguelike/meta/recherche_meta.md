# La méta-progression des roguelites, au service de la Tournée

Ce document étudie ce qui reste d'une run à l'autre dans les meilleurs roguelites. Il en tire des idées pour la Tournée, le mode roguelike prévu pour *Bouchon !* (`plan.md`).

**La demande.** Le joueur-propriétaire veut récupérer des choses entre deux runs, pour aller ensuite plus loin. Il veut aussi gagner environ deux runs sur trois. C'est une méta **verticale** : des gains durables qui rendent plus fort ou mieux outillé. Elle renverse une règle du plan, qui disait que la méta élargit le choix sans rendre plus fort (`plan.md`, §1 et §5.16).

**Comment lire les renvois.**
- **[1], [2]…** renvoient aux sources du §6. Chaque page citée a été ouverte et lue pendant cette étude. Les pages marquées **(R)** ont été relues par moi, en plus de la lecture par un agent de recherche.
- **§1.6, §4.3…** sans autre précision renvoient à `plan.md`.
- **(calcul)** signale un chiffre que j'ai calculé moi-même. La méthode est celle de `plan.md`, §4.3 : 8 niveaux, un échec fait rejouer le niveau, chaque essai est indépendant.
- **Les familles (a), (a′), (b), (c)** sont celles du §4.2. En bref :
  - (a) : la règle entre dans le générateur, avant la génération ;
  - (a′) : une morsure après la génération, jamais sous le par ;
  - (b) : une marge en poche, en plus d'un niveau prouvé sans rien ;
  - (c) : un verbe nouveau pour le joueur.
- **MA1 à MA19** sont mes idées (§4). **M1-1 à M1-20** sont celles de Gemini (`gemini/m1_meta_meilleurs_roguelites.md`).
- **Un « wiki »** est un wiki de fans. Je m'en sers pour des règles de jeu, jamais pour l'avis d'un auteur.
- **Les pourcentages « Steam »** sont les statistiques globales de succès publiées par Steam. Ils comptent des joueurs, pas des runs.

---

## 0. En bref

- **Les meilleurs roguelites ont presque tous une méta verticale**, mais toujours tenue en laisse. Quatre laisses reviennent :
  1. un **plafond**, plus bas que le total, qui force à choisir ;
  2. une **montée du défi** qui va de pair avec la puissance ;
  3. un **interrupteur** : l'aide est facultative ;
  4. un **équilibrage sur la base** : le jeu reste juste sans la méta.
- **Les jeux les plus purs n'en ont pas, ou presque.** Pour *Slay the Spire*, *Balatro*, *Brotato* et *Spelunky 2*, aucune page lue ne décrit de bonus permanent. *Into the Breach* n'emporte qu'un pilote. Ils misent sur des déblocages horizontaux et sur des paliers de défi.
- **Pour *Bouchon !*, la puissance doit vivre dans la poche du joueur**, après la génération (famille b). Deux raisons :
  - le générateur recale la difficulté quand on change ses paramètres (§4.3, fait 1) : un gain qui passerait par eux serait mangé ;
  - une place ouverte pour toujours rendrait la Tournée triviale. Le plan mesure de 4 % à 48 % de runs gagnées sur 10 niveaux en Difficile (§4.3) ; sur la Tournée, j'estime 98 % (calcul, §3.3).
- **La question à trancher d'abord** (§4.1) : les deux runs sur trois valent-elles pour le joueur nu ou pour le joueur équipé ? Je recommande **le joueur équipé** : nu, il gagnerait environ 4 runs sur 10.
- **Mes cinq idées les plus fortes :**
  - **MA3, le Trousseau** : des clés à accrocher avant la run, sur peu d'anneaux ;
  - **MA5, les Voyants** : chaque type de défaite allume l'instrument qui la combat ;
  - **MA13 et MA14, les Galons et l'Anneau de risque** : la puissance et le défi montent ensemble ;
  - **MA4, les Révisions** : les bonus montent en grade, donc on s'en sert ;
  - **MA1 et MA19, le Compteur et la règle des 30 points** : chaque run compte, et la puissance totale est plafonnée et mesurée.
- **Gemini** apporte trois idées que je n'avais pas : les deux faces d'une amélioration, la prolongation après le niveau 8, l'objet emporté d'une run à l'autre. Mais ses sources tiennent mal. Sur 85 couples (phrase, lien), 7 seulement sont soutenus par la page citée (§5).

---

## 1. Une taxonomie de la méta-progression

La **méta-progression** est tout ce qui reste quand une run se termine. On en distingue huit types. Un jeu en mêle toujours plusieurs.

### 1.1 La puissance verticale

- **Définition.** Un gain durable qui rend plus fort ou mieux outillé à chaque départ. On le paie avec une monnaie gagnée en run, ou on le reçoit à un palier.
- **Exemples.**
  - Le Miroir de la Nuit de *Hades* : 24 talents permanents, rangés en 12 paires ; un seul talent actif par paire [5].
  - Le manoir de *Rogue Legacy* : l'or ramassé achète de la vie, du mana et des classes [18][21].
  - La boutique de *Vampire Survivors* : 27 bonus permanents de 1 à 10 rangs [59].
  - Le Collectionneur de *Dead Cells* : des fioles de soin en plus, des armes, des mutations [32].
  - Le culte de *Cult of the Lamb* : on devient plus fort par sa base [94].
- **Effet sur le plaisir.**
  - La défaite rapporte quelque chose. *Rogue Legacy* a ajouté sa permanence pour rendre la mort amusante, pas seulement moins douloureuse [18].
  - On sent qu'on avance, même sans progresser soi-même.
  - Un mur de difficulté finit par céder.
- **Risques.**
  - **Le grind** : répéter des runs pour accumuler. Teddy Lee voulait *Rogue Legacy* gagnable sans grind ; beaucoup de joueurs l'ont vécu comme obligatoire [20].
  - **La difficulté réglée sur la méta** : la victoire dépend alors des achats, pas du talent [98].
  - **La persistance efface le défi** avec le temps. Josh Bycer dit avoir fini *Hades* en environ quatre runs, grâce à son savoir et aux améliorations [100].
- **Dans la Tournée.** C'est ce que demande le joueur. Elle doit vivre dans la poche : des charges de bonus, de la patience, des tickets, de l'information (§4.2).

### 1.2 Les options horizontales

- **Définition.** Un déblocage qui élargit le choix sans augmenter la puissance brute. Ce qu'on débloque n'est pas meilleur que ce qu'on avait : c'est autre chose.
- **Exemples.**
  - Les 15 jeux de cartes de *Balatro*, dont un seul ouvert au départ [41].
  - Les personnages de *Slay the Spire*, et leurs cartes débloquées par paliers de score [38][39].
  - Les escouades d'*Into the Breach* [79] et les clans de *Monster Train* [48].
  - Les survivants, compétences et objets de *Risk of Rain 2*, ouverts par des défis [65].
- **Effet sur le plaisir.** De la nouveauté, des styles de jeu différents. Le défi de base reste intact.
- **Risques.**
  - **La dilution** : trop d'objets moyens noient les bons. Paul Morse (Hopoo Games) ajoutait ses objets avec soin pour ne pas diluer le tirage [66].
  - Elle ne répond pas seule à « aller plus loin » : on n'est pas plus fort.
- **Dans la Tournée.** Les quartiers, les reliques, les permis (MA7).

### 1.3 La connaissance

- **Définition.** Ce que le joueur apprend : les règles, les pièges, les synergies. Rien n'est écrit dans la sauvegarde, sauf parfois un journal.
- **Exemples.**
  - *Slay the Spire* ne débloque que des cartes, des reliques et des personnages. Son taux de victoire moyen est de 9 % en Ascension 0 : c'est le savoir qui fait gagner [37].
  - Le journal de *Spelunky 2* raconte et répertorie [76].
  - L'Encirclopédie de *Peglin* suit les classes, le bestiaire et l'historique des runs, sans aucun bonus de jeu [53].
  - Les énigmes de *Desktop Dungeons: Rewind* enseignent des concepts avancés sans enjeu [87].
- **Effet sur le plaisir.** La fierté la plus durable : la victoire appartient au joueur, pas à sa sauvegarde.
- **Risques.** Elle est invisible. Un joueur bloqué ne voit pas qu'il progresse. Scott LaGrasta préfère une boucle d'apprentissage un peu affaiblie par les déblocages à un joueur qui abandonne [101].
- **Dans la Tournée.** La frise de la défaite, le carnet (MA10), les stages (MA11).

### 1.4 Les raccourcis

- **Définition.** Commencer une run plus loin que le début.
- **Exemples.**
  - Les tunnels de *Spelunky 2* se paient en argent et en objets de la run : 62 000 $ de dons en tout [77].
  - Les ascenseurs d'*Enter the Gungeon* coûtent des crédits et des objets de run. Un marchand compense le butin sauté par des armes [72].
  - L'Architecte de *Rogue Legacy* fige un château déjà visité contre une part de l'or [21].
- **Effet sur le plaisir.** On s'entraîne sur la fin sans refaire le début. La session raccourcit.
- **Risques.** Sauter le butin du début rend la run plus faible. Un raccourci trop généreux vide la run complète de son intérêt.
- **Dans la Tournée.** Une session courte sur téléphone (MA12).

### 1.5 Les paliers de défi

- **Définition.** Des difficultés cumulables, qu'on ouvre en gagnant et qu'on choisit. C'est une méta qui rend le jeu plus dur.
- **Exemples.**
  - Le Pacte de châtiment de *Hades*, mesuré en Chaleur [3].
  - Les 20 niveaux d'Ascension de *Slay the Spire* [38].
  - Les 8 mises de *Balatro*, par jeu de cartes [42].
  - Les 25 rangs de Covenant de *Monster Train* [48], les 20 niveaux de Cruciball de *Peglin* [53], les 20 étages de *Luck be a Landlord* [55].
  - Les 5 cellules de boss de *Dead Cells* [30], les Fardeaux de *Rogue Legacy 2* [25].
- **Effet sur le plaisir.**
  - Le joueur fort choisit où il souffre.
  - Le concepteur règle un taux de victoire par groupe de joueurs. Anthony Giovannetti le fait pour *Slay the Spire* [36].
  - L'échelle sert de liste d'objectifs. LocalThunk a conçu les mises de *Balatro* ainsi [40].
- **Risques.**
  - Un saut trop brutal entre deux paliers.
  - Un palier qui ne rapporte rien.
  - Des stratégies viables de moins en moins nombreuses.
- **Dans la Tournée.** Les panneaux d'affluence (§5.15). Ici, ils sont couplés à la puissance (MA13, MA14).

### 1.6 Le récit

- **Définition.** La mort fait avancer une histoire.
- **Exemples.**
  - Dans *Hades*, le récit réagit à chaque run, pour que le temps passé ne semble jamais perdu [102].
  - Le camp de *Loop Hero* est le seul élément stable entre deux expéditions [92].
- **Effet sur le plaisir.** On a hâte de rentrer, même après une défaite.
- **Risques.**
  - Un coût d'écriture élevé, multiplié par six langues ici.
  - L'histoire s'épuise.
- **Dans la Tournée.** La Gazette (MA15), les Habitués (MA16).

### 1.7 La collection

- **Définition.** Une liste visible de choses trouvées ou réussies, souvent avec des paliers qui ouvrent du contenu.
- **Exemples.**
  - Dans *Balatro*, découvrir 20, 50, 75 puis 100 éléments ouvre les jeux 2 à 5 [41].
  - Dans *Vampire Survivors*, remplir 60, 70, 80, 90 puis 100 cases de la collection ouvre les rangs du bannissement [60].
  - *The Binding of Isaac* compte 641 secrets, chacun lié à un succès [69].
- **Effet sur le plaisir.** Des objectifs courts entre deux runs : « cette fois, je tente celui-là ».
- **Risques.** L'effet « liste de courses ». Ou pire : un objectif qui pousse à mal jouer.
- **Dans la Tournée.** Les Plaques (MA17).

### 1.8 Le cosmétique

- **Définition.** Une récompense sans effet sur le jeu.
- **Exemples.**
  - Les cadres de maîtrise sur les cartes de *Monster Train* [48].
  - La couleur des portraits dans *Brotato*. Son créateur récompense ainsi le défi, sans rien changer aux règles [63].
  - La Boutique d'étoiles de *Bouchon !*.
- **Effet sur le plaisir.** On montre une prouesse. L'équilibrage n'en souffre pas.
- **Risques.** Elle ne suffit pas à qui veut aller plus loin.
- **Dans la Tournée.** Les prouesses ouvrent des cosmétiques de la Boutique (§5.16, et MA18).

---

## 2. Jeu par jeu

Le rythme dit en combien de runs, ou d'heures, on obtient l'essentiel. Peu de studios le publient. J'écris « non trouvé » quand aucune page ne le donne.

| Jeu | Ce qui persiste | Monnaie | Rythme | Parade contre la banalisation | Ce qu'en disent les auteurs | Lien |
|---|---|---|---|---|---|---|
| ***Hades*** | Le Miroir : 24 talents, un actif par paire [5]. Des souvenirs qui montent en rang à l'usage [6]. Des armes et leurs aspects. Le mode Dieu [1]. | Ténèbres pour le Miroir, clés pour les armes et les lots de talents [5]. | 46,6 % des joueurs Steam ont réussi une évasion [8]. Les lots du Miroir : 65 clés d'après le wiki (calcul), 60 d'après Inverse [5][7]. | Le Pacte s'ouvre après la première victoire. La Chaleur mesure la difficulté et porte les primes [3][9]. | Greg Kasavin (directeur créatif) : « every run should count » [2]. Il préfère rendre le joueur plus résistant que l'ennemi plus faible [1]. | [gamedaily.biz](https://www.gamedaily.biz/escaping-the-underworld-supergiants-greg-kasavin-on-the-development-and-success-of-hades/) [2] |
| ***Hades II*** | 25 Arcanes sur une grille 5×5 [11]. Des souvenirs. Le Serment de l'Invisible [13]. | Cendres pour les cartes ; Psyché pour l'Emprise, qui limite les cartes actives [11]. | 34,0 % des joueurs Steam ont atteint 30 d'Emprise [16]. | L'Emprise part de 10. Un guide la plafonne à 30, pour 56 de coût total [12] : on active au plus 54 % (calcul). La Peur exigée a été relevée en 1.0 [15]. | Supergiant veut que la collecte de ressources ne devienne pas frustrante. Des données anonymes guident l'équilibrage [14]. | [api.steampowered.com](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1145350&count=1&maxlength=0&enddate=1715620413&feeds=steam_community_announcements&format=json) [14] |
| ***Rogue Legacy*** | Le manoir : vie, mana, classes. Un héritier parmi trois à chaque mort [18][21]. | L'or. Charon prend celui qui reste au début de chaque run [18]. | 15 à 20 heures en moyenne pour finir, selon Teddy Lee [19]. 22,6 % des joueurs Steam ont battu le dernier boss [22]. | On ne peut pas épargner. Chaque achat renchérit un peu toutes les autres compétences [18]. | Teddy Lee (cofondateur) : la permanence dilue l'esprit du genre, mais rend la mort amusante [18]. Le grind n'était pas voulu obligatoire ; beaucoup l'ont vécu ainsi [20]. | [media.gdcvault.com](https://media.gdcvault.com/GDC2014/Presentations/Lee_Teddy_Rogue_Legacy_Design.pdf) [18] |
| ***Rogue Legacy 2*** | Des héritages, la maîtrise de classe, des améliorations du château [27]. | L'or. Les traits gênants rapportent un bonus d'or [24]. | 3 à 40 heures selon le joueur, d'après Teddy Lee [20]. 22,3 % des joueurs Steam ont activé les règles maison [26]. | Chaque Fil du destin exige un poids de Fardeaux, jusqu'à 35. Le surplus rapporte de l'or, plafonné à +25 % [25]. | Lee : les règles maison servent ceux que la difficulté repoussait, succès gardés [23]. Le studio a jugé une version « un peu trop facile » et l'a durcie [24]. | [gamerant.com](https://gamerant.com/rogue-legacy-2-difficulty-house-rules-achievements/) [23] |
| ***Dead Cells*** | Les achats au Collectionneur, les runes qui ouvrent des chemins, la forge, le mode personnalisé [32][31]. | Les cellules, perdues à la mort, dépensées entre deux biomes [32]. | 40,4 % des joueurs Steam ont battu la Main du Roi [34]. La forge coûte 13 500 cellules (calcul) [31]. | Cinq cellules de boss. Chacune retire du soin, et relève la forge et le niveau des objets [30]. Les Aspects empêchent de gagner la suivante [33]. | Sébastien Bénard (game designer) : chaque run compte [28]. Tricher en faveur du joueur a rendu le jeu plus exigeant, sans abandons rageurs [29]. | [deadcells.wiki.gg](https://deadcells.wiki.gg/wiki/Boss_Stem_Cells) [30] |
| ***Slay the Spire*** | Cinq paliers de cartes et de reliques par personnage. Les personnages. L'Ascension, par personnage [38][39]. | Le score de fin de run, même perdue [39]. | 20 victoires par personnage pour ouvrir l'A20 (calcul) [38]. Taux de victoire : 9 % en A0, 3 % en A20 [37]. | Les déblocages sont des cartes et des reliques ; aucune page lue ne décrit de bonus de puissance. 20 niveaux cumulatifs [38]. | Anthony Giovannetti (cofondateur) : l'Ascension sert débutants et vétérans ; il règle le taux de victoire de chaque groupe [36]. | [maintainersanonymous.com](https://maintainersanonymous.com/games/) [36] |
| ***Balatro*** | 15 jeux, 8 mises par jeu, 45 jokers sur 150 et 16 bons à débloquer, une collection [41][42][43]. | Aucune : des conditions à remplir [41]. | 11 victoires au moins pour les 15 jeux ; 120 pour la mise Or avec chacun (calcul) [41][42]. 71,4 % des joueurs Steam ont gagné une run [45]. | Des mises cumulatives. Des déblocages horizontaux. Une run à graine imposée ne débloque rien [44]. | LocalThunk (développeur seul) : les mises, inspirées de l'Ascension, ajoutent du défi et une liste d'objectifs [40]. | [localthunk.com](https://localthunk.com/blog/balatro-timeline-3aarh) [40] |
| ***Vampire Survivors*** | 27 bonus permanents (PowerUps) et des déblocages par succès [59][60]. | L'or. Des succès en rapportent [60]. | Tout acheter au maximum coûte 42,97 millions d'or [59]. En runs : non trouvé. | Remboursement presque intégral. Les bonus au maximum se désactivent. Le contenu est équilibré sur les statistiques de base [59][61]. | poncle, patch 0.6.1 : ne pas se sentir obligé de farmer ; le contenu futur reste équilibré sur la base [61]. | [api.steampowered.com](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1794680&count=3&maxlength=0&enddate=1653600000&feeds=steam_community_announcements) [61] |
| ***Risk of Rain 2*** | Des défis ouvrent survivants, compétences, objets et artefacts [65]. | Les pièces lunaires. Leur taux de chute est divisé par deux à chaque pièce tombée [65]. | 52,2 % des joueurs Steam ont vu la fin principale [67]. | Les déblocages sont des options. Les artefacts se choisissent. Eclipse a 8 niveaux, récompensés par une icône [65]. | Paul Morse (cofondateur), sur *Risk of Rain Returns* : on gagne dès l'installation ; les déblocages tardifs sont de la complexité, pas de la puissance [66]. | [gamedeveloper.com](https://gamedeveloper.com/design/risk-of-rain-interview) [66] |
| ***The Binding of Isaac*** | 641 secrets : objets, personnages, chapitres. Des marques de complétion [69]. | Aucune, sauf une machine à dons persistante [69]. | 3,6 % des joueurs Steam ont le succès Dead God [70]. | Du contenu plus dur s'ouvre au fil des victoires [68]. | Edmund McMillen (co-créateur) : pas de niveaux de difficulté, mais du contenu de plus en plus dur ; garder un mystère à la *Zelda* [68]. | [gamedeveloper.com](https://www.gamedeveloper.com/business/postmortem-mcmillen-and-himsl-s-i-the-binding-of-isaac-i-) [68] |
| ***Enter the Gungeon*** | Des crédits, les PNJ de la Brèche, des ascenseurs, des objets ajoutés au tirage [71][72][73]. | Les crédits, gagnés sur les boss, doublés sans dégât [71]. | Boutiques et ascenseurs : 1 874 crédits, soit 110 à 312 runs jusqu'à l'étage 4 (calcul) [71][72]. | Un raccourci coûte des crédits et des objets de run, et rapporte moins. Un objet débloqué jamais vu sort dix fois plus [72][73]. | Dave Crooks (cofondateur) : équilibrer la punition, la progression méta et l'arc d'une run ; il admet que *Gungeon* s'y prend mal [74]. | [gamerevolution.com](https://www.gamerevolution.com/originals/463743-enter-the-gungeon-developer-what-makes-good-roguelike-interview) [74] |
| ***Spelunky 2*** | Des tunnels de raccourci, un camp, un journal [76]. | Aucune : des dons d'argent et d'objets de la run [77]. | Non trouvé. | Les objets se perdent à la mort [76]. Aucune page lue ne décrit de bonus permanent. | Derek Yu (créateur), notes de tiers sur sa conférence : *Spelunky 2* est plus « soft » que le premier [75]. | [howtomarketagame.com](https://howtomarketagame.com/2021/07/22/gdc-2021-one-more-run-the-making-of-spelunky-2-with-derek-yu/) [75] |
| ***Monster Train*** | Cinq clans de 10 niveaux qui ouvrent des cartes. 25 rangs de Covenant. Des cadres de maîtrise [48]. | L'expérience de clan, même en défaite (guide) [49]. | 25 victoires au moins pour le rang 25 (calcul) [49]. 20,5 % des joueurs Steam ont gagné au rang 10 [50]. | Des rangs cumulés. Pas d'expérience sous mutateurs. La cible d'équilibrage monte avec les joueurs [47]. | Mark Cooke (PDG de Shiny Shoe) : en solo, débloquer prend du temps ; en multijoueur, tout est ouvert par équité [46]. | [digitallydownloaded.net](https://www.digitallydownloaded.net/2020/02/developer-q-a-monster-train-a-deckbuilding-roguelike-with-a-hellish-theme.html) [46] |
| ***Into the Breach*** | On renvoie un pilote dans la chronologie suivante, avec son expérience. Des escouades et des pilotes se débloquent [78]. | Des pièces de succès, qui achètent des escouades [83]. | Non trouvé. | Un seul pilote voyage [78]. Un pilote dont le robot est détruit perd ses bonus [82]. | Matthew Davis (co-designer) : des escouades à débloquer pour varier l'approche [79]. Justin Ma : comprendre pourquoi on a échoué [80]. | [en.wikipedia.org](https://en.wikipedia.org/wiki/Into_the_Breach) [78] |
| ***Desktop Dungeons*** | Un royaume de bâtiments, qui ouvre classes, races et préparations. Un casier à places limitées [88][85]. | L'or des donjons. Les préparations se paient run par run [84]. | Non trouvé. Une quête dure environ 10 minutes [90]. | Des défis interdisent les préparations. Un plafond d'or. Les défis ne rapportent plus d'or [84][86]. | Rodain Joubert (créateur) : les préparations réduisent frustration et grind, sans ôter le défi à qui le veut [84]. | [qcfdesign.com](https://www.qcfdesign.com/?p=462) [84] |
| ***Loop Hero*** | Le camp, ses bâtiments, des cartes, des classes [91]. | Les ressources : 100 % gardées au feu de camp, 60 % ailleurs, 30 % à la mort [91][93]. | Non trouvé. | La boucle qu'on bâtit fixe à la fois la difficulté et les récompenses [92]. | Aleksandr Goreslavets (Four Quarters) : l'équilibre est confié au joueur ; le camp est le seul élément stable [92]. | [en.wikipedia.org](https://en.wikipedia.org/wiki/Loop_Hero) [91] |
| ***Cult of the Lamb*** | Les bâtiments du culte, des améliorations d'armes et de vie, des doctrines [97][94]. | Dévotion, Foi, ressources. On garde 75 % à la mort [97]. | Non trouvé. | L'arme de départ est tirée au sort. Les ennemis sont réglés sur le niveau d'arme attendu [96]. | Julian Wilton (directeur créatif) : devenir plus fort par son culte est l'idée du jeu [94]. Jay Armstrong : chaque moitié nourrit l'autre [95]. | [gamerant.com](https://gamerant.com/cult-of-the-lamb-interview-massive-monster-inspirations-pandemic-design/) [94] |
| ***Peglin*** | Trois classes ouvertes par des prouesses. 20 niveaux de Cruciball. Une encyclopédie sans bonus [53]. | Aucune [53]. | 20 victoires pour le niveau 20 (calcul) [53]. 25,8 % des joueurs Steam ont fini le niveau 5 [54]. | Des niveaux cumulés. Un peu plus de butin à chaque niveau, pour aider le haut de l'échelle [52]. | Dylan Gedig (devlog) : le Cruciball sert à trouver sa difficulté idéale [51]. | [gedig.itch.io](https://gedig.itch.io/peglin/devlog/383097/the-first-cruciball-levels-are-here-v0720) [51] |
| ***Luck be a Landlord*** | 20 étages. Les essences, ouvertes par 7 victoires ou une victoire à l'étage 6 [55][57]. | Aucune. | 33,1 % des joueurs Steam ont gagné à l'étage 7 [58]. | La difficulté a été déplacée dans les étages. L'équilibre a été testé à l'étage 15 [56][57]. | Dan DiIorio (développeur seul) : les essences ont donné à beaucoup l'impression d'un jeu « trop facile » [57]. | [api.steampowered.com](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1404850&count=100&enddate=1639400000&feeds=steam_community_announcements) [57] |
| ***Brotato*** | Personnages, objets et armes, ouverts par des défis. Danger 0 à 5, puis Cauchemar. Bannir 8 objets par run [62]. | Aucune [64]. | 15 victoires au moins pour le Cauchemar (calcul) [62][64]. | Danger 3, 4 et 5 : +12 %, +26 % et +40 % de dégâts et de vie ennemis [62]. Aucune page lue ne décrit de bonus permanent. | Thomas Gervraud (créateur) : on débloque tout sans jouer au maximum ; le défi se récompense par la couleur des portraits [63]. | [news.xbox.com](https://news.xbox.com/fr-fr/2024/02/09/entretien-exclusif-avec-thomas-gervraud-brotato-le-jeu-qui-a-de-la-patate/) [63] |

**Ce que disent ces chiffres.**
- **Les roguelites se gagnent peu.** Le taux de victoire moyen de *Slay the Spire* est de 9 % en Ascension 0 [37]. Moins d'un joueur Steam sur deux a réussi une évasion de *Hades* [8]. La cible de deux runs sur trois est donc généreuse. Elle convient à un puzzle prouvé gagnable, pas à un jeu d'adresse.
- **Les rythmes publiés sont courts.** Il faut au moins 11 victoires pour tous les jeux de *Balatro*, 15 pour le Cauchemar de *Brotato*, 20 pour l'A20 d'un personnage de *Slay the Spire*, 25 pour le dernier Covenant (calcul). Ce sont des victoires, pas des runs.
- **Le contre-exemple** : 110 à 312 runs pour tout acheter dans *Enter the Gungeon* (calcul). Son cofondateur juge lui-même que le jeu adoucit mal la mort [74].

---

## 3. Ce qui marche, et les pièges

### 3.1 Les principes qui marchent

**P1. Chaque run doit compter, même perdue.**
- Kasavin résume ainsi la philosophie de *Hades* : le joueur ne doit jamais sentir qu'il a perdu son temps [2] (R).
- *Rogue Legacy* place ses achats après la mort, pour qu'on ait « quelque chose à attendre ». C'est d'après ses auteurs ce qui donne l'envie de refaire un essai [18] (R).
- Dans *Slay the Spire*, le score d'une run perdue compte pour les déblocages [39]. Dans *Monster Train*, l'expérience de clan aussi [49].
- *Pour la Tournée* : une run perdue au 5ᵉ niveau doit laisser une trace (MA1, MA5).

**P2. Équilibrer sur la base, pas sur la méta.**
- poncle promet, dans une note de patch, que le contenu futur de *Vampire Survivors* restera équilibré sur les statistiques de base. Il ajoute qu'on ne doit pas se sentir obligé de farmer [61] (R).
- Bycer : une méta réussie est la cerise sur un gâteau déjà bon. Elle échoue quand la difficulté se règle sur les achats, ce qui force le grind [98] (R).
- *Pour la Tournée* : la Tournée nue reste la référence de la preuve et de la mesure (MA19).

**P3. Plafonner l'équipement sous le total, pour forcer un choix.**
- *Hades* n'active qu'un talent par paire du Miroir [5], et un seul souvenir à la fois [6].
- *Hades II* limite les cartes actives par l'Emprise [11]. Au plafond, on n'active qu'environ la moitié du coût total (calcul, d'après un guide) [12].
- *Desktop Dungeons* fait payer ses préparations run par run [84] (R), et certains bâtiments en offrent plus qu'il n'y a d'emplacements [88].
- *Pour la Tournée* : peu d'anneaux, beaucoup de clés (MA3).

**P4. Faire monter la puissance et le défi ensemble.**
- La Chaleur de *Hades* est devenue une mesure de la difficulté, au centre de la fin de partie. Les primes y sont liées [3] (R).
- Chaque cellule de boss de *Dead Cells* durcit le jeu, et relève en même temps la forge et le niveau des objets [30] (R).
- Shiny Shoe a déplacé sa cible d'équilibrage vers les hauts rangs de Covenant, une fois les joueurs montés [47].
- Giovannetti règle le taux de victoire de chaque palier d'Ascension séparément [36] (R).
- *Pour la Tournée* : les plus fortes clés s'ouvrent en gagnant avec des panneaux (MA13, MA14).

**P5. Séparer l'aide et le défi. Rendre l'aide facultative.**
- Le mode Dieu de *Hades* donne 20 % de résistance, puis 2 % de plus à chaque mort, jusqu'à 80 %. Il s'active et se coupe à tout moment [1] (R).
- Les règles maison de *Rogue Legacy 2* gardent les succès actifs, pour qu'on s'en serve sans honte [23] (R).
- *Vampire Survivors* rembourse presque tout, et désactive un bonus une fois au maximum [59].
- *Dead Cells* : les nouvelles options sont facultatives et ne changent pas la difficulté de référence [33].
- *Pour la Tournée* : tout se décroche, et le record distingue la Tournée nue de la Tournée équipée (MA19).

**P6. Un déblocage doit changer la façon de jouer, pas ajouter un chiffre.**
- Bycer : un bonus chiffré, comme de la vie en plus, ne change rien à la répétition des runs. Un bon déblocage ajoute une option ou change le jeu [99] (R).
- Morse : les déblocages tardifs de *Risk of Rain Returns* sont des mécaniques plus complexes, pas de la puissance brute [66] (R).
- *Pour la Tournée* : réviser un bonus change son usage (MA4) ; un voyant change ce qu'on regarde (MA5).

**P7. Emporter une seule pièce crée un lien sans empiler.**
- *Into the Breach* renvoie un seul pilote dans la chronologie suivante, avec son expérience [78] (R).
- Un pilote dont le robot est détruit meurt et perd ses bonus [82].
- *Pour la Tournée* : c'est l'idée M1-10 de Gemini (§5.2).

**P8. Faire payer la méta sur la run, et graduer la perte.**
- *Loop Hero* garde tout au feu de camp, 60 % ailleurs, 30 % à la mort [91] (R)[93]. On décide quand s'arrêter.
- Les raccourcis d'*Enter the Gungeon* se paient en crédits et en objets de la run [72] (R).
- *Pour la Tournée* : la Navette compense ce qu'elle saute, et rapporte moins (MA12).

**P9. Une échelle de défi sert aussi de liste d'objectifs.**
- LocalThunk a conçu les mises de *Balatro* à la manière de l'Ascension, pour ajouter du défi et une liste à cocher [40].
- *Pour la Tournée* : la grille permis × affluence (MA13).

**P10. Étaler l'arrivée des systèmes.**
- Supergiant a repoussé des déblocages pour qu'on s'habitue d'abord au Pacte [4].
- *Rogue Legacy* présente ses fonctions au fil des morts [18].
- *Pour la Tournée* : un échelon par run au début, puis plus espacés (MA1).

### 3.2 Les pièges

**X1. Le grind vécu comme obligatoire.** Teddy Lee voulait *Rogue Legacy* gagnable sans grind ; beaucoup de joueurs l'ont vécu comme obligatoire [20] (R). Bycer range ce cas parmi les échecs : toute la progression utile est dans la méta [98] (R).

**X2. La difficulté qui suit le joueur.** Quand les ennemis montent avec le joueur, celui-ci ne sent plus qu'il grandit. Dans *Oblivion*, les bandits finissent en armure de haut niveau [103] (R).
- *Dans Bouchon !*, c'est un piège interne : le générateur recale la difficulté quand on change ses paramètres (§4.3, fait 1). Un gain qui passerait par eux disparaîtrait.

**X3. La persistance efface le défi avec le temps.** Bycer : sans assez de variété entre les runs, les systèmes persistants finissent par l'emporter sur le défi [100] (R).

**X4. La boutique qui pousse à tout répartir.** Dans la première boutique de *Rogue Legacy*, seul le prix de la compétence achetée montait. Comme Charon prend l'or à chaque run, le meilleur choix était de tout monter à égalité. Les auteurs ont ajouté une petite hausse sur toutes les autres compétences. Ils disent avoir choisi une mauvaise solution parce qu'elle coûtait moins cher [18] (R).

**X5. La dilution du tirage.** Trop d'objets moyens noient les bons. Morse ajoutait les siens avec soin pour éviter cela [66] (R).

**X6. L'aide qui gagne à la place du joueur.**
- Les essences de *Luck be a Landlord* ont donné à beaucoup l'impression d'un jeu « trop facile ». DiIorio a rééquilibré en testant à l'étage 15 [57] (R).
- Cellar Door a jugé une version de *Rogue Legacy 2* un peu trop facile, et l'a durcie [24].

**X7. Le farm du début.** Gagner la monnaie sur les niveaux faciles, en boucle. *Risk of Rain 2* divise le taux de chute des pièces lunaires par deux à chaque pièce [65]. Un raccourci d'*Enter the Gungeon* rapporte moins de crédits [71].

**X8. Le hub trop cher.** Le royaume de *Desktop Dungeons* a coûté à QCF un dessin à états multiples : 91 drapeaux et 189 calques [89].

### 3.3 Quatre faits propres à *Bouchon !*

Ils viennent de `plan.md` et de `faisabilite.md`. Ils pèsent sur toutes les idées du §4.
1. **Le générateur recale.** Une place ouverte de moins avant la génération ne change presque rien à la difficulté : −0,06 en Difficile (§4.3). La puissance doit donc agir **après** la génération.
2. **Une place pèse énormément.** +1 place ouverte fait passer l'anticipateur de 0,59 à 0,81 par niveau en Difficile (§4.3). Le plan mesure l'effet sur une run : de 4 % à 48 % de runs gagnées, sur 10 niveaux à 2 échecs permis en Difficile (§4.3). Sur une Tournée à p = 0,74, une place de plus partout donnerait 98 % (calcul, en supposant +0,20 par niveau comme de 0,59 à 0,81). **Une place permanente est le piège de référence.**
3. **Les bots ne jouent pas les bonus.** On mesure un bonus par une borne haute : on ouvre une place sur le niveau où il servirait (§7.4).
4. **Pour Guillaume, les chiffres des bots sont des bornes basses.** Il rejoue un niveau en connaissant son piège (§4.3).

---

## 4. Des idées pour la Tournée

### 4.1 La question à trancher d'abord

**Les deux runs sur trois, pour quel joueur ?**
- (a) **Pour le joueur équipé au plafond. Nu, il gagne environ 4 runs sur 10.**
- (b) Pour le joueur nu. Équipé, il dépasse 85 %, et les panneaux doivent reprendre le surplus.
- (c) Pour un joueur à mi-parcours : la moitié des runs nu, trois sur quatre au plafond.

*Pourquoi (a).*
- La demande dit « aller plus loin » grâce aux gains. Il faut donc un écart visible entre nu et équipé.
- 4 runs sur 10 au départ reste un taux généreux pour un roguelite : *Slay the Spire* est à 9 % en A0 [37].
- C'est compatible avec l'étape 1 du plan, qui vise 40 à 60 % pour l'anticipateur nu (§7.3).
- Avec (b), la puissance déborde tout de suite. C'est le piège X3.

*Les chiffres* (calcul, 3 points de patience) :

| p par niveau | Réussite de run | Commentaire |
|---|---|---|
| 0,71 | 41 % | La Tournée nue, avec (a) |
| 0,74 | 50 % | La cible actuelle de l'étape 1 |
| 0,80 | 68 % | Deux runs sur trois |

Il faut donc une méta qui ajoute **25 à 30 points de réussite au plafond**, pas plus. C'est la règle de MA19.

*Attention.* Pour Guillaume, ce sont des bornes basses (§3.3, fait 4). Son savoir monte en même temps que sa méta. Il dépassera sans doute deux runs sur trois. Les panneaux, couplés à la puissance, prennent alors le relais (MA13, MA14).

### 4.2 Le cadre commun à toutes les idées

**Ce que la demande renverse dans le plan.**
- **§1**, « Ce qui est décidé » : « La méta-progression élargit le choix. Elle ne rend pas le joueur plus fort. » Cette phrase tombe.
- **§5.16** : « Rien ne rend le joueur plus fort de façon permanente. » Elle devient : « la puissance permanente vit dans la poche, elle est plafonnée et mesurée ».
- **§3.3**, la ligne « méta horizontale » du tableau des piliers.
- **§7.6, l'étape 4** passe de M à L. Je propose de la couper en deux : 4a (compteur, trousseau, galons) et 4b (permis, plan de la ville, récit).
- **Restent vrais** :
  - la Tournée du jour reste sans méta : même graine, même départ pour tous (§3.5, §7.7) ;
  - les étoiles de la campagne n'achètent rien pour la Tournée (§4.4) ;
  - la promesse « prouvé gagnable sans rien » (§4.2).

**Trois règles pour la puissance.**
1. **Elle vit dans la poche, après la génération** (famille b). Jamais un paramètre du générateur : il la recalerait (§3.3, fait 1), et le joueur ne la verrait pas (X2).
2. **Jamais une place ouverte pour toute la run, ni pour toujours.** Une place ouverte se donne pour un niveau, ou se paie très cher (§3.3, fait 2).
3. **Chaque gain a un prix, en points de réussite de run.** La somme de ce qu'on peut porter à la fois est plafonnée (MA19).

**Le vocabulaire nouveau.**
- **Le dépôt** : l'écran de méta, à côté de l'accueil de la Tournée.
- **Les kilomètres** : l'expérience du joueur. Ils ne se dépensent pas.
- **Les échelons** : les paliers de kilomètres.
- **Le trousseau, les anneaux, les clés** : l'équipement d'avant la run.
- **Les galons** : les victoires avec des panneaux.

### 4.3 L'ossature : le rythme

#### MA1 — Le Compteur kilométrique

- **Description.** Chaque Tournée ajoute des kilomètres au compteur du joueur, qu'elle soit gagnée ou perdue. Un niveau gagné vaut 1 km dans le premier quartier, 2 km dans le deuxième, 3 km dans le troisième ; la victoire ajoute 4 km. Les kilomètres ne se dépensent pas : ils franchissent des **échelons**, et chaque échelon ouvre quelque chose. Il n'y a donc pas de boutique de méta à optimiser.
- **Pourquoi c'est ludique.**
  - Chaque run compte (P1) [2] (R)[18] (R).
  - Le score de *Slay the Spire* et l'expérience de *Monster Train* comptent même en défaite [39][49].
  - Pas de boutique : on évite le piège de la boutique qu'on remplit à égalité (X4) [18] (R).
- **Le rythme** (calcul). Une Tournée gagnée vaut 19 km. Selon le niveau du joueur, une Tournée rapporte 11 km en moyenne à p = 0,71, et 15 km à p = 0,80. L'essentiel, environ 150 km, arrive donc en 10 à 13 runs, soit 3 à 4 heures. Le dernier échelon, vers 300 km, arrive en 20 à 27 runs, soit 7 à 9 heures. On est entre *Balatro* et *Monster Train* (§2).
- **Dans le plan.** Étape 4a. Le premier échelon tombe dès le premier quartier franchi (3 km), même si la run est perdue ensuite.
- **Solveur, générateur, garantie.** Rien. Le compteur est hors niveau. Un drapeau et un entier dans l'état de méta (brique B13).
- **Contre le farm** (X7). Les niveaux du premier quartier rapportent le moins. Un abandon volontaire avant le niveau 3 ne rapporte rien.
- **Taille** : S. **Risque** : un échelon trop lointain décourage. Parade : un échelon par run au début (P10).

#### MA2 — Les Promotions

- **Description.** À chaque échelon, le dépôt propose deux promotions. On en prend une. L'autre revient à l'échelon suivant, face à une nouvelle. À la fin, tout est acquis ; seul l'ordre change.
- **Pourquoi c'est ludique.**
  - On choisit l'outil qui manque **maintenant**, sans regret durable.
  - Supergiant étale l'arrivée des systèmes pour ne pas noyer le joueur (P10) [4].
  - Le choix parmi plusieurs donne du contrôle, comme la carte parmi trois du §5.8.
- **Dans le plan.** Étape 4a, sur l'écran du dépôt.
- **Solveur, générateur, garantie.** Rien.
- **Taille** : S. **Risque** : une promotion toujours prise en premier. On le voit dans les compteurs locaux de l'étape 1.

### 4.4 La puissance verticale

#### MA3 — Le Trousseau

- **Description.** Avant chaque Tournée, on accroche des clés à un trousseau. Il a 2 anneaux au départ, et 6 au plus. Chaque clé est un avantage pour toute la run, rangé dans la poche :
  - **Clé de service** : une charge d'Annuler de plus au départ ;
  - **Clé du cadenas** : une charge de + Place de plus au départ ;
  - **Clé du guichet** : chaque article du kiosque coûte un ticket de moins ;
  - **Clé du carrefour** : une relance des cartes ou des rues, une fois par run ;
  - **Clé de réserve** : un 4ᵉ point de patience. Elle prend 2 anneaux.

  On décroche et on raccroche gratuitement entre deux runs.
- **Pourquoi c'est ludique.**
  - Une préparation bornée devient une décision (P3). *Desktop Dungeons* fait payer ses préparations run par run [84] (R) ; *Hades* n'équipe qu'un souvenir à la fois [6].
  - Le décrochage libre évite le mauvais choix définitif, comme le remboursement de *Vampire Survivors* [59].
  - On compose son trousseau en fonction de l'heure de pointe annoncée (§5.9) et des panneaux posés.
- **Ce qui n'est pas copié.** Un budget d'équipement est un principe commun (*Hades II*, *Desktop Dungeons*). Ici, deux choses changent la structure :
  - des anneaux se prêtent contre des panneaux, pour une run (MA14) ;
  - chaque clé a un prix mesuré en points de réussite (MA19).
- **Les chiffres** (calcul, p = 0,74, 3 points) :
  - la Clé de réserve fait passer la run de 50 % à 69 %. C'est la clé la plus lourde, d'où ses 2 anneaux ;
  - deux charges de + Place bien placées, soit deux niveaux portés à 0,90 : 60 %. C'est une borne haute.
- **Dans le plan.** Étape 4a. Elle grossit la réserve de run du §5.4 sans la remplacer.
- **Solveur, générateur, garantie.** Famille (b) : chaque niveau reste prouvé sans rien ; la clé est en plus. L'indice et la frise restent justes, car l'état après un bonus est représentable (§5.4). Mesure : borne haute par ouverture d'une place (§3.3, fait 3).
- **Taille** : M (écran, sauvegarde, réserve). **Risque** : une clé que tout le monde prend. Parade : son prix en anneaux, et la mesure.

#### MA4 — Les Révisions

- **Description.** Chaque bonus peut être révisé deux fois, au garage du dépôt. Une révision change ce que fait le bonus, pas son nombre. Exemples :
  - **Annuler révisé** remonte jusqu'à 3 coups pour une seule charge ;
  - **+ Place révisée** reste ouverte au début du niveau suivant ;
  - **Aimant révisé** fait aussi monter les groupes de 2 ou 3 ;
  - **Grue révisée** peut soulever un véhicule de garage.

  Les révisions s'appliquent à la réserve de la Tournée, pas à la campagne. Elles s'ouvrent par échelon (MA1) ou par stage (MA11).
- **Pourquoi c'est ludique.**
  - Un déblocage doit changer la façon de jouer (P6) [99] (R).
  - Les aspects des armes de *Hades* changent l'arme, et se montent avec une monnaie rare [17]. La forge de *Dead Cells* améliore la qualité des objets [31].
  - Un bonus plus fort se dépense plus volontiers. C'est la cible de l'étape 2 : au moins 2 bonus par run (§7.4).
- **Dans le plan.** Étape 4a. Elle touche l'interface des bonus (brique B5).
- **Solveur, générateur, garantie.** Famille (b), si l'état après usage est représentable.
  - Annuler sur 3 coups : oui, c'est l'historique.
  - + Place prolongée : oui, c'est une place ouverte après la génération. Mais elle pèse lourd (§3.3, fait 2) : pas au-delà du niveau suivant.
  - Aimant sur les groupes : oui, il suffit d'un véhicule avec assez de sièges libres.
  - Grue sur un garage : à vérifier. C'est déjà une question ouverte de la 1.0 (`docs/v1.0.md`, §2.3).
- **Taille** : M. **Risque** : + Place révisée trop forte. On la mesure comme une place de plus sur deux niveaux.

#### MA5 — Les Voyants

- **Description.** Le tableau de bord de la Tournée a des voyants éteints. Deux défaites de la même cause allument le voyant qui la combat :
  - « siège perdu » allume le **voyant Siège**. Pendant l'aperçu au doigt, il clignote si ce coup rend un véhicule impossible à remplir ;
  - « places pleines » allume la **jauge de Marge** : les places libres, et la ligne du par ;
  - « aucun coup possible » allume le **voyant Impasse**, qui prévient un coup avant ;
  - une barrière allume le **Compte-départs** : combien de départs il reste avant qu'elle s'ouvre.

  Un voyant s'accroche au trousseau et prend un anneau (MA3).
- **Pourquoi c'est ludique.**
  - Chaque défaite rapporte l'outil contre ce qui l'a causée (P1). Le mode Dieu de *Hades* aide un peu plus à chaque mort [1] (R) ; ici, l'aide vise la cause.
  - Justin Ma veut qu'on comprenne pourquoi on a échoué [80]. Bénard aussi [35].
  - Dans un jeu à information parfaite, l'information est gratuite, mais pas l'attention. Le voyant vend de l'attention, pas un pouvoir.
- **Dans le plan.** Étape 4a, ou l'étape 6 avec les techniques nommées. Il remplace en partie l'indice retiré de la Tournée (§5.3).
- **Solveur, générateur, garantie.** Aucune règle ne change : la garantie est intacte. Le voyant Siège et le voyant Impasse jouent un coup en avance dans le modèle, avec les tests existants (siège perdu, `is_stuck`). La jauge lit l'occupation et le par, déjà calculés. Aucune recherche : le coût reste petit. Les bots lisent déjà tout : on ne mesure que sur Guillaume.
- **Son prix.** Pour les bots, un voyant vaut 0 point : ils lisent déjà tout. La règle des 30 points (MA19) ne le borne donc pas. Ce qui le borne, c'est l'anneau qu'il prend à une clé mesurée.
- **Taille** : S à M. **Risque** : rendre facile ce qui l'était déjà. Parade : l'anneau qu'il coûte, et le record nu (MA19).

#### MA6 — Le Coup de main des collègues

- **Description.** Après une Tournée perdue, la suivante part avec un bonus de plus, offert par les collègues du dépôt. Après deux défaites d'affilée, deux bonus ; trois au plus. Une victoire remet le compteur à zéro. L'aide se coupe dans les réglages, et le record le note.
- **Pourquoi c'est ludique.**
  - Elle casse les séries de défaites sans gonfler les séries de victoires.
  - Le mode Dieu de *Hades* grandit à chaque mort et se coupe à tout moment [1] (R). Ici, l'aide est temporaire.
- **Les chiffres** (calcul). Un joueur qui gagne 45 % de ses runs nu, avec +5 points par bonus offert, gagne en moyenne 49 % à l'équilibre. L'effet moyen est faible. Ce qui change, c'est la fin des longues séries.
- **Dans le plan.** Étape 4a.
- **Solveur, générateur, garantie.** Famille (b). Rien.
- **Taille** : S. **Risque** : perdre exprès pour recharger. Parade : seule une Tournée allée jusqu'au niveau 3 compte comme défaite.

### 4.5 Les options horizontales

#### MA7 — Les Permis

- **Description.** On choisit un permis avant la Tournée. Chacun change la règle de la run et ses récompenses, jamais la preuve des niveaux.
  - **Permis Taxi** : les rues ont plus de voitures ; chaque départ en cascade rapporte un ticket.
  - **Permis Poids lourd** : plus de bus ; la relique Gros porteurs au départ ; une charge d'Annuler de moins.
  - **Permis Navette** : une couleur en groupes partout ; l'Aimant au départ.
  - **Permis Dépanneuse** : la Grue au départ, pas de + Place.
  - **Permis de nuit** : une place pariée d'office sur chaque niveau, jusqu'au par ; tickets doublés.

  Le premier permis est donné ; les autres s'ouvrent par échelons ou par plaques (MA17).
- **Pourquoi c'est ludique.**
  - *Balatro* a 15 jeux de cartes ; un seul est ouvert au départ [41].
  - Matthew Davis voulait des escouades à débloquer pour varier l'approche d'*Into the Breach* [79].
  - Les personnages de *Brotato* ont des règles de départ très typées [63].
  - Chaque permis fait briller d'autres clés du trousseau.
- **Dans le plan.** C'est le profil de départ de G16, que le plan repoussait (§5.16). Étape 4b.
- **Solveur, générateur, garantie.** Les genres de rue sont de la famille (a) ; le permis de nuit est une morsure (a′), jamais sous le par ; les bonus de départ sont de la famille (b).
- **Taille** : M. **Risque** : un permis dominant. On simule chacun avec les bots.

#### MA8 — Le Plan de la ville

- **Description.** Le dépôt s'ouvre sur un plan de la ville. Chaque quartier débloqué y apparaît. Traverser un quartier dans une Tournée gagnée l'allume. De nouveaux quartiers arrivent par échelons : le Port (des garages en file), la Zone piétonne (des grilles étroites, peu de bus), la Gare routière (le banc), l'Hôpital (deux barrières).
- **Pourquoi c'est ludique.**
  - Le royaume de *Desktop Dungeons* grandit avec l'or des donjons [88] ; ses donjons tutoriels font grandir la ville [89].
  - Le camp de *Loop Hero* est le seul élément stable entre deux expéditions [92].
  - On voit le chemin fait.
- **Dans le plan.** Étape 4b. Les quartiers du §5.12 entrent au plan un par un.
- **Solveur, générateur, garantie.** Famille (a) : un quartier est un jeu de paramètres. On relit le niveau livré, car un garage peut disparaître en silence (B2).
- **Taille** : M (un écran vectoriel). **Risque** : le hub trop cher (X8). Parade : trois états par quartier (gris, ouvert, allumé).

#### MA9 — Le Sens interdit

- **Description.** À partir d'un échelon, on peut poser un sens interdit sur 1, puis 2, puis 3 reliques ou quartiers. Ils ne sortent plus du tirage. On les retire quand on veut, entre deux runs.
- **Pourquoi c'est ludique.**
  - C'est du contrôle sur le hasard d'entrée, donc une puissance verticale qui ne touche aucun niveau.
  - *Vampire Survivors* scelle des objets avant la run, depuis sa collection [59][60]. *Brotato* permet de bannir 8 objets par run, après une victoire en Danger 3 [62].
  - C'est l'antidote à la dilution (X5) quand le catalogue grandit.
- **Dans le plan.** Le sac du §5.8 saute déjà les reliques possédées, dans un ordre fixe. Le sens interdit utilise le même mécanisme. Étape 4a.
- **Solveur, générateur, garantie.** Rien.
- **Taille** : S. **Risque** : bannir tout ce qui est difficile. Parade : 3 au plus.

### 4.6 La connaissance

#### MA10 — Le Carnet de bord

- **Description.** Le carnet garde une page pour chaque relique, chaque quartier, chaque règle d'heure de pointe et chaque cause de défaite rencontrés. Chaque page tient ses chiffres : « Gros porteurs : prise 7 fois, 5 Tournées gagnées ». Après une défaite, la page de la cause s'ouvre à côté de la frise.
- **Pourquoi c'est ludique.**
  - Le journal de *Spelunky 2* porte le savoir [76] ; l'encyclopédie de *Peglin* suit tout sans donner de bonus [53].
  - Le savoir est la vraie progression d'un puzzle (§5.16). Le carnet le rend visible (§1.3).
- **Dans le plan.** C'est le carnet de l'étape 6 (C22, G19), avancé à l'étape 4.
- **Solveur, générateur, garantie.** Rien. Des compteurs dans l'état de méta.
- **Taille** : S à M (les textes, en six langues). **Risque** : faible.

#### MA11 — Les Stages

- **Description.** Un stage est une suite de 3 petits niveaux bâtis autour d'une technique : garder une place pour le bus de tête, vider une couleur avant la barrière, remplir un véhicule au siège près. Réussir un stage sans bonus rapporte une récompense durable : une révision (MA4) ou un voyant (MA5).
- **Pourquoi c'est ludique.**
  - Les énigmes de *Desktop Dungeons: Rewind* enseignent des concepts avancés sans enjeu [87].
  - Ce qu'on a appris devient un outil. Le savoir et la puissance avancent ensemble.
- **Dans le plan.** C'est l'auto-école de l'étape 6 (C23, G21), avec une récompense de méta. Étape 6.
- **Solveur, générateur, garantie.** Famille (a) : des niveaux générés sous contrainte. Le critère est celui de l'étape 6 : le glouton échoue au moins une fois sur deux, l'anticipateur gagne au moins 70 % du temps.
- **Taille** : M. **Risque** : un ton scolaire. Parade : facultatif, et court.

### 4.7 Les raccourcis

#### MA12 — La Navette express

- **Description.** Après trois heures de pointe atteintes, la Navette fait partir la Tournée du deuxième quartier : 5 niveaux, environ 10 minutes. Elle donne un kit fixe pour compenser le quartier sauté : une relique parmi deux et 6 tickets. Elle rapporte la moitié des kilomètres et aucun galon. Second usage : rejouer pour s'entraîner l'heure de pointe de la dernière Tournée, sans enjeu.
- **Pourquoi c'est ludique.**
  - Les raccourcis d'*Enter the Gungeon* compensent le butin sauté par des armes offertes [72] (R) (P8).
  - Les tunnels de *Spelunky 2* se paient sur la run [77].
  - Sur téléphone, une Tournée de 10 minutes tient dans une pause plus courte.
- **Dans le plan.** Étape 4b. Elle répond au risque de durée du §8.
- **Solveur, générateur, garantie.** Famille (a) : les paramètres suivent la profondeur, comme d'habitude.
- **Taille** : S. **Risque** : vider la Tournée complète. Parade : moitié des kilomètres, ni galon ni record.

### 4.8 Les paliers de défi, couplés à la puissance

#### MA13 — Les Galons

- **Description.** La première victoire à chaque affluence, avec chaque permis, coud un galon et paie une prime de kilomètres, une seule fois. Les deux derniers anneaux et la Clé de réserve ne s'ouvrent que par des galons, à l'affluence 4 puis 8. Le dépôt affiche la grille des permis et des affluences.
- **Pourquoi c'est ludique.**
  - La plus forte puissance se gagne en gagnant des runs plus dures, et sert surtout là (P4).
  - *Hades* paie une prime à la première victoire avec chaque arme, et lie ses primes au Pacte [3] (R)[9].
  - Chaque cellule de boss de *Dead Cells* relève la forge et le niveau des objets [30] (R).
  - Une grille à remplir est une liste d'objectifs (P9) [40].
- **Dans le plan.** Étape 4a, sur les panneaux du §5.15.
- **Solveur, générateur, garantie.** Les panneaux restent ceux du §5.15 : familles (a) et (a′). Rien de neuf.
- **Taille** : S. **Risque** : un mur si les galons sont trop rares. Parade : un premier galon dès l'affluence 1.

#### MA14 — L'Anneau de risque

- **Description.** Pour une seule Tournée, chaque panneau d'affluence posé prête un anneau de plus au trousseau, deux au plus. On durcit la run, et on s'équipe mieux pour elle. Le galon compte l'affluence, pas les anneaux.
- **Pourquoi c'est ludique.**
  - On compose sa run : quelle douleur contre quel outil.
  - Dans *Rogue Legacy 2*, le surplus de Fardeaux rapporte de l'or, plafonné à +25 % [25].
  - *Peglin* donne un peu plus de butin à chaque niveau de Cruciball, pour aider le haut de l'échelle [52].
- **Les chiffres.** Le plan vise 5 à 20 points de réussite retirés par panneau (§7.6). Une clé en rend 5 à 19 (MA3, calcul). Le bilan net se mesure : panneau et anneau ensemble doivent retirer au moins 2 points, sinon la paire est « gratuite ».
- **Dans le plan.** Étape 4a. Les 32 combinaisons de panneaux déjà prévues (§5.15) se simulent avec les clés les plus probables.
- **Solveur, générateur, garantie.** Familles (a), (a′) et (b). Rien de neuf.
- **Taille** : S. **Risque** : des paires sans coût. Les bots les repèrent.

### 4.9 Le récit

#### MA15 — La Gazette du soir

- **Description.** Au bilan, une manchette résume la Tournée : « Bouchon monstre à la Gare : trois bus coincés derrière une barrière », ou « Le dépôt salue un sans-faute à l'heure de pointe ». Les manchettes s'archivent dans une revue de presse. Une manchette rare tombe pour une prouesse.
- **Pourquoi c'est ludique.**
  - Dans *Hades*, le récit réagit à chaque run, pour que le temps passé ne semble jamais perdu [102].
  - Patrick Klepek montre que la mort y fait progresser par le récit autant que par les améliorations [10].
  - Ici, le récit sort des données de la run : il coûte peu.
- **Dans le plan.** Étape 4b, sur l'écran de bilan (§3.4).
- **Solveur, générateur, garantie.** Rien. Les faits viennent de l'historique des coups et de la cause de défaite.
- **Taille** : S à M (30 à 60 modèles, en six langues). **Risque** : la répétition.

#### MA16 — Les Habitués

- **Description.** Quelques voyageurs nommés reviennent d'une Tournée à l'autre : la chorale (un groupe de 3), Mme Berthier et son caniche, le livreur pressé. Les transporter fait avancer leur petite histoire, d'une ligne par Tournée. Une histoire finie ouvre un cosmétique et une clé liée au personnage : la chorale ouvre une clé des groupes.
- **Pourquoi c'est ludique.**
  - Les relations de *Hades* avancent run après run [102].
  - Dans *Cult of the Lamb*, devenir plus fort par son culte est l'idée du jeu [94] ; chaque moitié nourrit l'autre [95].
- **Dans le plan.** Plus tard, après l'étape 6.
- **Solveur, générateur, garantie.** Rien : un habitué est un voyageur marqué dans la file.
- **Taille** : L (écriture et traduction). **Risque** : le ton, et le coût.

### 4.10 La collection et le cosmétique

#### MA17 — Les Plaques

- **Description.** Chaque prouesse de Tournée donne une plaque minéralogique, accrochée au mur du dépôt : « huit niveaux au par », « gagné sans bonus », « heure de pointe à 4 places ». À 10 plaques, un anneau s'ouvre ; à 20, un permis. Les autres plaques ouvrent des cosmétiques de la Boutique.
- **Pourquoi c'est ludique.**
  - Dans *Balatro*, découvrir des éléments ouvre des jeux [41]. Dans *Vampire Survivors*, remplir la collection ouvre le bannissement [60].
  - Une plaque est un objectif court, choisi par le joueur.
- **Dans le plan.** Les prouesses (`Feat`) du §4.4. Étape 4b.
- **Solveur, générateur, garantie.** Rien.
- **Taille** : S. **Risque** : une prouesse qui pousse à mal jouer. Parade : seulement des prouesses de bon jeu.

#### MA18 — Les Livrées de la Tournée

- **Description.** Des cosmétiques propres à la Tournée : un klaxon par permis, une livrée de bus par galon d'or, un thème de parking par quartier allumé. Ils vont dans la Boutique existante, mais ne s'achètent pas : ils se gagnent.
- **Pourquoi c'est ludique.**
  - La couleur des portraits de *Brotato* récompense le défi sans toucher aux règles [63]. Les cadres de maîtrise de *Monster Train* aussi [48].
  - Montrer qu'on a gagné à l'affluence 8 a un prix que l'argent n'achète pas.
- **Dans le plan.** Étape 4b. Sans étoile : la Boutique reste inchangée (§4.4).
- **Solveur, générateur, garantie.** Rien.
- **Taille** : S. **Risque** : aucun.

### 4.11 La règle qui tient le reste

#### MA19 — La règle des 30 points, et la Tournée nue

- **Description.**
  - Chaque gain vertical a un prix : les points de réussite de run qu'il ajoute à l'anticipateur, en borne haute. Exemple : la Clé de réserve vaut +19 points à p = 0,74 (calcul).
  - La somme de ce qu'on peut porter à la fois (6 anneaux, révisions comprises) est plafonnée à **25 à 30 points**.
  - Les voyants (MA5) valent 0 point pour les bots. Ils sont bornés par les anneaux, pas par les points.
  - Tout se décroche. Le record distingue la **Tournée nue**, sans méta, de la Tournée équipée.
  - La Tournée du jour est toujours nue.
- **Pourquoi c'est ludique.**
  - Le contenu de *Vampire Survivors* reste équilibré sur la base [61] (R) ; ses bonus se désactivent [59] (P2, P5).
  - Les Aspects de *Dead Cells* empêchent de gagner une cellule de boss [33] : une aide ne compte pas pour le défi.
  - Bycer : une difficulté réglée sur la méta force le grind [98] (R).
  - Le record nu donne au joueur fort une façon de prouver son talent.
- **Dans le plan.** Étape 4a. La mesure utilise `genruns` et la fonction légère de l'étape 2 (B10).
- **Solveur, générateur, garantie.** Rien. La garantie reste celle du §4.2. La mesure est une borne haute (§3.3, fait 3).
- **Taille** : S. **Risque** : les bots ne jouent pas les bonus. Parade : la borne haute, puis la mesure sur Guillaume.

### 4.12 L'assemblage recommandé

**L'idée en une phrase.** Les kilomètres ouvrent des clés ; le trousseau en porte peu ; les galons ouvrent les plus fortes ; la Tournée nue reste la référence.

**Le noyau** (étape 4a) : MA1, MA2, MA3, MA4, MA5, MA9, MA13, MA14, MA19.
**Ensuite** (étape 4b) : MA7, MA8, MA12, MA15, MA17, MA18.
**Plus tard** : MA6 si les séries de défaites découragent ; MA10 et MA11 avec l'étape 6 ; MA16 en dernier.

**Une suite d'échelons possible** (les kilomètres sont à régler) :

| Échelon | km | Runs environ (calcul) | Ce qui s'ouvre |
|---|---|---|---|
| 1 | 3 | 1 | Le trousseau, 2 anneaux, la Clé de service |
| 2 | 15 | 2 | Promotion : Clé du guichet ou Clé du carrefour |
| 3 | 30 | 3 | Le 3ᵉ anneau ; les voyants peuvent s'allumer |
| 4 | 50 | 4–5 | Promotion : Annuler révisé ou Clé du cadenas |
| 5 | 75 | 6–7 | Le sens interdit (1) ; les panneaux et les galons |
| 6 | 105 | 8–9 | Le 4ᵉ anneau ; promotion : Aimant révisé ou + Place révisée |
| 7 | 140 | 10–12 | Le 2ᵉ permis |
| 8 | 180 | 13–15 | Sens interdit (2) ; promotion de révision |
| 9 | 230 | 17–19 | Le 3ᵉ permis |
| 10 | 300 | 21–25 | Sens interdit (3) ; le dernier permis |
| Galon d'affluence 4 | — | — | Le 5ᵉ anneau |
| Galon d'affluence 8 | — | — | Le 6ᵉ anneau, la Clé de réserve |

**La réussite attendue** (calcul, anticipateur, bornes basses pour Guillaume) :
- runs 1 à 3 : la Tournée nue, environ 41 % ;
- runs 4 à 12 : 3 à 4 anneaux, environ +15 à +20 points, soit 55 à 60 % ;
- au-delà : 6 anneaux et révisions, plafonnés à +25 à +30 points, soit environ 67 %. Au-delà de ce point, les panneaux et l'anneau de risque prennent le relais.

### 4.13 Le récapitulatif

| Idée | Type | Famille | Taille | Risque principal | Étape |
|---|---|---|---|---|---|
| MA1 Compteur kilométrique | Ossature | hors niveau | S | échelon trop loin | 4a |
| MA2 Promotions | Ossature | hors niveau | S | choix évident | 4a |
| MA3 Trousseau | Verticale | (b) | M | clé dominante | 4a |
| MA4 Révisions | Verticale | (b), Grue à vérifier | M | + Place révisée trop forte | 4a |
| MA5 Voyants | Verticale, connaissance | aucune règle changée | S–M | trop d'aide | 4a |
| MA6 Coup de main des collègues | Verticale | (b) | S | perdre exprès | plus tard |
| MA7 Permis | Horizontale | (a), (a′), (b) | M | permis dominant | 4b |
| MA8 Plan de la ville | Horizontale, collection | (a) | M | hub trop cher | 4b |
| MA9 Sens interdit | Verticale (hasard) | hors niveau | S | bannir le difficile | 4a |
| MA10 Carnet de bord | Connaissance | hors niveau | S–M | faible | 4b ou 6 |
| MA11 Stages | Connaissance, verticale | (a) | M | ton scolaire | 6 |
| MA12 Navette express | Raccourci | (a) | S | vider la Tournée complète | 4b |
| MA13 Galons | Défi | (a), (a′) | S | mur | 4a |
| MA14 Anneau de risque | Défi, verticale | (a), (a′), (b) | S | paires gratuites | 4a |
| MA15 Gazette du soir | Récit | hors niveau | S–M | répétition | 4b |
| MA16 Habitués | Récit | hors niveau | L | coût d'écriture | plus tard |
| MA17 Plaques | Collection | hors niveau | S | mal jouer pour cocher | 4b |
| MA18 Livrées | Cosmétique | hors niveau | S | aucun | 4b |
| MA19 Règle des 30 points | Garde-fou | hors niveau | S | mesure en borne haute | 4a |

---

## 5. La comparaison avec Gemini

Gemini a fait de son côté une recherche sur le même sujet : `gemini/m1_meta_meilleurs_roguelites.md`. Je l'ai lue après ma propre recherche. Mes agents de recherche ne l'ont pas vue.

### 5.1 La méthode

- **Les liens.** Le fichier cite 49 liens distincts. Tous sont des redirections `vertexaisearch.cloud.google.com/grounding-api-redirect/…`. Ce format est opaque : on ne voit pas la page visée. Il expire avec le temps.
  - Le 30/11/2026, 48 redirections menaient encore à une page. Une était déjà morte (404) : le lien « Shacknews » de la ligne *Hades II*.
  - Je les ai résolues avec `curl`, puis un agent a ouvert chaque page d'arrivée.
- **Le test.** Un lien qui répond ne prouve rien. Le seul test est : la page soutient-elle la phrase à laquelle le lien est attaché ? Les 49 liens portent 85 couples (phrase, lien).
- **Les erreurs que j'écris « fausses »**, je les ai relues moi-même : l'article de Kotaku, le PDF de la conférence de *Rogue Legacy*, la page *Dead Cells* sur les cellules de boss, la page d'Inverse sur le Miroir, le guide GameBrief sur *Risk of Rain 2*, le wiki de *Vampire Survivors*, la page Xbox Wire sur *Rogue Legacy 2*, la page Wikipédia de *Loop Hero*.

**Le bilan des 85 couples :**

| Verdict | Couples | Part |
|---|---|---|
| Correct : la page soutient la phrase | 7 | 8 % |
| Partiel : une partie seulement est soutenue | 17 | 20 % |
| Faible : forum, site de guides, ou pas l'auteur | 6 | 7 % |
| Muet : la page parle du sujet, mais pas de ce point | 27 | 32 % |
| Mauvaise page : autre jeu, ou libellé trompeur | 7 | 8 % |
| Mort ou illisible : 404, accès refusé, vidéo non transcrite | 21 | 25 % |

- **Les paroles d'auteurs** : 21 couples. Un seul est correct : Teddy Lee, dans le PDF de sa conférence GDC [18]. Les intentions prêtées à Luca Galante, Hopoo, Edmund McMillen, Mark Cooke, Daniel Mullins, Dan DiIorio, Dylan Gedig, LocalThunk et Mega Crit ne figurent pas sur les pages citées.
- **Le rythme** : 20 lignes sur 21 sont marquées `[estimation]`, sans source. La 21ᵉ (*Hades*) cite deux pages qui ne donnent pas ses chiffres.
- **Ce que veut dire « faux ».** Le problème principal n'est pas le lien mort. C'est la page qui ne dit pas ce qu'on lui fait dire.

### 5.2 Ce que Gemini apporte et que je n'avais pas

1. **Les deux faces d'une amélioration** (M1-2). Une clé aurait deux faces, qu'on bascule avant la run. Le principe vient du Miroir de *Hades* : un seul talent actif par paire [5], rouge ou vert [7]. C'est une bonne greffe sur le Trousseau (MA3). Taille S.
2. **La Prolongation** (M1-14). Après la victoire du niveau 8 : encaisser, ou continuer deux niveaux pour une prime. C'est le sens le plus littéral d'« aller plus loin ». L'appui sur *Loop Hero* est juste sur le mécanisme : on décide quand s'arrêter [91]. Famille (a). Taille S–M. Risque : la durée de session.
3. **La Boîte à gants** (M1-10). Garder une relique pour la seule run suivante. Le principe d'*Into the Breach* est juste [78], mais la page que cite Gemini ne le montre pas. Je la reprends telle quelle, sous son nom, plutôt que d'en faire une idée à moi.
4. **Le Bulletin météo** (M1-8). Révéler dès l'accueil l'ordre des trois quartiers. C'est de l'information sur la suite de la run, donc entre les niveaux. Mes voyants (MA5) agissent dans le niveau : les deux se complètent. Taille S.
5. **Le choix à 4 cartes** (M1-9). Une puissance par le choix. Taille S. Risque : la lisibilité en portrait.
6. **La Patine des reliques** (M1-11). Une relique portée assez souvent monte au rang II. Les souvenirs de *Hades* montent ainsi à l'usage [6]. Taille S.
7. ***Inscryption* et *Kaycee's Mod***, hors de la liste demandée. Je ne les ai pas vérifiés.

**Ce qui converge.** Nous sommes arrivés séparément aux mêmes familles d'idées :

| Gemini | Moi | Différence |
|---|---|---|
| M1-1 Capacité du dépôt | MA3 Trousseau | Les deux sont des budgets d'équipement. Le mien ajoute l'anneau prêté par un panneau (MA14) et le prix mesuré (MA19). Celui de Gemini reprend presque tel quel la grille plafonnée de *Hades II* et les faces du Miroir. |
| M1-6 Relances, M1-7 Étagère scellée | Clé du carrefour (MA3), MA9 Sens interdit | Les mêmes leviers sur le hasard d'entrée. |
| M1-12 Primes, M1-19 Collection | MA17 Plaques | La même collection à paliers. |
| M1-13 Sceaux d'affluence | MA13 Galons | La puissance forte derrière le défi. |
| M1-16 Badges | MA7 Permis | Des profils de départ ; les miens partent des véhicules. |
| M1-17 Banc d'essai | MA12 Navette express | Un raccourci qui rapporte moins. |
| M1-18 Dépôt municipal | MA8 Plan de la ville | Un hub dessiné ; le mien est la ville elle-même. |

**Ce que Gemini n'a pas.**
- La règle « après la génération » : le générateur recale ce qui passe par ses paramètres.
- La question fermée sur les deux runs sur trois. Gemini affirme « environ 2/3 à l'équilibre » pour les runs 1 à 4, sans calcul.
- Un prix chiffré pour chaque gain, et un plafond mesuré.
- Les voyants, les révisions des bonus, l'aide des collègues.

### 5.3 Ce qui est faux ou non sourcé

| Affirmation de Gemini | Où | Ce que dit la page | Verdict |
|---|---|---|---|
| Subset aurait jeté des systèmes de méta parce que « les bonus passifs écrasaient la précision » de la grille. | §2 (*Into the Breach*), piège 2, M1-3 | L'équipe a coupé environ 60 % du jeu prévu : construction de villes, plusieurs escouades, arbres de recherche, événements. La raison donnée : ça ne marchait pas. Aucun mot sur des bonus ni sur des maths [81] (R). | **Faux** : la cause est inventée. |
| Une place ouverte partout fait bondir l'anticipateur de 4 % à 48 % (lien Kotaku). | Piège 2 | Le chiffre vient de `faisabilite.md`, pas de Kotaku. | **Mal sourcé.** |
| *Rogue Legacy* : « prix des améliorations exponentiel », avec un lien « Wiki ». | §2 | Le lien mène au wiki de *Rogue Legacy 2*. Le PDF de la conférence dit autre chose : chaque achat renchérit un peu toutes les autres compétences, et les auteurs jugent eux-mêmes ce choix mauvais [18] (R). | **Faux**, et mauvais jeu. |
| Charon et *Loop Hero* empêchent le farm. | Piège 4, M1-15 | Charon prend l'or au début de chaque run : il empêche d'épargner, pas de farmer [18] (R). Dans *Loop Hero*, une retraite au feu de camp garde tout [91] (R). | **Faux.** |
| La forge de *Dead Cells* est « verrouillée derrière les cellules de boss ». | Principe 3, M1-13 | Le rang S de la forge ne s'investit qu'à partir de 2 cellules de boss, et chaque cellule relève le plafond [30] (R). La page citée est bloquée. | **Juste en substance**, mais la page citée est bloquée. |
| *Risk of Rain 2* : « zéro stat permanente », des défis « au lieu de rendre plus fort ». | §2 | La page citée, un guide, ne parle pas de statistiques permanentes. Elle dit que débloquer un objet tôt améliore le tirage de toutes les runs suivantes (R). | **Partiel** : « zéro stat » est plausible ; « au lieu de rendre plus fort » est contredit par la page. |
| *Vampire Survivors* permet de « tout rembourser gratuitement et de décocher chaque bonus ». | Principe 2, M1-1 | Le remboursement est presque intégral. Seuls les bonus au maximum se désactivent ; Relance, Passer, Bannir et Sceller jamais [59] (R). | **Inexact.** |
| « Résistance à la mort d'*Hades* », libellé RogueRanker. | M1-4 | Le lien mène à Mobalytics, sur les Arcanes de *Hades II*. | **Mauvaise page.** La bonne : Inverse [7] (R). |
| L'Architecte de *Rogue Legacy 2* sert à « s'entraîner sur le mur final ». | M1-17 | La page citée (GamingBolt) dit seulement qu'il fige le château contre un coût. Xbox Wire ajoute que, le château figé, on peut rejouer le boss pour apprendre ses attaques [27] (R). | **Juste en substance**, mal sourcé. |
| *Hades* : « 5–20+ runs » pour les deux faces, « 15–40+ » pour tout le Miroir. | §2 | Aucune des deux pages ne le dit. Inverse parle d'une douzaine de runs pour les talents verts [7]. | **Non sourcé.** |
| « Elle se divise en huit familles » (Game Developer, Bugnet). | §1 | Aucune des deux pages ne le dit. Bugnet est le blog d'un éditeur d'outil, daté de 2026. | **Non sourcé.** |
| *Hades II* : Emprise de 10 à 30. | §2, principe 1 | Le 30 n'est que sur un site de guides [12]. Le wiki donne le départ à 10 [11]. | **Source faible.** |
| *Brotato* : des sessions de 20 vagues (lien Wikipédia). | §2 | Wikipédia ne le dit pas. La FAQ du studio, si [64]. | **Juste, mais mal sourcé.** |
| Mega Crit : « départ à armes égales à chaque run » (dossier de presse). LocalThunk : « changer les règles de départ plutôt que gonfler des stats » (blog). | §2 | Le dossier de presse est muet. Le blog de LocalThunk parle des mises, inspirées de l'Ascension, pas des jeux de départ [40]. | **Non sourcé.** |

### 5.4 Les liens de Gemini, corrigés

| Destination réelle du lien | Problème | À utiliser à la place |
|---|---|---|
| kotaku.com/…into-the-breach…-1833498295 | La cause prêtée n'y est pas. | Le même lien, mais pour les coupes seulement [81]. |
| rogue-legacy-2.fandom.com/wiki/Charon (pour le premier jeu) | Mauvais jeu ; erreur 402. | Le PDF GDC 2014 [18]. |
| mobalytics.gg/hades-2/tier-lists/arcana-cards (M1-4) | *Hades II*, pas *Hades*. | Inverse [7]. |
| mobalytics.gg/hades-2/wiki/keepsakes (souvenirs de *Hades*) | *Hades II*, pas *Hades*. | Fextralife, *Hades* [6]. |
| reddit.com/r/VampireSurvivors/… (libellé « Wiki ») | Un forum, refusé à l'outil. | vampire.survivors.wiki [59]. |
| rogueranker.com/vampire-survivors-banish-80-weapons/ (libellé « Wiki ») | Un site de guides. | vampire.survivors.wiki, page Unlocks [60]. |
| deadcells.fandom.com/wiki/Runes_and_upgrades | Erreur 402. | deadcells.wiki.gg [30][31]. |
| vampire-survivors.fandom.com/wiki/PowerUps | Erreur 402. | [59]. |
| enterthegungeon.fandom.com/wiki/Shortcuts | Erreur 402. | enterthegungeon.wiki.gg [72]. |
| peglin.fandom.com/wiki/Cruciball | Erreur 402. | peglin.wiki.gg [53]. |
| Shacknews (ligne *Hades II*) | Redirection morte. | Les posts officiels de Supergiant [14][15]. |
| steamcommunity.com/sharedfiles/…3248054272 (la Peur) | Guide retiré, marqué « accès anticipé ». | Fextralife, Serment de l'Invisible [13]. |
| gamebrief.net/…risk-of-rain-2-achievements… | Un guide, qui contredit la phrase. | wiki.gg [65] ; Paul Morse [66]. |
| megacrit.com/press-kits/slay-the-spire/ | Muet. | Giovannetti [36]. |
| medium.com/@VideoGameMaster/vertical-vs-horizontal-progression… | Ne parle pas de roguelites. | Bycer [99]. |
| gamedeveloper.com/design/rogue-lite-life-lessons | Muet sur la méta. | Bycer [98] ; LaGrasta [101]. |
| windowscentral.com/loop-hero-interview | Corps illisible pour l'outil. | Game Rant [92]. |
| eurogamer.net/spelunky-2-shortcuts… ; ign.com/wikis/enter-the-gungeon/The_Tinker | Refusés à l'outil. | Gamertweak [77] ; wiki.gg [72]. |
| youtube.com/watch?v=G9FB5R4wVno (GMTK) | Vidéo non transcrite. | Non remplacé ; déjà signalé au §11.2 du plan. |
| player.gg/…inscryption-kaycees-mod | Fiche muette. | Non remplacé (hors de la liste). |

---

## 6. Les sources

Chaque page ci-dessous a été ouverte et lue pendant cette étude, le 30/11/2026, par moi ou par un de mes agents de recherche. **(R)** : relue par moi. Un « wiki » ne sert que pour des règles. Les notes de patch Steam ont été lues par l'API publique de Steam, qui renvoie leur texte.

### 6.1 Les sources lues

***Hades* et *Hades II***
- [1] Tomas Franzese, interview de Greg Kasavin sur le mode Dieu, Inverse, 2021. 20 % de résistance, +2 % par mort, jusqu'à 80 % ; pas de mode facile classique. https://www.inverse.com/gaming/hades-god-mode-interview (R)
- [2] Sam Desatoff, *Escaping the Underworld*, GameDaily.biz, 14/10/2020. Kasavin : chaque run doit compter ; la progression permanente réduit la frustration. https://www.gamedaily.biz/escaping-the-underworld-supergiants-greg-kasavin-on-the-development-and-success-of-hades/ (R)
- [3] Supergiant Games, *Hades: The Superstar Update Patch Notes*, 2019. Le Pacte au centre de la fin de partie ; la Chaleur devient une mesure de difficulté ; primes. https://www.supergiantgames.com/blog/hades-superstar-update-patch-notes/ (R)
- [4] Supergiant Games, *Hades: The Welcome to Hell Update Patch Notes*, 03/12/2019. Étaler le début de partie ; des déblocages repoussés. https://www.supergiantgames.com/blog/hades-welcome-to-hell-update-patch-notes/
- [5] Mirror of the Night, wiki Fextralife. 24 talents en 12 paires ; coûts. https://hades.wiki.fextralife.com/Mirror+of+the+Night
- [6] Keepsakes, wiki Fextralife. Nectar ; rangs après 25 puis 50 salles. https://hades.wiki.fextralife.com/Keepsakes
- [7] *Hades Mirror of Night: best talents*, Inverse. Deux talents par ligne ; Résistance à la mort ; une douzaine de runs pour les talents verts. https://www.inverse.com/gaming/hades-mirror-of-night-best-talents-build-darkness (R)
- [8] Statistiques de succès de *Hades*, Steam. 46,6 % ont réussi une évasion. https://steamcommunity.com/stats/1145360/achievements
- [9] *Hades Pact of Punishment*, RPG Site (guide). Récompenses regagnées par point de Chaleur, arme par arme. https://rpgsite.net/feature/10287-hades-pact-of-punishment-heat-modifiers-and-how-to-maximize-your-rewards
- [10] Patrick Klepek, *How Hades made a genre known for being impossibly hard accessible*, Vice, 05/10/2020. La mort fait progresser, par les améliorations et par le récit. https://www.vice.com/en/article/how-hades-made-a-genre-known-for-being-impossibly-hard-accessible
- [11] Arcana Cards, wiki Fextralife *Hades II*. Grille 5×5, Cendres, Emprise de départ à 10. https://hades2.wiki.fextralife.com/Arcana+Cards
- [12] *Hades 2 Arcana*, RogueRanker (guide). Plafond de 30, coût total de 56. https://rogueranker.com/hades-2-arcana/
- [13] Oath of the Unseen, wiki Fextralife *Hades II*. Vœux, Peur, Testaments. https://hades2.wiki.fextralife.com/Oath+of+the+Unseen
- [14] Supergiant Games, *Early Access Update & First Patch Plan*, 13/05/2024. La collecte ne doit pas devenir frustrante ; données anonymes. https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1145350&count=1&maxlength=0&enddate=1715620413&feeds=steam_community_announcements&format=json
- [15] Supergiant Games, *v1.0 Launch Update – Patch Notes*, 25/09/2025. Peur requise relevée. https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1145350&count=1&maxlength=0&enddate=1758816369&feeds=steam_community_announcements&format=json
- [16] Statistiques de succès de *Hades II*, Steam. 34,0 % ont atteint 30 d'Emprise. https://steamcommunity.com/stats/1145350/achievements
- [17] Infernal Arms, wiki Fextralife *Hades*. Six armes, quatre aspects chacune, montés au Sang de Titan. https://hades.wiki.fextralife.com/Infernal+Arms

***Rogue Legacy* 1 et 2**
- [18] Teddy et Kenny Lee, *Rogue Legacy Design Postmortem: Budget Development*, GDC 2014, diapositives et notes. La permanence pour rendre la mort amusante ; Charon prend l'or au début de chaque run ; la boucle « RPG après la mort » ; la hausse universelle des prix, « une mauvaise solution » moins chère. https://media.gdcvault.com/GDC2014/Presentations/Lee_Teddy_Rogue_Legacy_Design.pdf (R)
- [19] *Interview with Teddy Lee*, Analog Addiction, 07/08/2013. 15 à 20 heures en moyenne ; un roguelike plus accessible. https://www.analogaddiction.org/2013/08/07/interview-with-teddy-lee-co-founder-cellar-door-games
- [20] Lucas White, *Rogue Legacy 2 Teddy and Kenny Lee Interview*, Siliconera, 25/07/2020. Le grind vécu comme obligatoire ; progression permanente contre latérale ; 3 à 40 heures. https://www.siliconera.com/rogue-legacy-2-interview/ (R)
- [21] *Rogue Legacy*, Wikipédia (anglais). Héritiers, Charon, Architecte. https://en.wikipedia.org/wiki/Rogue_Legacy
- [22] Statistiques de succès de *Rogue Legacy*, Steam. https://steamcommunity.com/stats/241600/achievements
- [23] Joshua Duckworth, *Rogue Legacy 2 Rewards Players for Checking Out the House Rules*, Game Rant, 16/04/2022. Teddy Lee sur les règles maison et les succès. https://gamerant.com/rogue-legacy-2-difficulty-house-rules-achievements/ (R)
- [24] Cellar Door Games, *Patch v0.3.2 – The Big Balance Patch*, 04/03/2021. Une version « un peu trop facile » ; paliers de Charon ; bonus d'or des traits. https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1253920&count=1&maxlength=0&enddate=1614898268&feeds=steam_community_announcements&format=json
- [25] *Rogue Legacy 2 Complete Guide*, Ludo.guide (guide), 2026. Poids des Fardeaux par Fil, plafond de 35, bonus d'or plafonné. https://www.ludo.guide/guide/rogue-legacy-2
- [26] Statistiques de succès de *Rogue Legacy 2*, Steam. https://steamcommunity.com/stats/1253920/achievements
- [27] *Rogue Legacy 2 tips and tricks*, Xbox Wire, 29/04/2022. Améliorations d'or, maîtrise de classe, Architecte. https://news.xbox.com/en-us/2022/04/29/rogue-legacy-2-tips-and-tricks/ (R)

***Dead Cells***
- [28] Sébastien Bénard, *Dead Cells: What the F*n!?*, GDC 2019, diapositives. Trois piliers, dont la progression ; chaque run compte. https://media.gdcvault.com/gdc2019/presentations/Benard-Sebastian-DeepCells.pdf
- [29] Page de la session, GDC Vault. Tricher en faveur du joueur a rendu le jeu plus exigeant. https://www.gdcvault.com/play/1025788/-Dead-Cells-What-the
- [30] Boss Stem Cells, wiki.gg. Cinq niveaux ; ce que chacun retire et relève. https://deadcells.wiki.gg/wiki/Boss_Stem_Cells (R)
- [31] Legendary Forge, wiki.gg. Rangs et coûts. https://deadcells.wiki.gg/wiki/Legendary_Forge
- [32] Cells, The Collector et Upgrades, wiki.gg. Cellules perdues à la mort ; achats permanents. https://deadcells.wiki.gg/wiki/Cells — https://deadcells.wiki.gg/wiki/The_Collector — https://deadcells.wiki.gg/wiki/Upgrades
- [33] Evil Empire, *"Practice makes Perfect" update in alpha phase*, 03/08/2021. Options facultatives ; les Aspects bloquent les cellules de boss. https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=588650&count=1&maxlength=0&enddate=1628003679&feeds=steam_community_announcements&format=json
- [34] Statistiques de succès de *Dead Cells*, Steam. https://steamcommunity.com/stats/588650/achievements
- [35] *Tuning Dead Cells to appeal to players both fast and slow*, Game Developer, 31/08/2018. Bénard : l'échec doit être compréhensible. https://www.gamedeveloper.com/business/tuning-i-dead-cells-i-to-appeal-to-players-both-fast-and-slow

***Slay the Spire***
- [36] Henry Zhu, *MA 8: Anthony Giovannetti on Mastery and Learning through Games*, Maintainers Anonymous. L'Ascension ; taux de victoire filtrés par niveau. https://maintainersanonymous.com/games/ (R)
- [37] Mega Crit, *The Neowsletter*, 22/05/2026. *Slay the Spire* : 9 % de victoires en A0, 3 % en A20. https://megacrit.com/news/2026-5-22-neowsletter-issue-22/ (R)
- [38] Ascension, wiki.gg. 20 niveaux cumulatifs ; ouverture victoire par victoire. https://slaythespire.wiki.gg/wiki/Ascension
- [39] Score, wiki.gg. Le score de fin de run sert aux déblocages, défaite comprise. https://slaythespire.wiki.gg/wiki/Score

***Balatro***
- [40] LocalThunk, *The Balatro Timeline*, blog. Les mises inspirées de l'Ascension ; une liste à cocher. https://localthunk.com/blog/balatro-timeline-3aarh
- [41] Decks, balatrowiki.org. Conditions des 15 jeux. https://balatrowiki.org/w/Decks
- [42] Stakes, balatrowiki.org. 8 mises cumulatives par jeu. https://balatrowiki.org/w/Stakes
- [43] Jokers et Vouchers, balatrowiki.org. 45 jokers et 16 bons à débloquer. https://balatrowiki.org/w/Jokers — https://balatrowiki.org/w/Vouchers
- [44] LocalThunk, notes de patch (1.0.1f, 01/05/2024). Les runs à graine ne débloquent rien. https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=2379780&count=40&feeds=steam_community_announcements
- [45] Statistiques de succès de *Balatro*, Steam. https://steamcommunity.com/stats/2379780/achievements

***Monster Train***
- [46] *Developer Q&A: Monster Train*, Digitally Downloaded, 13/02/2020. Mark Cooke sur les déblocages en solo et en multijoueur. https://www.digitallydownloaded.net/2020/02/developer-q-a-monster-train-a-deckbuilding-roguelike-with-a-hellish-theme.html
- [47] Shiny Shoe, annonces *Wild Mutations* (07/2020) et suivantes. Cible d'équilibrage vers les hauts rangs ; pas d'expérience sous mutateurs. https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1102190&count=60&feeds=steam_community_announcements
- [48] *Monster Train*, page Steam. 5 clans, 10 niveaux, 25 Covenant, cadres de maîtrise. https://store.steampowered.com/app/1102190/Monster_Train/
- [49] Covenant Ranks et Clans, Neoseeker (guide). Ouverture rang par rang ; expérience en cas de défaite. https://www.neoseeker.com/monster-train/walkthrough/Covenant_Ranks — https://www.neoseeker.com/monster-train/walkthrough/Clans-Hellhorned
- [50] Statistiques de succès de *Monster Train*, Steam. https://steamcommunity.com/stats/1102190/achievements

***Peglin* et *Luck be a Landlord***
- [51] Gedig, *The First Cruciball Levels Are Here! v0.7.20*, devlog itch.io, 2022. Trouver sa difficulté idéale. https://gedig.itch.io/peglin/devlog/383097/the-first-cruciball-levels-are-here-v0720
- [52] Red Nexus Games, notes de *Peglin 1.0* (27/08/2024) et suivantes. Un peu plus de butin par niveau de Cruciball. https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1296610&count=40&feeds=steam_community_announcements
- [53] Cruciball et Encirclepedia, peglin.wiki.gg. 20 niveaux ; encyclopédie sans bonus. https://peglin.wiki.gg/wiki/Cruciball — https://peglin.wiki.gg/wiki/Encirclepedia
- [54] Statistiques de succès de *Peglin*, Steam. https://steamcommunity.com/stats/1296610/achievements
- [55] TrampolineTales, dossier de presse de *Luck be a Landlord*. 20 étages ; Dan DiIorio. https://www.trampolinetales.com/lbal/presskit
- [56] TrampolineTales, notes de patch (Content Patch #5, *Apartment Floors*, 02/04/2021). La difficulté déplacée dans les étages. https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1404850&count=100&enddate=1623800000&feeds=steam_community_announcements
- [57] TrampolineTales, notes de patch (#9 et #10, 2021). Les essences ; « trop facile » ; tests à l'étage 15. https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1404850&count=100&enddate=1639400000&feeds=steam_community_announcements (R)
- [58] Statistiques de succès de *Luck be a Landlord*, Steam. https://steamcommunity.com/stats/1404850/achievements

***Vampire Survivors* et *Brotato***
- [59] PowerUps, vampire.survivors.wiki. Coûts, total, remboursement, désactivation. https://vampire.survivors.wiki/w/PowerUps (R)
- [60] Unlocks, vampire.survivors.wiki. Conditions de déblocage, dont la collection. https://vampire.survivors.wiki/w/Unlocks
- [61] poncle, notes du patch 0.6.1, 23/05/2022. Ne pas se sentir obligé de farmer ; équilibrage sur la base. https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1794680&count=3&maxlength=0&enddate=1653600000&feeds=steam_community_announcements (R)
- [62] Progress et Dangers, wiki Brotato. Déblocages, paliers de Danger, bannissement. https://brotato.wiki.spellsandguns.com/Progress — https://brotato.wiki.spellsandguns.com/Dangers
- [63] Entretien avec Thomas Gervraud, Xbox Wire FR, 09/02/2024. Tout débloquer sans la difficulté maximale. https://news.xbox.com/fr-fr/2024/02/09/entretien-exclusif-avec-thomas-gervraud-brotato-le-jeu-qui-a-de-la-patate/
- [64] Blobfish et Evil Empire, annonces Steam de *Brotato* (FAQ du 13/06/2022 ; 12/05/2026). Déblocages par défis ; 20 vagues ; le Cauchemar. https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1942280&count=200&maxlength=0&feeds=steam_community_announcements

***Risk of Rain 2*, *The Binding of Isaac*, *Enter the Gungeon***
- [65] Challenges, Artifacts, Eclipse et Lunar Coin, riskofrain2.wiki.gg. https://riskofrain2.wiki.gg/wiki/Challenges — https://riskofrain2.wiki.gg/wiki/Artifacts — https://riskofrain2.wiki.gg/wiki/Eclipse — https://riskofrain2.wiki.gg/wiki/Lunar_Coin
- [66] John Harris, *Why Risk of Rain Returns is taking the series back to 2D*, Game Developer, 11/04/2024. Paul Morse sur les déblocages. https://gamedeveloper.com/design/risk-of-rain-interview (R)
- [67] Statistiques de succès de *Risk of Rain 2*, API Steam. https://api.steampowered.com/ISteamUserStats/GetGlobalAchievementPercentagesForApp/v2/?gameid=632360
- [68] Edmund McMillen, *Postmortem: McMillen and Himsl's The Binding of Isaac*, Game Developer, 28/11/2012. Du contenu plus dur au lieu de niveaux de difficulté. https://www.gamedeveloper.com/business/postmortem-mcmillen-and-himsl-s-i-the-binding-of-isaac-i-
- [69] Achievements, Completion Marks et Donation Machine, bindingofisaacrebirth.wiki.gg. https://bindingofisaacrebirth.wiki.gg/wiki/Achievements — https://bindingofisaacrebirth.wiki.gg/wiki/Completion_Marks — https://bindingofisaacrebirth.wiki.gg/wiki/Donation_Machine
- [70] Statistiques de succès de *The Binding of Isaac: Rebirth*, API Steam. https://api.steampowered.com/ISteamUserStats/GetGlobalAchievementPercentagesForApp/v2/?gameid=250900
- [71] Hegemony Credit, enterthegungeon.wiki.gg. Gains et usages. https://enterthegungeon.wiki.gg/wiki/Hegemony_Credit
- [72] Shortcuts, enterthegungeon.wiki.gg. Coûts des ascenseurs ; armes de compensation. https://enterthegungeon.wiki.gg/wiki/Shortcuts (R)
- [73] Unlockables, enterthegungeon.wiki.gg. Poids de tirage ×10. https://enterthegungeon.wiki.gg/wiki/Unlockables
- [74] Hope Corrigan, *Enter The Gungeon Developer on What Makes a Good Roguelike*, GameRevolution, 31/12/2018. Dave Crooks sur la punition et la méta. https://www.gamerevolution.com/originals/463743-enter-the-gungeon-developer-what-makes-good-roguelike-interview (R)

***Spelunky 2* et *Into the Breach***
- [75] *GDC 2021: One More Run, the making of Spelunky 2 with Derek Yu*, howtomarketagame.com, 22/07/2021. Notes de tiers : design « spiky » et « soft ». https://howtomarketagame.com/2021/07/22/gdc-2021-one-more-run-the-making-of-spelunky-2-with-derek-yu/
- [76] *Spelunky 2*, Wikipédia (anglais). Tunnels, perte des objets, journal. https://en.wikipedia.org/wiki/Spelunky_2
- [77] *Spelunky 2 shortcuts*, Gamertweak, 15/09/2020. Prix des tunnels. https://gamertweak.com/spelunky-2-shortcuts-unlock-requirements
- [78] *Into the Breach*, Wikipédia (anglais). Un pilote renvoyé avec son expérience ; déblocages. https://en.wikipedia.org/wiki/Into_the_Breach (R)
- [79] Bryant Francis, *Into the Breach's designers explain how to follow up from a hit game*, Game Developer, 18/04/2018. Davis : des escouades pour varier l'approche. https://gamedeveloper.com/design/-i-into-the-breach-s-i-designers-explain-how-to-follow-up-from-a-hit-game
- [80] Joel Couture, *Road to the IGF: Subset Games' Into the Breach*, Game Developer, 23/02/2018. Ma : comprendre pourquoi on a échoué. https://gamedeveloper.com/game-platforms/road-to-the-igf-subset-games-i-into-the-breach-i-
- [81] Maddy Myers, *The creators of Into the Breach came very close to giving up*, Kotaku, 22/03/2019. Environ 60 % du jeu prévu coupé. https://kotaku.com/the-creators-of-into-the-breach-came-very-close-to-givi-1833498295 (R)
- [82] Alex Wiltshire, *Reimagining failure in strategy game design in Into the Breach*, Game Developer, 28/02/2018. Un pilote mort perd ses bonus. https://www.gamedeveloper.com/design/reimagining-failure-in-strategy-game-design-in-i-into-the-breach-i-
- [83] *Into the Breach: Achievements*, Gamepressure. Les succès rapportent des pièces, qui achètent des escouades. https://www.gamepressure.com/into-the-breach/achievements/zbaa72

***Desktop Dungeons***
- [84] Nandrew (Rodain Joubert), *Be prepared!*, blog QCF Design, 28/04/2011. Préparations contre la frustration et le grind ; défis sans préparation. https://www.qcfdesign.com/?p=462 (R)
- [85] Nandrew, *The Desktop Dungeons Adventuring Locker*, blog QCF Design, 14/04/2011. Un casier à places limitées, taxé. https://www.qcfdesign.com/?p=458
- [86] QCF Design, *Economic Stability*, 2023. Plafond d'or ; défis sans or. https://desktopdungeons.net/economic-stability
- [87] Jean-Luc Chappell, *Desktop Dungeons: Rewind…*, Xbox Wire, 22/07/2024. Les énigmes enseignent sans enjeu. https://news.xbox.com/en-us/2024/07/22/desktop-dungeons-rewind-is-an-easy-game-with-no-edge-cases-whatsoever/
- [88] James Floyd Kelly, *Get Your Dungeon Crawl Fix with Desktop Dungeons*, GeekDad, 15/07/2011. Bâtiments ; plus de préparations que d'emplacements. https://geekdad.com/2011/07/get-your-dungeon-crawl-fix-with-desktop-dungeons/2/
- [89] QCF Design, *The Layerset Editor*, billet de janvier 2013. Le coût d'interface du royaume. https://www.qcfdesign.com/?m=201301
- [90] *Road To The IGF: Desktop Dungeons*, Game Developer, 09/02/2011. Danny Day ; des quêtes de 10 minutes. https://gamedeveloper.com/game-platforms/road-to-the-igf-the-quick-burst-roguelike-fun-of-i-desktop-dungeons-i-

***Loop Hero* et *Cult of the Lamb***
- [91] *Loop Hero*, Wikipédia (anglais). 70 % perdus à la mort ; 40 % en retraite loin du feu de camp. https://en.wikipedia.org/wiki/Loop_Hero (R)
- [92] Anthony James Puleo Jr., *Loop Hero Interview*, Game Rant, 11/03/2021. Goreslavets sur le camp et l'équilibre. https://gamerant.com/loop-hero-interview/
- [93] *How to return to camp*, Gamertweak, 16/03/2021. Tout est gardé au feu de camp, 60 % ailleurs. https://gamertweak.com/how-to-return-camp-loop-hero
- [94] Malachi Lyonsdove, *Cult of the Lamb Interview*, Game Rant, 09/09/2021. Wilton et Armstrong avant la sortie. https://gamerant.com/cult-of-the-lamb-interview-massive-monster-inspirations-pandemic-design/
- [95] Joel Couture, *Interview: corralling the inherent cuteness of Cult of the Lamb*, Game Developer, 07/09/2022. Armstrong : chaque moitié nourrit l'autre. https://gamedeveloper.com/design/interview-corralling-the-inherent-cuteness-of-cult-of-the-lamb
- [96] Fergus Baird, *Creepy, cute, compelling*, blog Unity, 28/10/2022. L'équilibrage sur le niveau d'arme. https://unity.com/blog/games/recipe-behind-smash-hit-cult-of-the-lamb
- [97] Ari Notis, *Cult of the Lamb tips*, Kotaku, 18/08/2022. 75 % des ressources gardés à la mort ; doctrines. https://kotaku.com/cult-of-the-tamb-tips-best-rituals-doctrines-1849428480

**Textes transversaux**
- [98] Josh Bycer, *The Pitfalls of Meta Game Design*, Game Developer, 16/06/2015. La méta comme cerise sur le gâteau ; l'échec d'une difficulté réglée sur les achats. https://www.gamedeveloper.com/design/the-pitfalls-of-meta-game-design (R)
- [99] Josh Bycer, *How to Use Persistent Systems to Improve Progression*, Game Developer, 25/01/2018. Changer le jeu plutôt qu'ajouter des chiffres. https://gamedeveloper.com/design/how-to-use-persistent-systems-to-improve-progresssion (R)
- [100] Josh Bycer, *The Roguelike Debate*, Game Developer, 25/11/2019. La persistance l'emporte sur le défi avec le temps ; *Hades* fini en environ quatre runs. https://www.gamedeveloper.com/design/the-roguelike-debate----roguelikes-vs-roguelites (R)
- [101] Scott LaGrasta, *On roguelikes and metagames*, Game Developer, 28/05/2015. Les déblocages comme marchepied. https://gamedeveloper.com/design/on-roguelikes-and-metagames (R)
- [102] Alissa McAloon, *How Supergiant weaves narrative rewards into Hades' cycle of perpetual death*, Game Developer, 13/02/2020. Ôter la douleur de la mort ; un récit qui réagit à chaque run. https://gamedeveloper.com/design/how-supergiant-weaves-narrative-rewards-into-i-hades-i-cycle-of-perpetual-death
- [103] *Level Scaling*, Giant Bomb (wiki). Le joueur ne sent plus sa croissance ; l'exemple d'*Oblivion*. https://www.giantbomb.com/level-scaling/3015-608/concepts/ (R)

### 6.2 Les sources trouvées mais non lues

Le document ne s'appuie pas sur elles.
- **Les wikis Fandom** (*Hades*, *Dead Cells*, *Vampire Survivors*, *Enter the Gungeon*, *Peglin*, *Slay the Spire*, *Monster Train*, *Spelunky*, *Into the Breach*) : erreur 402 pour l'outil. J'ai utilisé les wikis wiki.gg ou Fextralife à la place.
- **Reddit, IGN, Eurogamer, Rock Paper Shotgun, HowLongToBeat, web.archive.org** : refusés à l'outil. Aucun chiffre d'heures de HowLongToBeat n'est donc cité.
- **Les vidéos** : la vidéo de Game Maker's Toolkit sur la persistance (https://www.youtube.com/watch?v=G9FB5R4wVno), les conférences GDC en vidéo, l'interview vidéo de Dylan Gedig chez Shacknews. Sans transcription lisible.
- **Les pages GDC Vault** de Derek Yu (2021, https://www.gdcvault.com/play/1027187/Independent-Games-Summit-One-More), de Matthew Davis (2019, https://www.gdcvault.com/play/1025772/) et d'Anthony Giovannetti (2019, https://www.gdcvault.com/play/1025731/Slay-the-Spire-Metrics-Driven) : seule la description de la session a été lue.
- **Windows Central** (interview de Four Quarters) : le corps de l'article est resté illisible.
- **Les interviews de Polygon (Dave Crooks, 2026) et de Game Informer (Luca Galante)** : connues seulement par des articles qui les relaient.
- **Les chiffres vus seulement dans des résultats de recherche**, donc écartés : la Chaleur maximale de *Hades*, l'Architecte à 40 % du premier *Rogue Legacy*, le prix de l'escouade secrète d'*Into the Breach*, les multiplicateurs de difficulté de *Cult of the Lamb*.
