# Roguelites mobiles et roguelites de puzzle : la méta-progression pour la Tournée

Cette recherche porte sur deux familles de jeux : les roguelites joués sur téléphone, et les roguelites à cœur de puzzle ou déterministe. Elle cherche ce qu'on peut en tirer pour la **méta-progression verticale** de la Tournée.

**Comment lire ce fichier.**
- **[1], [2]…** renvoient aux sources du §5 de ce fichier, pas à celles de `plan.md`.
- **§x.y du plan** renvoie à `../../plan.md`. Les familles **(a), (a′), (b), (c)** sont celles du §4.2 du plan :
  - (a) une règle passée au générateur avant la génération ;
  - (a′) une morsure après la génération, jamais sous le par ;
  - (b) une marge en plus, qui ne retire rien ;
  - (c) un verbe nouveau.
- **(calcul)** signale un chiffre que j'ai calculé avec la méthode du §4.3 du plan. Les durées et les prix sont des **hypothèses**.
- **M3-n** renvoie aux idées de Gemini (`gemini/m3_mobiles_et_puzzle.md`).
- J'ai ouvert chaque page citée au §5, le 30 novembre 2026. Quand une case n'a pas de page ouverte derrière elle, elle dit « non vérifié ».

**Ce que ce fichier change dans le plan.** Le plan dit que la méta « élargit le choix » et « ne rend pas le joueur plus fort » (§1 et §5.16). Le joueur-propriétaire veut l'inverse : « récupérer des choses entre chaque run qui nous permettent ensuite d'aller plus loin ». Les idées du §3 amendent donc ces deux sections. Elles gardent la règle d'or du plan : **chaque niveau reste prouvé gagnable sans rien**. Ce qu'on récupère est toujours une marge, de la famille (b), ou un choix de plus.

---

## 1. La synthèse

### 1.1 Deux mots : vertical et horizontal

- **Une méta horizontale** élargit le choix. On débloque un héros, une carte, un mode. On n'est pas plus fort, on a plus de façons de jouer. *Slay the Spire* en est l'exemple : ses paliers d'Ascension ne donnent aucune puissance, ils retirent quelque chose [15].
- **Une méta verticale** rend plus fort. On garde de la vie, de l'équipement, des pièces, des talents. *Archero* en est l'exemple : des talents et un équipement permanents, achetés avec l'or des parties [2].
- **Le risque du vertical** : le joueur gagne parce qu'il a joué longtemps, pas parce qu'il a bien joué. Zagal, Björk et Lewis nomment ce travers *grinding* : il fait passer le temps investi avant l'adresse [71].
- **Le risque de l'horizontal** : rien ne s'accumule. Après une défaite, le joueur n'a rien en main. C'est le reproche que fait un joueur d'*Into the Breach* après douze runs : il ne sent aucun progrès [32].

La question de ce fichier est donc précise. **Comment donner au joueur des choses qui durent, sans que le temps remplace l'adresse, et sans toucher à la preuve ?**

### 1.2 Les roguelites mobiles : une boucle courte, une méta qui retient

Les jeux du studio Habby (*Archero*, *Survivor.io*) ont fixé un modèle.
- **La boucle.** Une salle dure sans doute moins d'une minute, sur une carte qui tient dans l'écran [1]. Une run de *Survivor.io* dure jusqu'à 15 minutes, avec un boss toutes les 5 minutes [5].
- **Le tirage.** À chaque montée de niveau, on choisit une capacité parmi trois, tirées au hasard [1].
- **La méta.** On achète des talents avec l'or. On équipe six emplacements. On fusionne trois objets identiques pour en faire un plus rare [2].
- **Ce qui retient vraiment.** L'auteur d'une analyse en trois parties le résume ainsi : se battre, être récompensé, s'améliorer. Chaque chapitre relance la boucle : on y arrive trop faible, on revient plus fort [2].

**Là où le plaisir devient du commerce.** Les mêmes analyses montrent le revers :
- l'énergie : 5 points par partie, 1 point rendu toutes les 12 minutes, des publicités pour en regagner [3] ;
- la résurrection payante, avec 5 secondes pour se décider [3] ;
- les coffres et les fusions, qui font payer l'impatience, selon l'auteur [3] ;
- les talents tirés au hasard, qu'on ne choisit pas, et dont les gains rapetissent [4] ;
- le mur de progression, que *Survivor.io* fait sentir très tôt [5].

*Brotato* montre bien la différence sur téléphone. La version gratuite vend un statut VIP : cinq choix au lieu de trois, des relances et des résurrections gratuites. Certains joueurs trouvent qu'il rend le jeu trop facile. La version payante, elle, se passe des publicités [12][13].

### 1.3 Les roguelites de puzzle : protéger l'énigme

Un puzzle se casse vite si l'on gonfle les chiffres. Les meilleurs jeux de la famille font grandir autre chose que la puissance brute.

1. **Le savoir.** *Good Sudoku* enseigne des techniques par ses indices. Chaque indice explique l'étape logique suivante. Le joueur progresse parce qu'il comprend mieux [61]. *Blue Prince* garde le savoir du joueur, alors que la maison se réinitialise chaque jour [66].
2. **Des options qui entrent dans le tirage, pas dans la main.** Dans *Hoplite*, une prouesse ouvre une prière. Par exemple, rapporter la Toison sans jamais prier ouvre une attaque plus forte [27]. Mais la prière ne fait que pouvoir apparaître à l'autel [28].
3. **Une continuité bornée.** *Into the Breach* fait passer **un seul** pilote dans la chronologie suivante, avec son expérience [29]. *Desktop Dungeons* range des objets dans un casier, et les fait payer à la sortie [33].
4. **Des préparations qui donnent et qui prennent.** Dans *Desktop Dungeons*, les préparations ont en général un coût ou une contrepartie. On peut forcer la présence d'un dieu, mais il impose un défaut au donjon [33].
5. **Une échelle qu'on gravit sans jamais redescendre.** Perdre une run de *Slay the Spire* ne fait pas reculer d'un palier [15]. Dans *Luck be a Landlord*, l'étage atteint reste acquis d'une run à l'autre [53].

**Le contre-exemple honnête : *Puzzle Quest*.** L'expérience reste acquise même après une défaite, ce qui pousse à réessayer. Pourtant, même avec un héros bien développé, on se fait battre par les adversaires coriaces [49]. La puissance aide, sans tout résoudre.

### 1.4 Ce qui marche en portrait et en session courte

- **Un plateau qui tient dans l'écran.** C'est vrai pour *Archero* [1] et pour *Hoplite*, dont chaque niveau tient sur l'écran [25].
- **Des sessions de 3 à 15 minutes, à une main.** *Dungeon Cards* l'écrit sur sa fiche [14]. *Desktop Dungeons* a été conçu comme un roguelike de 5 à 15 minutes [35].
- **Ce qui gêne.** *Balatro* sur téléphone ne se joue qu'en paysage, et un critique le regrette [20]. Un joueur a même écrit un mod qui ajoute le portrait [22]. Sur un petit téléphone, l'interface de *Slay the Spire* fatigue les yeux, et l'on joue des cartes par erreur [17].
- **Le premium sans achat intégré existe.** *Balatro* sur mobile se vend 10 dollars, sans publicité ni achat [21].

*Bouchon !* a déjà le bon format : portrait, plateau entier visible, niveau de 1,5 à 2,5 minutes (hypothèse du plan). La méta doit tenir dans le même format : un écran, un pouce, une décision à la fois.

### 1.5 Cinq leçons pour la Tournée

1. **Ce qui dure se gagne par l'adresse, pas par le temps.** On le gagne une fois, par un jalon ou une prouesse. Rejouer la même chose ne rapporte rien.
2. **Ce qui dure se choisit, il ne se tire pas.** Le hasard reste dans la run.
3. **Ce qui dure est une marge, jamais une règle du niveau.** La preuve « gagnable sans rien » ne change pas.
4. **Ce qui dure a un plafond, et ce plafond se chiffre.** Toute la Remise (§3.0) vaut au plus un point de patience.
5. **Aller plus loin, c'est aussi monter d'un cran.** Plus d'affluence, des quartiers plus serrés, des lignes nouvelles, pas seulement plus de puissance.

### 1.6 Le tableau des jeux

| Jeu | Ce qui persiste | Le rythme | Ce qui garde le défi | Sources |
|---|---|---|---|---|
| *Archero* | Talents tirés au hasard, achetés avec l'or ; six emplacements d'équipement ; fusion de trois objets identiques ; chapitres | Salle de moins d'une minute ; carte qui tient dans l'écran | Chaque chapitre arrive trop dur : on revient plus fort. C'est un mur de puissance | [1] [2] [3] [4] |
| *Survivor.io* | Équipement, raretés, parchemins ; donjons ouverts l'un après l'autre | Jusqu'à 15 min, un boss toutes les 5 min | Un mur de progression précoce, que des offres bon marché franchissent | [5] [6] |
| *Soul Knight* | Un jardin de 8 parcelles : 3 ouvertes, 1 contre des gemmes, 1 par un succès, 3 contre de l'argent réel. Une forge : une arme forgée ne sert qu'une partie | Non vérifié | Non vérifié | [8] [9] |
| *Magic Survival* | 24 classes, montées avec un matériau acheté en gemmes et attribué au hasard ; le bonus du niveau 5 reste acquis | Non vérifié | Non vérifié | [10] |
| *Pocket Rogues* | Statistiques, compétences, animaux, améliorations du fort, coffres de stockage | Non vérifié | La profondeur ; la page décrit elle-même un roguelike allégé | [11] |
| *Slay the Spire* (mobile) | Personnages débloqués ; paliers d'Ascension par personnage | Non vérifié ; interface petite sur téléphone | Ascension cumulative, sans puissance ; une défaite ne fait pas reculer | [17] [15] [16] [18] |
| *Balatro* (mobile) | Paquets débloqués ; mises par paquet ; cartes et bons | 8 manches par run ; paysage seulement | Les mises ajoutent des conditions plus dures | [20] [21] [22] [19] |
| *Brotato* (mobile) | Gratuit : monnaie, cartes de talent en mini-gacha, VIP payant. Premium : personnages par succès | Vagues de 20 à 90 s, 20 vagues | Le VIP payant érode le défi | [12] [13] |
| *Dungeon Cards* | Sept héros (mode de déblocage non vérifié) | Grille de 3×3, sessions de 3 à 15 min, une main | Non vérifié ; publicités et achats intégrés | [14] |
| *Shogun Showdown* | Crânes des boss : plus d'articles en boutique, tuiles et compétences ; personnages par défis | Non vérifié ; une erreur fatale finit la run | Jours 1 à 7, comme une Ascension ; intentions ennemies affichées | [23] [24] |
| *Hoplite* | Prières ouvertes par des prouesses ; elles peuvent ensuite apparaître à l'autel | Niveaux minuscules, qui tiennent sur l'écran | Déterministe ; défi du jour et défis fixes | [25] [26] [27] [28] |
| *Into the Breach* | Escouades achetées avec des pièces (1 par succès, 2 à 4 par escouade) ; un seul pilote passe d'une chronologie à l'autre, avec son expérience | Non vérifié | Information parfaite ; réseau de 7 points au plus ; les mechs se réparent | [29] [30] [31] [32] |
| *Desktop Dungeons* | Bâtiments du royaume, qui ouvrent classes et préparations ; casier de 6 places ; 7 vetos | Conçu pour 5 à 15 min | Préparations à contrepartie ; défis de classe ; énigmes sans hasard | [33] [35] [34] [36] [38] [37] |
| *Dicey Dungeons* | Personnages et épisodes, ouverts en battant le boss | Non vérifié | Chaque épisode ajoute un jeu de règles plus dur | [39] [40] [41] |
| *Ballionaire* | Des déblocages au distributeur, après une tentative à peu près réussie | 9 étapes à tribut croissant | Tribut qui monte ; fardeaux choisis | [42] [43] [44] [45] |
| *Nubby's Number Factory* | Les étoiles ouvrent des variantes de départ et des cosmétiques | Un quota par manche | Des quotas qui montent | [46] [47] |
| *Cursed to Golf* | Un classeur de cartes qui survit à la mort | Un par de coups par trou ; 70 trous et plus | Dépasser le par renvoie au début du parcours | [48] |
| *Puzzle Quest* | Expérience, attributs, sorts ; citadelle (montures, recherche, forge). Dans *Puzzle Quest 3*, la citadelle donne des bonus de stats | Campagne de combats | L'adversaire bat même un héros développé | [49] [50] [51] |
| *Peglin* | Une échelle de difficulté, ouverte après une run de base | Non vérifié | L'échelle elle-même | [52] |
| *Luck be a Landlord* | L'étage atteint ; les essences, ouvertes après 7 victoires ou une victoire à l'étage 6 | Le loyer monte de 25 à plus de 600 | Le loyer ; les étages ; presque tout est disponible dès la première partie | [53] [54] [55] |
| *Drop Duchy* (Tetris-like, le premier des deux que j'ai ouverts) | Un arbre de technologies payé avec des couronnes, gagnées par plus de 100 missions | Trois actes, 50 vies | Modificateurs (grille rétrécie…) ; mais les déblocages diluent le tirage | [56] [57] [58] [59] |
| *Tetrogue Dragons* (Tetris-like) | Des classes à débloquer en jouant ; la critique ne décrit rien d'autre de permanent | Non vérifié | Des boss très durs ; la classe aux capacités toutes déterministes s'en sort le mieux | [60] |
| *Good Sudoku* | Le savoir du joueur | Une grille ; trois défis par jour, plus durs au fil de la semaine | La logique seule | [61] [62] |
| *Word Play* | Des atouts à débloquer, qui plient les règles ; des modes de difficulté | Des manches à règle spéciale | Le réglage par les tests de joueurs | [63] [64] |
| *Blue Prince* | Une allocation de départ ; des pièces ajoutées au tirage ; des améliorations du domaine (+20 pas par jour) ; un vestiaire qui garde un objet | Un jour par run ; la maison se réinitialise | Pas comptés, tirage serré ; le mode difficile retire le bonus de pas | [66] [67] [68] [69] |

---

## 2. Ce qu'on emprunte et ce qu'on refuse

### 2.1 Ce qu'on emprunte

| Principe | Où on l'a vu | Ce que ça donne dans la Tournée |
|---|---|---|
| **Gagner une fois, par l'adresse.** Une pièce par succès, des prix fixes, un total fini | *Into the Breach* [30] ; *Hoplite* [27] | Les galons (MC1) |
| **Ouvrir dans le tirage, pas dans la main** | *Hoplite* [28] ; les objets de quête de *Desktop Dungeons*, ouverts un par un [37] | Les manœuvres (MC12) |
| **Une seule chose passe d'une run à l'autre** | Le pilote d'*Into the Breach* [29] [32] | Le titulaire (MC4) |
| **Un casier, payant, perdu à la mort** | Le casier de *Desktop Dungeons*, avec 50 pièces de frais si l'on meurt [33] ; le vestiaire de *Blue Prince* [69] | La boîte à gants (MC3) |
| **On garde ses trouvailles en sortant vivant, même sans gagner** | *Desktop Dungeons* [36] | La fin de service (MC16) |
| **Préparer, avec une contrepartie** | *Desktop Dungeons* [33] ; l'épisode de *Dicey Dungeons* qui améliore l'équipement mais le maudit [39] | Les arrangements (MC15) |
| **Des améliorations de structure** : plus d'articles en boutique, une pièce de plus à tirer | *Shogun Showdown* [23] ; *Blue Prince* [67] | Les travaux de la Remise (MC5) |
| **Une échelle qu'on ne redescend pas** | *Slay the Spire* [15] ; *Luck be a Landlord* [53] ; *Peglin* [52] | Le Réseau (MC6) |
| **Une aide qui monte après l'échec, plafonnée, facultative** | Le mode Dieu de *Hades* : 20 % de résistance, +2 % par mort, 80 % au plus [70] | Le coup de main (MC9) |
| **Rattraper une mauvaise run, avec moins de choix** | *Slay the Spire* : sans le boss du premier acte, deux offres au lieu de quatre, dont une très forte [16] | Le départ en douceur (MC10) |
| **Affûter le tirage avec la maîtrise** | 7 vetos dans *Desktop Dungeons*, dont 4 gagnés par des défis [34] ; *Blue Prince*, où Mark Brown voudrait pouvoir retirer des pièces [66] | Les déviations (MC14) |
| **Les modes difficiles neutralisent la méta** | Les défis du jour de *Desktop Dungeons* ignorent vetos et déblocages [34] ; le mode difficile de *Blue Prince* retire le bonus de pas [67] | Le service à vide (MC8) |
| **Le savoir est une progression** | *Good Sudoku* [61] ; les énigmes de *Desktop Dungeons*, qui servent de tutoriels avancés [38] | L'atelier des bouchons (MC11) |
| **La puissance arrive après la preuve** | Les essences de *Luck be a Landlord*, après 7 victoires [54] | Le calendrier des galons (MC1, MC2) |

### 2.2 Ce qu'on refuse

| Piège | Où on l'a vu | Pourquoi c'est exclu de *Bouchon !* |
|---|---|---|
| **L'énergie et l'attente** | *Archero* : 5 points par partie, 1 rendu toutes les 12 min [3] | C'est jouer « sur rendez-vous » [71]. Le brief l'interdit. |
| **La résurrection payante sous pression** | *Archero* : 30 gemmes, 5 secondes pour décider [3] | Elle pousse à l'achat impulsif [3]. Rien à vendre ici, mais aucun compte à rebours non plus. |
| **Le gacha et la fusion** | Trois objets identiques pour une rareté de plus [2] ; des coffres [3] | C'est de l'aléatoire de sortie sur la méta, et du grind [71]. |
| **Les améliorations tirées au hasard** | Les talents d'*Archero* [4] ; le matériau de *Magic Survival*, attribué au hasard [10] | Le joueur ne choisit pas ce qui dure. Tout se choisit (MC1). |
| **Des gains qui rapetissent** | Talents de 200 au départ, puis +100 [4] | Ils deviennent invisibles. Chaque déblocage doit être un choix nouveau, pas un pourcentage. |
| **La puissance qui ajoute des choix et des relances** | Le VIP de *Brotato* [12] | Elle achète le défi. La Remise ne touche jamais au nombre de cartes proposées sans le compter dans le budget (MC7). |
| **Le mur de progression** | *Survivor.io* [5] ; chaque chapitre d'*Archero* [2] | La preuve dit que tout niveau est gagnable sans rien. Un mur serait un mensonge. |
| **Des emplacements vendus** | Le jardin de *Soul Knight* : 3 parcelles sur 8 contre de l'argent réel [8] | Rien n'est à vendre. Tout se gagne en jouant. |
| **La dilution du tirage** | Les avis de *Drop Duchy* : chaque déblocage rend les synergies plus rares [58] | D'où les déviations (MC14), et un catalogue qui ouvre des objets plus forts, pas seulement plus nombreux. |
| **Les déblocages opaques** | *Ballionaire* : difficile de dire si un nouveau picot aidera [43] | Chaque carte de déblocage dit ce qu'elle change, en une ligne. |
| **Les quêtes qui font mal jouer** | *Drop Duchy* : les quêtes poussent à exploiter une carte, au détriment de la run [58] | Une prouesse doit récompenser le beau jeu. Les bots le vérifient (MC12). |
| **Le stockage qui invite au farm** | *Cursed to Golf* conseille des runs jetables pour remplir le classeur [48] | La boîte à gants n'a qu'un emplacement, se paie, et se vide à la défaite (MC3). |
| **Les séries quotidiennes punitives** | Perdre ses avantages si l'on manque un jour [74] | La Tournée du jour reste libre, avec son archive (§3.5 du plan). |
| **Les monnaies multiples** | Gemmes, pièces, objets [73] [75] | Les galons ne s'achètent pas, ne se convertissent pas, et sont en nombre fini. |

### 2.3 Le filtre en trois questions

Chaque idée du §3 passe ces trois questions :
1. **Se gagne-t-elle par une prouesse ou par des runs jouées ?** Seule la prouesse compte [71].
2. **Se choisit-elle ou se tire-t-elle ?** Ce qui dure se choisit.
3. **Est-ce une marge ou une règle du niveau ?** Seule la marge (b) ou le choix (a) passent sans nouvelle preuve.

---

## 3. Les idées pour la Tournée

### 3.0 Le cadre commun : la Remise et son budget

**La Remise** est le lieu de la méta. C'est le hangar où les bus passent la nuit. On y range ce qu'on a gagné. Elle tient sur un écran portrait.

**Le budget de la Remise.** Il protège la cible de deux runs sur trois. Les chiffres (calcul, méthode du §4.3 du plan, essais indépendants, 8 niveaux) :

| Configuration | p par niveau | Réussite de run |
|---|---|---|
| 3 points de patience | 0,74 | 50 % |
| 3 points | 0,80 | 68 % |
| 4 points | 0,73 | 66 % |
| 4 points | 0,74 | 69 % |
| 4 points | 0,80 | 84 % |
| 10 niveaux, 4 points | 0,80 | 75 % |
| 10 niveaux, 3 points | 0,80 | 56 % |

Trois conséquences :
- **Un point de patience de plus pèse 16 à 19 points de réussite.** À p = 0,74, on passe de 50 % à 69 %. À p = 0,80, de 68 % à 84 %. Pour revenir à deux sur trois, la bande doit descendre vers 0,73.
- **D'où le budget : toute la Remise, pleine, vaut au plus un point de patience.**
- **Une Tournée plus longue absorbe la puissance.** À 10 niveaux et 4 points, il faut p ≈ 0,78 pour deux sur trois. Mais la session dépasse alors 20 minutes. Le plan fixe 22 minutes comme limite (§7.3). On allonge donc peu, et l'on préfère « aller ailleurs » : monter en affluence (§5.15 du plan), ou changer de ligne (MC6).

Ces chiffres valent pour les bots. Pour Guillaume, qui rejoue un niveau en connaissant le piège, ce sont des bornes basses (§4.3 du plan).

**La question à trancher : où tenir les deux runs sur trois ?** C'est une question fermée, à ajouter au §9 du plan.
- **(A) Une sur deux avec une Remise vide, deux sur trois avec une Remise pleine.** La bande de base reste vers 0,74. Le gain se sent nettement. Mais les premières Tournées manquent le chiffre du joueur.
- **(B) Deux sur trois dès la première Tournée, puis deux sur trois à chaque nouvelle frontière.**
  - La bande de base est vers 0,80 : une Remise vide gagne deux fois sur trois.
  - Avec une Remise pleine, la même Tournée se gagne environ 84 % du temps. Le joueur sent qu'il est plus fort.
  - Pour aller plus loin, il monte d'un cran : en affluence, ou d'une ligne (MC6). Ce cran est réglé à deux sur trois pour une Remise pleine, soit une bande vers 0,73 avec l'équivalent d'un point de patience (calcul).
- **Ma recommandation : (B).** Elle tient le chiffre du joueur dès le début. Et ce qu'il a gagné ne lui est jamais repris.
- **Ce qu'il ne faut pas faire : faire glisser la bande de base.** Une bande qui baisse quand la Remise grandit annule ce que le joueur a gagné. C'est le piège d'*Archero* : chaque chapitre rattrape la puissance acquise [2].

**Trois interdits pour toute la Remise.**
- **Jamais de place permanente.** Une place ouverte après la génération vaut +0,22 à +0,37 par niveau (§4.3 du plan). Avant la génération, le générateur recale. Au-delà de 5 places ouvertes, les bandes ne sont pas calibrées (§4.5 du plan).
- **Jamais de ticket de reprise au départ.** Il fait repartir du dernier état gagnable. Le calcul de run suppose qu'on rejoue depuis le début (§9, question 3 du plan). Un ticket de départ casse cette hypothèse, et il faudrait simuler depuis la frise (brique B10).
- **Rien de la Remise dans la Tournée du jour.** Elle doit rester la même pour tous (§7.7 du plan).

Les idées sont groupées en cinq familles :
- A. ce qu'on récupère ;
- B. aller plus loin sans user le défi ;
- C. le savoir comme progression ;
- D. le tirage qu'on affûte ;
- E. le rythme sur téléphone.

### A. Ce qu'on récupère

#### MC1. Les galons

- **Description.** Les galons sont les jetons de la Remise. Il y en a un nombre fini dans tout le jeu, par exemple 40 (à régler).
  - On gagne chaque galon **une seule fois** : par un jalon (premier 2ᵉ quartier atteint, première heure de pointe, première Tournée gagnée) ou par une prouesse (tenir le par sur un pic, gagner un quartier sans annuler…).
  - Rejouer la même chose ne rapporte rien.
  - On les dépense à prix fixe, contre des améliorations toutes affichées d'avance. On choisit toujours ce qu'on achète.
  - Les premiers jalons tombent dès les trois premières runs, même perdues. Les suivants s'espacent.
- **Pourquoi.**
  - *Into the Breach* donne une pièce par succès, et une escouade coûte 2 à 4 pièces [30]. Le total est fini, l'adresse paie.
  - *Hoplite* ouvre ses prières par des prouesses [27].
  - Zagal et ses coauteurs définissent le grinding comme ce qui récompense le temps plutôt que l'adresse [71].
  - À l'inverse, *Archero* fait acheter des talents tirés au hasard, qu'on ne choisit pas [4].
- **Dans le plan.**
  - Amende le §5.16 (ce qui reste d'une run à l'autre) et la 4ᵉ puce de « Ce qui est décidé », au §1.
  - Étape 4, avec la brique B13 (l'état de méta).
  - Les étoiles de run restent au porte-monnaie de la Boutique (§9, question 6). Les tickets restent dans la run. Les galons ne s'échangent contre rien d'autre.
  - Tournée du jour : n'en rapporte pas.
- **Solveur, générateur, garantie.** Aucun effet. Hors du plateau.
- **Taille.** S.
- **Risque.**
  - Une troisième « monnaie » à côté des étoiles et des tickets. Parade : les galons s'affichent comme des insignes sur un tableau, jamais comme un solde.
  - Une prouesse mal choisie fait mal jouer. Parade : le test de MC12.
  - Le stock s'épuise. C'est voulu : la méta verticale a un plafond.

#### MC2. Le coffre du chauffeur

- **Description.** La Remise a un coffre. Il a 1 compartiment au départ, puis 2, puis 3, achetés en galons.
  - Avant chaque Tournée, on range dans chaque compartiment un bonus parmi ceux qu'on a débloqués : une charge d'Annuler, l'Aimant, la Grue, Mélanger ou une sonde.
  - Le coffre s'ajoute à la réserve de run. Il se remplit à neuf à chaque Tournée.
  - Il ne contient jamais de + Place ni de ticket de reprise.
- **Pourquoi.**
  - Choisir son équipement avant de partir est le côté plaisant d'*Archero* : six emplacements qu'on remplit [2]. On en retire le gacha et la fusion.
  - *Desktop Dungeons* fait préparer sa descente [33].
  - *Luck be a Landlord* n'ouvre ses essences, qui rendent le jeu plus facile selon les joueurs, qu'après 7 victoires [54] [53]. La puissance arrive après la preuve.
  - *Pocket Rogues* garde un équipement de secours dans un coffre du camp [11].
- **Dans le plan.**
  - Étend le §5.4 (la réserve de run, C11).
  - Étape 4. Il faut la brique B5 de l'étape 2 (la réserve de run dans `play.rs`).
  - Tournée du jour : fermé.
- **Solveur, générateur, garantie.** Famille (b). Après usage, l'état reste représentable pour l'Aimant ; pour la Grue et Mélanger, c'est à vérifier à l'étape 0 (§4.2 du plan). La preuve est intacte.
  - Calibration : les bots ne jouent pas les bonus. Le poids du coffre se mesure donc sur Guillaume seulement, avec les compteurs de l'étape 2.
  - Le coffre plein entre dans le budget de MC7.
- **Taille.** M.
- **Risque.**
  - Trop fort. Parade : trois compartiments au plus, et le budget.
  - La réserve se remplit à neuf : garder un bonus « au cas où » ne rapporte toujours rien. La règle C11 tient.

#### MC3. La boîte à gants

Le nom évite « garage » et « place », qui désignent déjà des mécaniques du niveau.

- **Description.** Au kiosque, on peut ranger dans la boîte à gants un bonus qu'on n'a pas utilisé.
  - Il attend la Tournée suivante. On le reprend au départ, contre 2 tickets de la nouvelle run (à régler).
  - La boîte à gants a un emplacement, deux au plus.
  - On n'y range ni + Place, ni ticket de reprise, ni relique de marge. Le ticket de reprise est exclu pour la raison du §3.0.
  - Si la Tournée finit à zéro patience, la boîte à gants est vidée. Une victoire ou une fin de service (MC16) la garde.
- **Pourquoi.**
  - Le casier de *Desktop Dungeons* garde des objets sortis du donjon, à reprendre contre de l'or. Mourir avec coûte 50 pièces de frais [33]. 74 objets sur 117 y entrent [37].
  - Le classeur de *Cursed to Golf* survit à la mort [48]. Le même article conseille des runs jetables pour le remplir : c'est le farm que la perte à la défaite empêche.
  - Le vestiaire de *Blue Prince* garde un objet d'un jour à l'autre [69].
- **Dans le plan.**
  - Étend le §5.6 (le kiosque) et le §5.4.
  - Étape 4.
  - Tournée du jour : fermé.
- **Solveur, générateur, garantie.** Famille (b). Aucun effet.
- **Taille.** S–M (un champ de méta, un écran au kiosque).
- **Risque.**
  - Il pousse à garder plutôt qu'à dépenser, contre C11. Parade : un seul emplacement, un prix au retrait, la perte à la défaite.
  - Il crée une histoire entre deux runs. C'est le but.

#### MC4. Le titulaire

- **Description.** À la fin d'une Tournée, on garde **une** relique de gain de cette Tournée. Elle commence la suivante avec nous.
  - Chaque Tournée où elle rapporte au moins 6 tickets (à régler), elle prend un chevron. Trois au plus. Chaque chevron monte sa prime d'un cran.
  - Changer de titulaire remet les chevrons à zéro.
  - Seule une relique de gain peut être titulaire, jamais une relique de marge.
- **Pourquoi.** *Into the Breach* fait passer un seul pilote dans la chronologie suivante, avec son expérience et ses talents [29]. Un joueur précise qu'en changer remet l'expérience à zéro [32]. L'attachement naît d'un seul emplacement.
- **Dans le plan.**
  - Étend le §5.13 (les reliques de gain).
  - Étape 4 ; il faut les reliques de gain de l'étape 3.
  - Tournée du jour : fermé.
- **Solveur, générateur, garantie.** Aucun effet. Les gains se calculent sur l'historique des coups (§5.13 du plan).
- **Taille.** S–M.
- **Risque.** La monotonie : on garde toujours la même. Parade : les chevrons ne paient qu'en tickets, et le sac propose toujours d'autres reliques.

#### MC5. Les travaux de la Remise

- **Description.** Trois chantiers, achetés en galons, enrichissent la Tournée :
  1. le carrefour montre trois rues au lieu de deux, une par allure ;
  2. le kiosque propose un article de plus ;
  3. un **relais** s'ouvre entre le 6ᵉ et le 7ᵉ niveau : une carte parmi deux.

  Ils donnent du choix, pas de la puissance brute.
- **Pourquoi.**
  - Dans *Shogun Showdown*, les crânes des boss font proposer plus d'articles aux boutiques [23].
  - Dans *Blue Prince*, une amélioration du domaine ajoute une pièce extérieure au tirage de chaque jour [67].
  - Le fort de *Pocket Rogues* s'améliore d'une run à l'autre [11].
- **Dans le plan.**
  - Touche le §5.10 (le carrefour), le §5.6 (le kiosque) et le §5.8 (la carte).
  - Étape 4, après l'étape 3.
  - Tournée du jour : structure fixe.
- **Solveur, générateur, garantie.** Le carrefour montre trois cartes, mais on ne génère que la rue choisie (§5.10 du plan). Le relais est de la famille (b). La preuve est intacte.
- **Taille.** M.
- **Risque.**
  - Trois rues chargent l'écran. Le plan note que deux options suffisent (§5.10). Parade : trois cartes courtes en colonne, une ligne chacune.
  - Le temps entre deux niveaux s'allonge. À mesurer à l'étape 1.

### B. Aller plus loin sans user le défi

#### MC6. Le Réseau

- **Description.** Chaque Tournée appartient à une **ligne**. Gagner la Tournée d'une ligne ouvre la suivante. Une défaite ne referme rien.
  - Chaque ligne a un nom et un caractère. Elle ajoute une mécanique à ses quartiers, resserre son heure de pointe, et baisse un peu sa bande.
  - Un exemple de cinq lignes :
    - la **ligne du Centre**, la Tournée de base ;
    - la **ligne des Faubourgs**, avec des garages partout ;
    - la **ligne de la Gare**, avec des groupes ;
    - la **ligne du Stade**, avec des barrières ;
    - la **ligne de Nuit**, avec 4 places ouvertes à l'heure de pointe.
  - Le record se garde par ligne. Les panneaux d'affluence se posent sur n'importe quelle ligne.
- **Pourquoi.**
  - « Aller plus loin », au sens propre. C'est une lecture possible, pas la plus proche du plan. Celle du plan est de monter en affluence, avec les panneaux (§5.15). Le Réseau la complète si les panneaux ne suffisent plus.
  - Dans *Slay the Spire*, chaque victoire ouvre le palier suivant, et perdre ne fait pas reculer [15]. L'étage de *Luck be a Landlord* reste acquis [53]. *Peglin* et *Shogun Showdown* ont la même échelle [52] [23].
  - *Dicey Dungeons* donne un vrai caractère à chaque épisode : de nouvelles règles, plus dures [40] [39].
- **Dans le plan.**
  - Touche deux recommandations du §9 : la question 1 (une seule Tournée) et la question 9 (des panneaux plutôt qu'une échelle). Les lignes ne sont pas une échelle de malus numérotés. Ce sont des réseaux nommés, chacun avec ses mécaniques. Les panneaux restent.
  - Étape 4.
  - Tournée du jour : une ligne fixe, la même pour tous.
- **Solveur, générateur, garantie.** Famille (a) : des paramètres par ligne (brique B2) et une bande. On relit chaque niveau livré, comme pour les quartiers. La preuve est intacte.
  - La ligne de Nuit à 4 places applique la règle avant la génération. Le générateur la calibre, comme l'heure de pointe du plan (§5.9).
  - Une ligne à banc dépend de la question ouverte de la 1.0 (§5.17 du plan).
- **Taille.** M (cinq calibrations).
- **Risque.**
  - Elle ressemble à une échelle connue. Parade : des noms, des mécaniques, pas de numéros.
  - La calibration grossit : cinq lignes, plus les panneaux. Parade : cinq lignes au plus, et les panneaux simulés sur la ligne du Centre seulement.

#### MC7. La cible à la frontière

- **Description.** C'est une règle de mesure, pas un écran. Elle suit la réponse (B) du §3.0.
  - La réussite visée se mesure **à la frontière** : la Tournée la plus dure que le joueur joue, avec la Remise qu'il a en y entrant.
  - La Tournée de base (ligne du Centre, sans panneau) est réglée à deux sur trois pour une Remise vide.
  - Chaque cran suivant (de l'affluence, ou une ligne de MC6) est réglé à deux sur trois pour la Remise qu'on a en général en l'atteignant.
  - La bande de base ne glisse jamais quand la Remise grandit.
  - Toute la Remise vaut au plus un point de patience.
- **Pourquoi.**
  - Sans cette règle, la méta verticale crée un mur. *Survivor.io* le fait sentir très tôt [5]. Dans *Archero*, chaque chapitre arrive trop dur, et l'on doit revenir plus fort [2].
  - Les avis sur *Blue Prince* le disent autrement : les améliorations aident, mais lentement [68].
  - Le mode Dieu de *Hades* montre une aide verticale bornée, qui laisse le défi [70].
- **Dans le plan.**
  - Amende le §4.3 et la question 2 du §9 : « deux sur trois » devient « deux sur trois à la frontière, avec sa Remise ».
  - Étape 1 pour régler la Tournée de base, Remise vide ; étape 4 pour régler les crans suivants.
  - Il faut la brique B10 (l'outil `genruns`).
- **Solveur, générateur, garantie.** Aucun effet sur la preuve.
  - **Ce que les bots mesurent** : la patience (MC9), la bande (MC6, MC10), la troisième rue (MC5), les panneaux, et + Place en borne haute (§7.4 du plan).
  - **Ce qu'ils ne mesurent pas** : le coffre (MC2) et la boîte à gants (MC3), car ils ne jouent aucun bonus. Ce poids-là se mesure sur Guillaume seulement, avec les compteurs de l'étape 2.
  - La cible se lit donc sur lui : avec une Remise pleine, sa réussite sur la Tournée de base monte de 10 à 20 points, pas plus.
- **Taille.** S, plus les simulations.
- **Risque.** La Remise paraît faible. Les petits gains deviennent vite invisibles [4]. Parade : chaque déblocage est un choix nouveau, jamais un pourcentage.

#### MC8. Le service à vide

- **Description.** Certaines Tournées ferment la Remise :
  - la Tournée du jour ;
  - un panneau d'affluence **Remise fermée**, qui vaut des points.

  Le record « à vide » se garde à part. Le joueur qui veut la difficulté pure l'a toujours.
- **Pourquoi.**
  - Les défis du jour de *Desktop Dungeons* utilisent la liste complète des objets : ni vetos, ni déblocages [34].
  - Dans *Blue Prince*, le bonus de pas du verger ne s'applique pas en mode difficile [67].
- **Dans le plan.** Touche le §5.15 (les panneaux) et le §7.7 (la Tournée du jour). Étapes 4 et 5.
- **Solveur, générateur, garantie.** Aucun effet.
- **Taille.** S.
- **Risque.** Deux records brouillent l'écran. Parade : un seul record affiché, avec une petite icône.

#### MC9. Le coup de main

- **Description.** Un réglage facultatif, éteint par défaut.
  - Après chaque Tournée perdue, le coup de main monte d'un cran : 1) une charge d'Annuler ; 2) une sonde ; 3) un point de patience.
  - Après chaque Tournée gagnée, il redescend d'un cran.
  - Il plafonne à trois crans.
  - Les records joués avec lui portent une petite main.
- **Pourquoi.**
  - Le mode Dieu de *Hades* part de 20 % de résistance, ajoute 2 % par mort, et plafonne à 80 %. Supergiant ne voulait pas d'un mode facile ordinaire. Il voulait adoucir la mort sans retirer le défi [70].
  - Un cran qui monte à la défaite et descend à la victoire fait tendre la réussite vers un point d'équilibre. C'est mon ajout, pas un fait de la source.
- **Dans le plan.**
  - Touche le §4.3 et la question 2 du §9.
  - Étape 4 ; possible dès l'étape 2.
  - Tournée du jour : fermé.
- **Solveur, générateur, garantie.** Famille (b). Aucun effet.
- **Taille.** S.
- **Risque.**
  - Il peut sembler condescendant. Parade : facultatif, et dit honnêtement à l'écran.
  - Il peut masquer une bande trop dure. Parade : les compteurs de l'étape 1 se lisent sans lui.
  - Il est hors du budget de MC7. On le dit au joueur.

#### MC10. Le départ en douceur

Le nom évite un troisième sens du mot « ticket ».

- **Description.** Si la Tournée précédente s'est arrêtée dans le premier quartier, la suivante s'ouvre sur un choix entre deux départs :
  - **Matinée calme** : les deux premiers niveaux prennent une bande relevée ;
  - **Renfort** : une Place de secours pour le premier niveau.

  Sinon, rien ne change. Le ticket ne se cumule pas.
- **Pourquoi.** Dans *Slay the Spire*, le joueur qui n'a pas atteint le boss du premier acte reçoit deux offres au lieu de quatre. L'une d'elles met les ennemis des trois combats suivants à 1 point de vie [16]. Le rattrapage coûte du choix et rend de la sécurité.
- **Dans le plan.**
  - Touche le §5.8 (la carte) et le §5.10 (les allures).
  - Possible dès l'étape 1, avec une bande relevée.
  - Tournée du jour : fermé.
- **Solveur, générateur, garantie.** Matinée calme est de la famille (a) : le générateur prouve comme d'habitude. Renfort est de la famille (b).
- **Taille.** S.
- **Risque.** Perdre exprès pour un départ facile. Parade : une run perdue dans le premier quartier coûte 5 à 8 minutes (hypothèse) pour un gain modeste, et le ticket ne se cumule pas.

### C. Le savoir comme progression

#### MC11. L'atelier des bouchons

- **Description.** Chaque niveau qui a coûté un point de patience entre à l'atelier, avec sa frise.
  - Hors run, on le rejoue autant qu'on veut, sans patience ni récompense.
  - Le premier niveau d'atelier réussi dans chaque quartier donne un galon, une fois.
  - L'atelier garde les 20 derniers niveaux.
- **Pourquoi.**
  - Les énigmes de *Desktop Dungeons* sont à information parfaite et sans hasard. Les premières servent de tutoriels avancés. Elles restent facultatives [38].
  - *Good Sudoku* fait progresser par des indices qui expliquent l'étape suivante [61].
  - *Blue Prince* garde le savoir quand tout le reste repart à zéro [66].
  - Ici, la progression verticale est dans la tête du joueur. Le déterminisme le permet : le niveau perdu est le même quand on le rejoue.
- **Dans le plan.**
  - Touche le §6 (l'instructif) et la sauvegarde (§4.4 : un `LevelDef` pèse environ 1,3 Ko).
  - Étape 1 pour stocker ; étape 6 pour les techniques nommées.
- **Solveur, générateur, garantie.** Aucun effet. Le niveau est déjà prouvé, et la frise existe.
- **Taille.** S.
- **Risque.**
  - Le farm de galons. Parade : un galon par quartier, une fois.
  - L'air d'un devoir. Parade : jamais exigé, jamais signalé par une pastille.

#### MC12. Les manœuvres

- **Description.** Une prouesse ouvre un outil **dans le tirage**, pas dans la poche.
  - Exemples :
    - gagner un pic sans Aimant ni + Place ouvre l'Aimant double au kiosque ;
    - tenir le par sur l'heure de pointe ouvre la relique Sobriété ;
    - trois départs en cascade ouvrent Covoiturage.
  - L'outil peut ensuite sortir aux tirages et au kiosque. On ne le reçoit pas.
  - Les outils ouverts sont plus forts que ceux du départ. C'est là que le catalogue devient vertical.
- **Pourquoi.**
  - Dans *Hoplite*, chaque prouesse ouvre une prière. Rapporter la Toison sans prier en ouvre une plus forte [27]. Un lecteur précise que la prière peut alors apparaître à l'autel, sans y être garantie [28].
  - Dans *Desktop Dungeons*, les objets de quête s'ouvrent un par un [37].
  - À l'inverse, les quêtes de *Drop Duchy* poussent à mal jouer [58].
- **Dans le plan.**
  - Rend vertical le catalogue du §5.16 (C20). Les prouesses (`Feat`) passent par la brique B13.
  - Étape 4 ; puis l'étape 6 pour les techniques nommées (C22).
  - Tournée du jour : catalogue complet et fixe.
- **Solveur, générateur, garantie.** Les outils sont des marges (b) ou des gains. Leur état doit être représentable, comme pour les bonus de la 1.0.
  - Test : un bot qui poursuit une prouesse ne perd pas plus de 5 points de réussite de run. Sinon, la prouesse fait mal jouer.
- **Taille.** S par prouesse, plus le contenu.
- **Risque.** La dilution. Parade : MC14, et un catalogue court.

#### MC13. Le repérage

- **Description.** Une amélioration d'information et de choix. Une fois par quartier, après avoir vu le niveau généré, on peut revenir au carrefour et prendre l'autre rue.
  - On en débloque une charge, puis deux.
  - Le niveau de l'autre rue est fixé d'avance : sa graine dépend de sa case, pas du chemin (§5.10 du plan).
- **Pourquoi.**
  - C'est du hasard d'entrée qu'on lit mieux (§4.1 du plan).
  - Mark Brown demande pour *Blue Prince* plus de contrôle sur le tirage [66].
  - *Good Sudoku* donne des outils qui montrent les motifs plus tôt [61].
- **Dans le plan.**
  - Touche le §5.10 (le carrefour).
  - Étape 4, après l'étape 3.
  - Tournée du jour : fermé, selon la règle du §3.0. Le repérage y serait pourtant juste, car l'autre niveau est le même pour tous. Une version commune à tous, une charge par jour, reste possible plus tard.
- **Solveur, générateur, garantie.** Une génération de plus quand on l'utilise. Aucune nouvelle preuve. Il ne faut pas générer les deux rues d'avance (§5.10 du plan).
- **Taille.** S.
- **Risque.**
  - Une attente de plus sur téléphone (0,05 à 1,4 s estimés, §4.5 du plan). Parade : derrière une transition.
  - Il entre dans le budget de MC7.

### D. Le tirage qu'on affûte

#### MC14. Les déviations

Le nom évite « panneau », déjà pris par les panneaux d'affluence.

- **Description.** Jusqu'à trois déviations.
  - Chacune écarte des tirages une relique, un bonus ou une règle de quartier qu'on ne veut plus voir.
  - On les gagne par des défis de quartier : par exemple, tenir le par sur le pic de trois quartiers différents.
  - On les déplace à volonté entre deux Tournées.
  - La Tournée du jour les ignore.
- **Pourquoi.**
  - *Desktop Dungeons* permet jusqu'à 7 vetos. Quatre se gagnent par des défis de classe, trois s'achètent. Les défis du jour les ignorent [34].
  - Les joueurs de *Drop Duchy* se plaignent que chaque déblocage dilue le tirage. L'un d'eux demande de pouvoir bannir des cartes [58].
  - Mark Brown voudrait pouvoir retirer des pièces du tirage de *Blue Prince* [66].
- **Dans le plan.** Touche le §5.8 (le sac). Étape 4.
- **Solveur, générateur, garantie.** Aucun effet. Le sac se parcourt dans un ordre fixe et saute les éléments interdits, comme il saute déjà les reliques possédées.
- **Taille.** S.
- **Risque.** Des runs trop étroites. Parade : trois au plus, et seulement quand le catalogue dépasse une douzaine d'éléments.

#### MC15. Les arrangements

- **Description.** Avant une Tournée, on peut prendre un arrangement qu'on a débloqué. Chacun donne et prend :
  - **Ligne directe** : on choisit l'heure de pointe parmi deux, mais chaque niveau rapporte 1 ticket de moins ;
  - **Quartier choisi** : on impose un des trois quartiers, mais le kiosque propose un article de moins ;
  - **Kiosque garni** : deux articles de plus au kiosque, mais tout y coûte 1 ticket de plus ;
  - **Gros porteurs d'office** : on part avec cette relique, mais le premier carrefour est fermé.
- **Pourquoi.**
  - Les préparations de *Desktop Dungeons* ont un coût ou une contrepartie. On force un dieu, mais il impose un défaut. On ajoute des glyphes, mais chacun vaut moins [33].
  - Le 2ᵉ épisode du guerrier de *Dicey Dungeons* améliore l'équipement, mais le maudit [39].
- **Dans le plan.** Un nouvel élément, à côté du §5.15. Étape 4. Tournée du jour : fermé.
- **Solveur, générateur, garantie.** Famille (a) pour le choix de l'heure de pointe et du quartier : ce sont des paramètres. Famille (b) pour la relique. La preuve est intacte.
- **Taille.** M.
- **Risque.**
  - Un arrangement dominant. Parade : la politique gloutonne des bots (§7.5 du plan) ne doit pas le prendre plus de 75 % du temps.
  - Des textes à traduire en six langues.

### E. Le rythme sur téléphone

#### MC16. La fin de service

- **Description.** À chaque kiosque, on peut finir la Tournée de soi-même.
  - La Tournée compte comme perdue pour le record.
  - On garde la boîte à gants (MC3).
  - Si l'on continue et qu'on tombe à zéro patience, la boîte à gants est vidée.
  - Les galons de jalon déjà gagnés restent acquis dans tous les cas.
  - Une fin de service ne fait pas monter le coup de main (MC9). Elle n'ouvre pas non plus le départ en douceur (MC10). Sinon, s'arrêter tôt deviendrait une façon d'acheter de l'aide.
- **Pourquoi.**
  - Dans *Desktop Dungeons*, ce qu'on trouve dans un donjon ne s'ouvre que si l'on en sort vivant. Il n'est pas nécessaire de gagner [36].
  - Le casier y fait payer des frais à qui meurt avec un objet [33].
  - C'est un pari court : continuer pour la victoire, ou mettre à l'abri ce qu'on a.
- **Dans le plan.**
  - Touche le §5.2 : un abandon coûte un point ; ici, c'est une fin choisie.
  - Touche aussi le §5.6.
  - Étape 4, avec MC3.
- **Solveur, générateur, garantie.** Aucun effet.
- **Taille.** S.
- **Risque.** On s'arrête trop tôt. Parade : seule la boîte à gants est en jeu, et c'est peu.

### Le récapitulatif et le socle

| N° | Idée | Famille (§4.2) | Étape | Taille | Budget de MC7 | Tournée du jour |
|---|---|---|---|---|---|---|
| MC1 | Les galons | hors plateau | 4 | S | non | n'en rapporte pas |
| MC2 | Le coffre du chauffeur | (b) | 4 | M | **oui, la plus grosse part** | fermé |
| MC3 | La boîte à gants | (b) | 4 | S–M | oui | fermé |
| MC4 | Le titulaire | gains | 4 | S–M | faible | fermé |
| MC5 | Les travaux de la Remise | (a), (b) | 4 | M | oui | structure fixe |
| MC6 | Le Réseau | (a) | 4 | M | réglé par MC7 | ligne fixe |
| MC7 | La cible à la frontière | mesure | 1 et 4 | S | c'est le budget | — |
| MC8 | Le service à vide | — | 4–5 | S | — | c'est le cas |
| MC9 | Le coup de main | (b) | 4 | S | hors budget, signalé | fermé |
| MC10 | Le départ en douceur | (a), (b) | 1 | S | faible | fermé |
| MC11 | L'atelier des bouchons | hors run | 1 et 6 | S | non | — |
| MC12 | Les manœuvres | (b), gains | 4 et 6 | S + contenu | oui | catalogue complet |
| MC13 | Le repérage | (a) | 4 | S | oui | fermé |
| MC14 | Les déviations | tirage | 4 | S | faible | ignorées |
| MC15 | Les arrangements | (a), (b) | 4 | M | oui | fermé |
| MC16 | La fin de service | — | 4 | S | non | — |

**Le socle que je recommande** :
- MC1, les galons ;
- MC2, le coffre ;
- MC7, la cible à la frontière ;
- MC12, les manœuvres ;
- MC10, le départ en douceur.

Ces cinq idées donnent une méta verticale complète. Elles ne coûtent rien à la preuve et tiennent dans un seul écran de Remise. Avec la réponse (B), l'affluence du plan (§5.15) sert de frontière : c'est là qu'on « va plus loin ». Le Réseau (MC6) vient ensuite, si l'affluence ne suffit pas. Le reste se choisit au cas par cas.

---

## 4. La comparaison avec Gemini

### 4.1 Ce que Gemini apporte en plus

- **Une taxonomie des dark patterns en quatre axes** (temps, argent, social, psychologie), d'après une étude de 2024 [72]. Zagal et ses coauteurs en donnaient trois [71]. L'ajout est sourcé.
- **Le contraste entre *Brotato* gratuit et *Brotato* payant**, que j'ai repris avec d'autres sources [12].
- **La dilution du tirage dans *Drop Duchy*.** Elle est bien sourcée : les avis Steam le disent [58].
- **Des idées que je n'ai pas** :
  - l'Indemnité de départ (M3-3) : des tickets en poche dès le départ. Elle est simple et sûre pour la preuve. Elle entre dans le budget de MC7 ;
  - les Licences de quartier (M3-10) : une maîtrise par quartier ;
  - le Panneau d'affichage (M3-11) : l'ordre des quartiers révélé d'avance ;
  - les Profils de service (M3-14) et le Service express (M3-16) ;
  - le Pare-chocs conditionné (M3-5) : un point de patience de plus, seulement avec des panneaux. C'est une bonne idée de couplage : la verticalité paie là où l'on a choisi de souffrir ;
  - l'Échelle couplée (M3-13) : de nouveaux panneaux s'ouvrent à mesure que la méta grandit.
- **La consigne de la Tournée du jour** (désactiver la méta) : Gemini l'écrit pour M3-6 et M3-9. Je la généralise (MC8).

### 4.2 Ce qui converge

| Gemini | Ce fichier | Différence |
|---|---|---|
| M3-1 Jetons de dépôt | MC1 Les galons | Gemini paie par niveau franchi, même en perdant. C'est du temps, pas de l'adresse : le grinding de Zagal [71]. Les galons se gagnent une fois, par jalon ou prouesse. |
| M3-2 Trousse | MC2 Le coffre | Gemini met un ticket de reprise au départ. Cela casse l'hypothèse du calcul (§3.0). |
| M3-6 Consigne | MC3 La boîte à gants | J'ajoute la perte à la défaite : on perd l'objet si la run tombe à zéro. J'exclus aussi le ticket de reprise, que Gemini autorise. |
| M3-7 Relique fétiche | MC4 Le titulaire | Gemini rétrograde la relique à la défaite. Je garde la relique, mais je limite le titulaire aux reliques de gain. |
| M3-4 Kiosque agrandi | MC5 Les travaux | Gemini améliore le kiosque ; j'ajoute le carrefour à trois rues et le relais. |
| M3-9 Droits de veto | MC14 Les déviations | Je les fais gagner par des défis de quartier, comme les défis de classe [34]. |
| M3-12 Tampons de prouesse | MC1, MC12 | Même principe ; j'ajoute le test des bots contre les prouesses qui font mal jouer. |
| M3-13 Échelle couplée | MC6, MC8 | Gemini monte en panneaux ; je monte en lignes nommées. Les deux peuvent coexister. |

### 4.3 Ce qui est faux, exagéré ou non sourcé

- ***Puzzle Quest*, « les stats écrasent le puzzle ».** La source citée est une FAQ de GameFAQs, qui répond par une erreur. La critique de Pocket Gamer que j'ai lue dit l'inverse : même un héros bien développé se fait battre [49]. Le lien vers 505 Games parle de *Puzzle Quest 3* [51], un autre jeu. L'affirmation est exagérée, et elle mélange deux jeux.
- **La ligne *Slay the Spire* du tableau** cite un fil Reddit sur le mode portrait de *Balatro*. Les « 45 à 90 minutes » n'ont pas de source.
- **Les durées de *Balatro* (30 à 45 min) et la « pause au coup près »** : non sourcées. La page citée est le wiki d'un mod.
- **« 8 à 15 minutes » pour *Survivor.io*** : Naavik dit « jusqu'à 15 minutes » [5], et une autre page dit « 15 minutes » [6]. Le « 8 » n'a pas de source.
- ***Magic Survival*.**
  - « *Research* (or) » : le wiki parle de gemmes, et d'un matériau attribué au hasard [10]. Gemini omet ce tirage, qui est un mécanisme de gacha.
  - « Des spécialisations qui biaisent les tirages » (M3-10) : les classes montent un sort et ses dégâts. Une seule augmente la chance d'avoir quatre choix [10]. L'affirmation est fausse dans son ensemble.
- ***Soul Knight*, « les plans d'atelier réduisent le mauvais hasard »** : la page citée (MiniReview) n'a pas de texte lisible. Sur la forge, une autre page dit qu'il faut trouver une arme huit fois avant de la forger, et qu'elle disparaît après une partie [9]. Gemini omet aussi les parcelles du jardin vendues contre de l'argent réel [8].
- ***Brotato* gratuit, « des cartes de talents passives »** : les deux sources citées sont illisibles (MiniReview vide, Reddit fermé aux outils). Le fond est juste, d'après d'autres pages [12] [13].
- ***Nubby's Number Factory*, « superviseurs »** : la page Steam citée n'en parle pas [46]. Wikipédia parle de variantes de départ ouvertes par des étoiles [47].
- ***Ballionaire*, « plateaux alternatifs » qui persistent** : la page de Raw Fury liste des plateaux, mais ne dit pas qu'ils se débloquent [42].
- ***Cursed to Golf*, « conservation post-boss »** : l'article de Xbox parle du classeur, pas des boss [48].
- ***Blue Prince*, le vestiaire** : la page citée (Fextralife, Progression) ne le classe pas parmi les gains permanents [67]. Le vestiaire garde pourtant un objet d'un jour à l'autre [69]. Le fait est juste, la source ne le porte pas.
- **« Une rampe verticale qui plafonne tôt »** (§2.1 de Gemini) : l'article de Game Developer cité date de 2013 et ne dit pas cela [77]. L'autre source est un fil Reddit sur une vidéo, illisible.
- **« Murs de stats » d'*Archero* et *Survivor.io*** : l'article de SciTePress cité ne nomme aucun des deux jeux. Il définit le paywall et le « payer pour passer » en général [76]. Naavik, lui, parle bien d'un mur de progression [5].
- **« Fusions exponentielles et gacha »** : l'article de Deconstructor of Fun cité (2025) ne parle ni de fusion ni de gacha [7]. Les bonnes sources sont celles de 2019 [2] [4].
- **« Énergie »** : la fiche Obscurio citée ne parle pas d'énergie [75]. La page européenne parle bien des minuteries [73].
- ***Desktop Dungeons*, « 10 à 15 minutes »** : la page d'accueil du wiki dit 5 à 15 [35].
- **Les formules « transposition fidèle » et « directement repris »** (M3-7, M3-9, M3-12) contredisent la règle du brief : des principes seulement, rien de copié.

### 4.4 Les erreurs de design

- **M3-11, « l'ouverture probable du pari », calculée sur les seuls paramètres de rue.** Le par est le pic d'une solution du solveur, sur le niveau généré (`compute_par`, §4.2 du plan). On ne génère que la rue choisie. Le pari ne peut donc être qu'une estimation statistique, et il faut l'afficher comme telle.
- **M3-2 et le profil Prudent (M3-14) partent avec des tickets de reprise.** Gemini écrit « aucun changement ». C'est vrai pour la preuve, faux pour la calibration : le calcul de run suppose qu'on rejoue depuis le début (§9, question 3 du plan).
- **M3-1 paie les jetons par niveau franchi, run perdue comprise.** C'est la boucle d'*Archero* : elle récompense le temps passé [71]. Gemini s'en protège par un plafond de 15 à 25 runs, mais l'incitation reste : jouer beaucoup paie plus que bien jouer.
- **M3-10 biaise les tirages de 15 %.** Une probabilité cachée rend le tirage opaque. Je préfère un veto visible (MC14).
- **Aucune règle de mesure pour la cible de deux sur trois.** Gemini dit que la verticalité « plafonne tôt ». Il ne dit pas combien elle vaut, ni comment la bande se règle. MC7 comble ce vide.

### 4.5 L'état de ses liens

Gemini fait 105 citations, qui pointent vers 51 adresses différentes. **Toutes sont des redirections `vertexaisearch.cloud.google.com`.** Ces redirections sont temporaires : elles peuvent cesser de répondre. Le 30 novembre 2026, 50 menaient encore à une page, et une seule était morte. Je publie ci-dessous les adresses réelles.

Les verdicts :
- **soutient** : la page dit ce que Gemini lui fait dire ;
- **ne dit pas ça** : le lien est vivant, mais la page ne porte pas l'affirmation ;
- **illisible** : la page refuse l'outil de lecture (Reddit, vidéo YouTube) ou n'a pas de texte lisible ;
- **mort** : le lien ne mène nulle part.

| Libellé chez Gemini | Adresse réelle | Verdict |
|---|---|---|
| Deconstructor of Fun (Archero) | https://www.deconstructoroffun.com/blog/2019/8/9/why-archero-banked-25m-but-leaves-25m-hanging-hlx9n | soutient |
| Deconstructor of Fun (Habby) | https://www.deconstructoroffun.com/blog/2025/7/31/habbys-hybridcasual-empire-the-template-that-built-a-powerhouse | ne dit pas ça (fusion, gacha) |
| Naavik (Survivor.io) | https://naavik.co/deep-dives/survivorio-archeros-footsteps/ | soutient |
| Naavik (TikTok) | https://naavik.co/digest/how-habby-mastered-tiktok-ua-for-survivor/ | soutient en partie (15 min, pas 8) |
| Game Developer (Archero 2) | https://www.gamedeveloper.com/design/finding-the-fun-archero-part-2---progression | soutient |
| Game Developer (progression) | https://www.gamedeveloper.com/design/the-procession-of-progression-in-game-design | ne dit pas ça |
| MiniReview (Soul Knight) | https://minireview.io/action/soul-knight | illisible (pas de texte) |
| MiniReview (Brotato) | https://minireview.io/arcade/brotato-premium | illisible (pas de texte) |
| MiniReview (Dungeon Cards) | https://minireview.io/card/dungeon-cards/games-like | illisible (pas de texte) |
| Google Play (Dungeon Cards) | https://play.google.com/store/apps/details?id=com.The717pixels.DungeonCards&hl=en | soutient (grille, durée) ; ne dit pas « héros contre de l'or » |
| Fandom (Magic Survival) | https://magic-survival-rpg.fandom.com/wiki/Classes | soutient en partie (gemmes, pas or) |
| Fandom (Pocket Rogues) | https://pocketrogues.fandom.com/wiki/Progression | soutient |
| Miraheze (Balatro) | https://balatromods.miraheze.org/wiki/Balatro_Portrait_Mobile | soutient (le mod existe) |
| Reddit (Balatro portrait) | https://www.reddit.com/r/balatro/comments/1fqz3kz/portrait_orientation_mode_for_mobile/ | illisible |
| Reddit (Brotato, deux fils) | https://www.reddit.com/r/AndroidGaming/comments/1osdsn7/brotato_or_brotato_premium/ ; https://www.reddit.com/r/brotato/comments/146s4xo/confused/ | illisible |
| Reddit (Peglin) | https://www.reddit.com/r/Peglin/comments/1ivqqkh/what_is_the_progression_system_between_runs/ | illisible |
| Reddit (vidéo GMTK) | https://www.reddit.com/r/Games/comments/ako8s2/roguelikes_persistency_and_progression_game/ | illisible |
| GameGrin (Shogun Showdown) | https://www.gamegrin.com/reviews/shogun-showdown-review/ | soutient |
| Pocket Gamer (Hoplite) | https://www.pocketgamer.com/hoplite/review/ | soutient (déterministe) ; ne dit pas « portrait à une main » |
| SuperCheats (Hoplite) | https://www.supercheats.com/iphoneipad/hoplite/8570/achievements-and-unlockable-pr/ | soutient |
| Tiny Subversions (Hoplite) | https://tinysubversions.com/2014/05/some-hoplite-tips/index.html | soutient |
| VoxGaming | (la redirection répond 404) | mort |
| Steam (Into the Breach) | https://steamcommunity.com/app/590380/discussions/0/3435703754821007889/ | soutient (des joueurs le disent) |
| YouTube (GDC) | https://www.youtube.com/watch?v=s_I07Iq_2XM | illisible (vidéo) |
| QCF Wiki (Desktop Dungeons, accueil) | https://www.qcfdesign.com/wiki/DesktopDungeons/index.php?title=Desktop_Dungeons | soutient en partie (5 à 15 min) |
| QCF Wiki (Preparations) | https://www.qcfdesign.com/wiki/DesktopDungeons/index.php?title=Preparations | soutient |
| QCF Wiki (Shop Spawn) | http://www.qcfdesign.com/wiki/DesktopDungeons/index.php?title=Shop_Spawn | soutient |
| QCF Wiki (Items) | https://www.qcfdesign.com/wiki/DesktopDungeons/index.php?title=Items | soutient en partie (objets de casier ; rien sur « préparations ciblées ») |
| Punished Backlog (Dicey Dungeons) | https://punishedbacklog.com/dicey-dungeons-review/ | soutient |
| Raw Fury (Ballionaire) | https://rawfury.com/games/ballionaire/ | ne dit pas ça (pas de déblocage) |
| Steam (Nubby's) | https://store.steampowered.com/app/3191030/Nubbys_Number_Factory/ | ne dit pas ça (pas de superviseurs) |
| Xbox (Cursed to Golf) | https://news.xbox.com/en-us/2022/08/19/top-tips-for-survival-in-cursed-to-golf-on-xbox/ | soutient le classeur ; ne dit pas « post-boss » |
| Steam (guide Cursed to Golf) | https://steamcommunity.com/sharedfiles/filedetails/?id=3620832358 | vivant, mais marqué comme retiré de la communauté ; rien vérifié |
| GameFAQs (Puzzle Quest) | https://gamefaqs.gamespot.com/ds/934598-puzzle-quest-challenge-of-the-warlords/faqs/50023 | illisible (erreur 400) |
| 505 Games (Puzzle Quest 3) | https://support.505games.com/hc/en/puzzle-quest-3/articles/citadels-72 | soutient pour *Puzzle Quest 3* seulement |
| Steam (guide Luck be a Landlord) | https://steamcommunity.com/sharedfiles/filedetails/?id=2404409704 | soutient (loyers, retrait de symboles) |
| Wikipédia (Drop Duchy) | https://en.wikipedia.org/wiki/Drop_Duchy | soutient |
| Steam (avis Drop Duchy) | https://steamcommunity.com/app/2525310/reviews/?browsefilter=toprated | soutient (dilution, quêtes) |
| MuMuPlayer (Drop Duchy) | https://www.mumuplayer.com/blog/drop-duchy-beginner-guide.html | soutient |
| Medium (Good Sudoku) | https://medium.com/from-the-aether/good-sudoku-is-a-roguelike-11dcc2e92baa | soutient |
| GMTK (perks) | https://gmtk.substack.com/p/how-i-coded-the-perks-in-my-roguelike | soutient |
| GamesPress (Letterlike) | https://www.gamespress.com/Mobile-Hit-Letterlike-Brings-Chart-Topping-Word-Roguelike-to-Steam | soutient [65] |
| Fextralife (Blue Prince) | https://blueprince.wiki.fextralife.com/Progression | soutient (allocation, verger) ; ne dit pas « vestiaire permanent » |
| Metacritic (Blue Prince) | https://www.metacritic.com/game/blue-prince/user-reviews/ | soutient |
| Semantic Scholar (Zagal) | https://www.semanticscholar.org/paper/Dark-patterns-in-the-design-of-games-Zagal-Bjork/19a241378b06d868eb5f6b76027172c3aaca86f4 | page non lue (réponse 202) ; l'article lui-même soutient [71] |
| arXiv | https://arxiv.org/abs/2412.05039 | soutient |
| Europa.eu | https://better-internet-for-kids.europa.eu/en/dark-patterns | soutient |
| Obscurio | https://prism.obscurio.fr/fiche/les-dark-patterns/ | soutient, sauf l'énergie |
| Virtual Society | https://virtualsociety.co/en/devblog/post/darkpatterns | soutient |
| SciTePress | https://www.scitepress.org/Papers/2025/133658/133658.pdf | ne dit pas ça (aucun jeu nommé) |

Le bilan, sur 51 adresses :
- 33 soutiennent ce que Gemini écrit, entièrement ou en partie ;
- 5 sont vivantes mais ne disent pas ce qu'il leur fait dire ;
- 10 sont illisibles ;
- 2 ne se vérifient pas : un guide Steam marqué comme retiré, et une page de Semantic Scholar non chargée ;
- une est morte.

Plusieurs affirmations « soutenues » ne le sont qu'en partie : la ligne du tableau garde alors la nuance.

---

## 5. Les sources

J'ai ouvert chaque page ci-dessous le 30 novembre 2026. Je dis ce qu'elle soutient ici. Les paraphrases sont les miennes.

**Archero, Survivor.io et le modèle mobile**
- [1] Scott Fine, *Finding the Fun: Archero Part 1 – Gameplay*, Game Developer, 3 juillet 2019. Des rencontres de moins d'une minute ; des cartes qui tiennent dans l'écran ; trois capacités tirées. https://gamedeveloper.com/design/finding-the-fun-archero-part-1---gameplay
- [2] Scott Fine, *Finding the Fun: Archero Part 2 – Progression*, Game Developer, 8 juillet 2019. Chapitres, talents tirés, six emplacements, fusion de trois objets ; la boucle combattre, gagner, s'améliorer. https://www.gamedeveloper.com/design/finding-the-fun-archero-part-2---progression
- [3] Scott Fine, *Finding the Fun: Archero Part 3 – Monetization*, Game Developer, 16 juillet 2019. Énergie (20 au plus, 5 par partie, 1 par 12 min), publicités, résurrection à 30 gemmes en 5 s, coffres, offres en escalier. https://www.gamedeveloper.com/design/finding-the-fun-archero-part-3---monetization
- [4] Michail Katkoff, Eva Grillova, Abhimanyu Kumar, *Why Archero banked $25M but leaves $25M hanging*, Deconstructor of Fun, 2019. Talents qu'on ne choisit pas, gains qui rapetissent, fusions lentes. https://www.deconstructoroffun.com/blog/2019/8/9/why-archero-banked-25m-but-leaves-25m-hanging-hlx9n
- [5] Eva Grillova, *Survivor.io: Will It Follow in Archero's Footsteps?*, Naavik, 20 octobre 2022. Runs de 15 min au plus ; mur de progression ; offres bon marché. https://naavik.co/deep-dives/survivorio-archeros-footsteps/
- [6] Matej Lancaric, *How Habby mastered TikTok UA for Survivor.io*, Naavik, 28 août 2022. Survivre 15 minutes. https://naavik.co/digest/how-habby-mastered-tiktok-ua-for-survivor/
- [7] Michail Katkoff, *Habby's hybridcasual empire*, Deconstructor of Fun, 2025. Revenus concentrés au lancement ; rien sur la fusion ni le gacha. https://www.deconstructoroffun.com/blog/2025/7/31/habbys-hybridcasual-empire-the-template-that-built-a-powerhouse

**Soul Knight, Magic Survival, Pocket Rogues, Brotato, Dungeon Cards**
- [8] Artur Novichenko, *How plants and the garden work in Soul Knight*, Touch Tap Play, 26 août 2021. 8 parcelles, dont 3 contre de l'argent réel. https://www.touchtapplay.com/how-plants-and-the-garden-work-in-soul-knight/
- [9] Anish Nair, *How do I use the Forge Table in Soul Knight*, Touch Tap Play, 15 février 2022. Une arme trouvée huit fois ; forgée, elle sert une partie. https://www.touchtapplay.com/how-do-i-use-the-forge-table-in-soul-knight/
- [10] Magic Survival Wiki (Fandom), *Classes*. Matériau acheté en gemmes, attribué au hasard ; 45 par classe ; bonus du niveau 5 permanent. https://magic-survival-rpg.fandom.com/wiki/Classes
- [11] Pocket Rogues Wiki (Fandom), *Progression*. Avantages permanents, fort, coffres de stockage ; un roguelike allégé. https://pocketrogues.fandom.com/wiki/Progression
- [12] Murillo Zerbinatto, *Brotato – Ultimate Game Guide*, TalkAndroid, 2 septembre 2025. Gratuit contre Premium ; VIP « trop facile » ; vagues de 20 à 90 s. https://www.talkandroid.com/26166-brotato-ultimate-game-guide-tips-codes/
- [13] App Store, fiche de *Brotato* (Erabit). Achats intégrés (VIP permanent, sans publicité) ; avis sur les murs payants. https://apps.apple.com/us/app/id6445884925?l=en-us
- [14] Google Play, fiche de *Dungeon Cards*. Grille de 3×3, sessions de 3 à 15 min, une main, sept héros ; publicités et achats. https://play.google.com/store/apps/details?id=com.The717pixels.DungeonCards&hl=en

**Slay the Spire et Balatro sur téléphone**
- [15] Slay the Spire Wiki (Fandom), *Ascension*. Ouverte par la victoire ; une défaite ne fait pas reculer ; malus cumulés. https://slay-the-spire.fandom.com/wiki/Ascension
- [16] Slay the Spire Wiki (Fandom), *Neow*. Deux offres au lieu de quatre sans le boss du premier acte ; ennemis à 1 point de vie pour trois combats. https://slay-the-spire.fandom.com/wiki/Neow
- [17] Michael L Hicks, *Slay the Spire on Android has a UI for ants but is otherwise excellent*, Android Central, 13 février 2021. Interface trop petite, fatigue des yeux, cartes jouées par erreur ; 10 dollars, sans extension. https://www.androidcentral.com/slay-spire-android-game-week
- [18] Dann Sullivan, *Slay the Spire review*, Pocket Gamer, 13 juin 2020. Personnages ouverts après quelques runs. https://www.pocketgamer.com/slay-the-spire/slay-the-spire-review-genre-defining-card-roguelike-finally-goes-mobile/
- [19] Wikipédia (anglais), *Balatro*. Paquets débloqués ; mises par paquet ; 8 manches ; sortie mobile du 26 septembre 2024. https://en.wikipedia.org/wiki/Balatro
- [20] Campbell Bird, *Balatro review*, 148Apps, 27 septembre 2024. Pas de mode portrait, ce que le critique regrette ; le toucher imite une souris. http://www.148apps.com/balatro/review/
- [21] Sam Rutherford, *Balatro is an almost perfect mobile port*, Engadget, 13 décembre 2024. 10 dollars, sans publicité ni achat ; glisser-déposer. https://www.engadget.com/gaming/balatro-is-an-almost-perfect-mobile-port-163050971.html
- [22] Balatro Mods Wiki (Miraheze), *Balatro Portrait Mobile*. Un mod Android qui ajoute le portrait. https://balatromods.miraheze.org/wiki/Balatro_Portrait_Mobile

**Shogun Showdown et Hoplite**
- [23] Jacob Sanderson, *Shogun Showdown review*, GameGrin, 4 septembre 2024. Crânes, boutiques, Jours 1 à 7. https://www.gamegrin.com/reviews/shogun-showdown-review/
- [24] Catherine Dellosa, *Crunchyroll: Shogun Showdown review*, Pocket Gamer, 21 mai 2025. Attaques ennemies affichées ; une erreur fatale finit la run. https://www.pocketgamer.com/crunchyroll-shogun-showdown/review
- [25] Matt Thrower, *Hoplite review*, Pocket Gamer, 10 janvier 2014. Déterministe ; niveaux qui tiennent sur l'écran. https://www.pocketgamer.com/hoplite/review/
- [26] Chris Priestman, *Hoplite updated with Challenge Mode*, Pocket Gamer, 18 mai 2015. Défi du jour et défis fixes. https://www.pocketgamer.com/hoplite/hoplite-updated-with-challenge-mode-includes-daily-challenges-for-hardcore-playe
- [27] SuperCheats, *Hoplite achievements and unlockable prayers*, 25 octobre 2017. Chaque prouesse ouvre une prière. https://www.supercheats.com/iphoneipad/hoplite/8570/achievements-and-unlockable-pr/
- [28] Darius Kazemi, *Some Hoplite tips*, Tiny Subversions, 8 mai 2014. Offres fixes par profondeur ; une prière ouverte peut apparaître, sans garantie. https://tinysubversions.com/2014/05/some-hoplite-tips/index.html

**Into the Breach**
- [29] Into the Breach Wiki (Fandom), *Pilots*. Le pilote envoyé dans une nouvelle chronologie garde son expérience. https://intothebreach.fandom.com/wiki/Pilots
- [30] Into the Breach Wiki (Fandom), *Squads*. Une pièce par succès ; escouades de 2 à 4 pièces. https://intothebreach.fandom.com/wiki/Squads
- [31] Alex Wiltshire, *Reimagining failure in strategy game design in Into the Breach*, Game Developer, 28 février 2018. Réseau de 7 points au plus ; mechs réparés. https://www.gamedeveloper.com/design/reimagining-failure-in-strategy-game-design-in-i-into-the-breach-i-
- [32] Steam, forum d'*Into the Breach*, fil « To Start », 22 août 2022. Un joueur ne sent aucun progrès ; on garde le dernier pilote ; en changer remet l'expérience à zéro. https://steamcommunity.com/app/590380/discussions/0/3435703754821007889/

**Desktop Dungeons**
- [33] Desktop Dungeons Wiki (QCF), *Preparations*. Coût ou contrepartie ; casier de 6 places ; 50 pièces de frais à la mort. https://www.qcfdesign.com/wiki/DesktopDungeons/index.php?title=Preparations
- [34] Desktop Dungeons Wiki (QCF), *Shop Spawn*. 7 vetos, dont 4 par défis de classe ; défis du jour sans vetos ni déblocages. http://www.qcfdesign.com/wiki/DesktopDungeons/index.php?title=Shop_Spawn
- [35] Desktop Dungeons Wiki (QCF), page d'accueil. Conçu pour 5 à 15 minutes ; défis de classe. https://www.qcfdesign.com/wiki/DesktopDungeons/index.php?title=Desktop_Dungeons
- [36] Desktop Dungeons Wiki (QCF), *Unlockables*. Sortir vivant suffit ; pas besoin de gagner. https://www.qcfdesign.com/wiki/DesktopDungeons/index.php?title=Unlockables
- [37] Desktop Dungeons Wiki (QCF), *Items*. 74 objets sur 117 vont au casier ; objets de quête ouverts un par un. https://www.qcfdesign.com/wiki/DesktopDungeons/index.php?title=Items
- [38] Nandrew, *My my, how puzzling…*, QCF Design, 17 juin 2011. Énigmes sans hasard ; tutoriels avancés ; facultatives. https://www.qcfdesign.com/?p=504

**Dicey Dungeons, Ballionaire, Nubby's, Cursed to Golf**
- [39] Jason Toro, *Dicey Dungeons review*, Punished Backlog, 17 septembre 2019. Six personnages, six épisodes ; l'épisode qui améliore et maudit. https://punishedbacklog.com/dicey-dungeons-review/
- [40] Wikipédia (anglais), *Dicey Dungeons*. Battre le boss ouvre personnages et épisodes ; chaque épisode est plus dur ; sortie mobile en 2022. https://en.wikipedia.org/wiki/Dicey_Dungeons
- [41] Alex Wiltshire, *Witch craft: how Dicey Dungeons balances chance and predictability*, Game Developer, 19 septembre 2018. Planifier, et garder un hasard juste. https://gamedeveloper.com/design/witch-craft-how-i-dicey-dungeons-i-balances-chance-and-predictability
- [42] Raw Fury, page de *Ballionaire*. Trois anciens, des tribulations, 125 déclencheurs. https://rawfury.com/games/ballionaire/
- [43] Lyle Pendle, *Ballionaire review*, God is a Geek, 10 décembre 2024. Distributeur de déblocages ; difficile de juger un nouveau picot. https://godisageek.com/reviews/ballionaire-review/
- [44] Mike Holmes, *Ballionaire early access review*, Rogueliker, 10 décembre 2024. 9 étapes ; tribut croissant ; fardeaux. https://rogueliker.com/ballionaire-early-access-review/
- [45] Jenni Lada, *Review: Ballionaire is a satisfying numbers go up experience*, Siliconera, 1ᵉʳ janvier 2025. Beaucoup de hasard. https://www.siliconera.com/review-ballionaire-is-a-satisfying-numbers-go-up-experience/
- [46] Steam, page de *Nubby's Number Factory*. Quotas croissants ; plus de 50 objets. https://store.steampowered.com/app/3191030/Nubbys_Number_Factory/
- [47] Wikipédia (anglais), *Nubby's Number Factory*. Étoiles, variantes de départ, épreuves ; sortie mobile le 15 avril 2026. https://en.wikipedia.org/wiki/Nubby%27s_Number_Factory
- [48] Liam Edwards, *Top tips for survival in Cursed to Golf*, Xbox Wire, 19 août 2022. Le par ; le classeur qui survit à la mort ; des runs jetables pour le remplir. https://news.xbox.com/en-us/2022/08/19/top-tips-for-survival-in-cursed-to-golf-on-xbox/

**Puzzle Quest, Peglin, Luck be a Landlord**
- [49] Tracy Erickson, *Puzzle Quest: Challenge of the Warlords review*, Pocket Gamer, 18 avril 2007. Citadelle ; l'expérience reste acquise ; même un héros développé perd. https://www.pocketgamer.com/puzzle-quest-challenge-of-the-warlords/review/
- [50] John Tucker, *Puzzle Quest: Challenge of the Warlords review*, RPGFan, 5 juillet 2010. Aucun combat n'est perdu pour rien. https://www.rpgfan.com/review/puzzle-quest-challenge-of-the-warlords/
- [51] 505 Games, *Puzzle Quest 3 – Citadels*. Bonus de stats pour tous les héros, à partir du niveau 50. https://support.505games.com/hc/en/puzzle-quest-3/articles/citadels-72
- [52] Gedig, *The First Cruciball Levels Are Here! v0.7.20*, itch.io, mai 2022. Une échelle de difficulté ouverte après une run de base. https://gedig.itch.io/peglin/devlog/383097/the-first-cruciball-levels-are-here-v0720
- [53] Steam, forum de *Luck be a Landlord*, 14 et 15 août 2021. Les étages ne débloquent rien ; l'étage atteint reste acquis ; les essences rendent le jeu plus facile. https://steamcommunity.com/app/1404850/discussions/0/5755024051050143249
- [54] Glen Fox, *Luck Be A Landlord Essences*, Gamezebo, 9 janvier 2023. Essences après une victoire à l'étage 6 ou 7 victoires. https://www.gamezebo.com/walkthroughs/luck-be-a-landlord-essences/
- [55] Drecon, *A general guide to Luck be a Landlord*, guide Steam, 2021–2022. Le loyer monte de 25 à plus de 600 ; jetons de retrait. https://steamcommunity.com/sharedfiles/filedetails/?id=2404409704

**Drop Duchy et Tetrogue Dragons**
- [56] Wikipédia (anglais), *Drop Duchy*. Arbre de technologies, plus de 100 missions, mode Ascension ajouté plus tard. https://en.wikipedia.org/wiki/Drop_Duchy
- [57] Stefan L, *Drop Duchy review*, TheSixthAxis, 6 mai 2025. Déblocages ; modificateurs de difficulté. https://www.thesixthaxis.com/2025/05/06/drop-duchy-review/
- [58] Steam, avis les mieux notés de *Drop Duchy*. Dilution du tirage ; demande de bannissement ; quêtes qui nuisent aux runs. https://steamcommunity.com/app/2525310/reviews/?browsefilter=toprated
- [59] MuMuPlayer, *Drop Duchy beginner guide*, 8 septembre 2026. Les défis récompensent chaque tentative. https://www.mumuplayer.com/blog/drop-duchy-beginner-guide.html
- [60] Gaming Gideon, *Tetrogue Dragons Review*, Gideon's Gaming, 4 décembre 2020, mis à jour le 1ᵉʳ mars 2022. Des classes à débloquer ; des boss très durs ; la classe aux capacités déterministes s'en sort le mieux. https://gideonsgaming.com/tetrogue-dragons-review/

**Good Sudoku, Word Play, Letterlike, Blue Prince**
- [61] Brendon Bigley, *Good Sudoku is a roguelike*, Medium, 2020. L'indice explique l'étape suivante ; le savoir est la progression. https://medium.com/from-the-aether/good-sudoku-is-a-roguelike-11dcc2e92baa
- [62] John Voorhees, *Game Day: Good Sudoku*, MacStories. Trois défis par jour, plus durs au fil de la semaine ; un achat intégré. https://www.macstories.net/reviews/game-day-good-sudoku/
- [63] Mark Brown, *How I made Word Play*, Game Maker's Toolkit, 14 juillet 2025. Manches spéciales ; 160 atouts ; les vies renommées en coups ; tests de joueurs. https://gmtk.substack.com/p/how-i-made-word-play
- [64] Mark Brown, *How I coded the perks in my roguelike*, Game Maker's Toolkit, 25 juin 2026. 120 modificateurs ; des atouts à débloquer. https://gmtk.substack.com/p/how-i-coded-the-perks-in-my-roguelike
- [65] GamesPress, *Mobile hit Letterlike brings chart-topping word roguelike to Steam*, mai 2025. Gemmes pour des améliorations permanentes ; sacs et difficultés à débloquer. https://www.gamespress.com/Mobile-Hit-Letterlike-Brings-Chart-Topping-Word-Roguelike-to-Steam
- [66] Mark Brown, *Blue Prince: can a random puzzle game work?*, Game Maker's Toolkit, 8 mai 2025. Le tirage contre l'énigme ; plus de contrôle sur le tirage. https://gmtk.substack.com/p/blue-prince-can-a-random-puzzle-game
- [67] Blue Prince Wiki (Fextralife), *Progression*. Allocation ; pièces ajoutées au tirage ; verger (+20 pas, pas en mode difficile). https://blueprince.wiki.fextralife.com/Progression
- [68] Metacritic, avis des joueurs sur *Blue Prince*. Les améliorations aident, mais lentement. https://www.metacritic.com/game/blue-prince/user-reviews/
- [69] Kevin Thielenhaus, *Blue Prince: how to permanently keep items after calling it a day*, Gameranx, 25 avril 2025. Le vestiaire garde un objet d'un jour à l'autre. https://gameranx.com/features/id/536325/article/blue-prince-how-to-permanently-keep-items-after-calling-it-a-day/

**Hades**
- [70] Inverse, entretien avec Greg Kasavin sur le mode Dieu de *Hades*, 11 août 2021. 20 % de résistance, +2 % par mort, 80 % au plus ; pas de mode facile ordinaire. https://inverse.com/gaming/hades-god-mode-interview

**Les dark patterns**
- [71] José P. Zagal, Staffan Björk, Chris Lewis, *Dark Patterns in the Design of Games*, FDG 2013. Trois familles (temps, argent, capital social) ; le grinding ; le jeu sur rendez-vous ; payer pour passer. https://gup.ub.gu.se/file/101018
- [72] Sam Niknejad et al., *Level Up or Game Over: Exploring How Dark Patterns Shape Mobile Games*, arXiv, décembre 2024. Quatre familles. https://arxiv.org/abs/2412.05039
- [73] Better Internet for Kids (Union européenne), *Dark patterns*. Récompenses quotidiennes, attente, monnaies, coffres. https://better-internet-for-kids.europa.eu/en/dark-patterns
- [74] Clélie Amiot, *Dark patterns*, Virtual Society, 15 mars 2024. Les séries de connexion qui punissent un jour manqué. https://virtualsociety.co/en/devblog/post/darkpatterns
- [75] PRISM (Obscurio), *Les dark patterns*. Grinding, rendez-vous, monnaies ; rien sur l'énergie. https://prism.obscurio.fr/fiche/les-dark-patterns/
- [76] Emerson Veiga et al., *Dark Patterns in Games: An Empirical Study of Their Harmfulness*, ICEIS 2025. Paywall et « payer pour passer », sans jeu nommé. https://www.scitepress.org/Papers/2025/133658/133658.pdf
- [77] Josh Bycer, *The procession of progression in game design*, Game Developer, 23 mai 2013. Les déblocages de *The Binding of Isaac* ; rien sur une rampe qui plafonne. https://www.gamedeveloper.com/design/the-procession-of-progression-in-game-design

**Ce que j'ai trouvé sans l'ouvrir, et donc pas utilisé.** Les résultats de recherche donnaient aussi : le nombre exact de mises de *Balatro*, le nombre d'étages de *Luck be a Landlord*, et l'absence de publicité de *Nubby's* sur mobile. Je ne les cite pas.
