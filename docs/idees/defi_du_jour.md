# Le défi du jour (v0.7)

Spécification écrite avant le code, comme le demande `docs/v1.0.md` §2. L'idée vient de C16
(`docs/idees/recherche_claude.md`) ; le cadre, de `docs/v1.0.md` §2.4. Écrite le 01/12/2026, sur la v0.6.0.
Les quatre questions qui changent la façon de jouer sont posées à Guillaume (§9). Chaque réponse se règle par
une constante. Le reste est tranché ici, avec sa raison.

**En bref.**
- **Un niveau par jour, le même pour tous**, en natif comme sur le web. Il ne dépend que de la date.
  - Le n° 1 est le mardi 1er décembre 2026.
  - Le défi s'ouvre après 10 victoires.
- **Le niveau** : un niveau normal de l'infini Difficile (grille 6×8, 5 couleurs), plus 1 ou 2 modificateurs.
  - Chaque modificateur est un compromis : « Une place de plus, mais une couleur de plus. »
  - En semaine, un modificateur ; le samedi et le dimanche, deux.
  - Aucun modificateur ne revient deux jours de suite.
- **Essais illimités.** Le jeu note le nombre d'essais, la réussite au premier essai et les étoiles.
- **Une archive** : un calendrier où chaque jour passé se rejoue, avec les jours réussis.
- **Un partage sans rien dévoiler** : un bouton copie « Bouchon ! Défi n° 12 · 12 décembre 2026 / ★★☆ en 3 essais ».
- **La base de la future Tournée du jour** : même date, même graine, même calendrier (§10).

## 1. Le jour et sa graine

- **Le numéro du jour.** Le jeu compte les jours depuis le 1er décembre 2026, qui est le défi n° 1.
  - Le calcul se fait en nombres entiers, du calendrier civil au numéro et retour, années bissextiles comprises.
  - Le jour de la semaine se déduit du numéro.
- **La date** est celle du téléphone, à l'heure locale, si Guillaume suit la recommandation (question 1, §9).
- **La graine** : `graine(jour, index)`, un mélange 64 bits d'un sel propre au défi, de `DEFI_VERSION`, du jour
  et d'un index.
  - L'index 0 est le défi.
  - Les index 1 à 8 sont réservés à la Tournée du jour (§10).
  - Ce n'est pas `endless_seed` : sinon le défi serait simplement le niveau n de l'infini Difficile.
- **Le défi ne dépend que de la date et de `DEFI_VERSION`.** Rien d'autre n'y entre :
  - ni la sauvegarde ;
  - ni la difficulté choisie dans le menu ;
  - ni les mécaniques déjà vues, ni la langue.

  C16 parlait de modificateurs « pris parmi les mécaniques débloquées ». Ce n'est pas retenu : deux joueurs
  n'auraient plus le même niveau. Un joueur qui découvre une mécanique dans le défi a le message de présentation
  habituel, comme dans l'infini.
- **L'horloge.**
  - Un jour à venir ne se joue jamais.
  - Si l'horloge recule, les résultats restent, et les jours devenus « à venir » se referment.
  - Avant le 1er décembre 2026, le jeu montre le n° 1.
  - Il n'y a aucune parade contre une horloge avancée à la main : c'est un jeu personnel.

## 2. Le même niveau partout

- **Pourquoi c'est déjà vrai.** Le générateur ne dépend que de `(paramètres, graine)` (`src/gen.rs`, en tête) :
  - `Rng` (SplitMix64) ne fait que des opérations entières ;
  - il n'y a que des opérations `f32` de base, sans `sin` ni `powf` ;
  - les budgets se comptent en nœuds, jamais en temps ;
  - aucune table de hachage n'est parcourue, et `macroquad::rand` n'y entre pas.

  En v0.3.1, 200 niveaux générés en natif et en WASM ont donné la même empreinte (`roguelike/faisabilite.md`, §4).
- **Ce que la v0.7 prouve.**
  1. **Un test** fige l'empreinte des 396 défis du 01/12/2026 au 31/12/2027, niveaux à banc compris. L'empreinte
     de l'infini, elle, saute les niveaux à banc.
  2. **Une vérification WASM.** Un exemple calcule cette empreinte et l'exporte. On le compile pour
     `wasm32-unknown-unknown` et on le lance sous Node, comme l'étude de faisabilité (annexe, point 7). Le résultat
     doit être celui du natif.
  3. **Dans le jeu**, un code court du niveau (4 caractères, tirés de l'empreinte de son JSON) s'affiche sur
     l'écran de victoire et dans le texte de partage. Deux joueurs voient ainsi qu'ils ont joué le même niveau.
     Guillaume peut aussi le comparer entre le web et son téléphone.
- **Ce qui est gelé** (question 2, §9). Le test protège tout ce qui fait le niveau :
  - `gen.rs` (rampe, bandes, plan, tentatives) ;
  - `solver.rs` (recherche, joueurs simulés) ;
  - `logic.rs` (validation, rejeu) ;
  - `rng.rs`.

  Toute retouche qui change un défi fait échouer le test.

## 3. Le niveau

- **La forme** est celle du niveau 22 de l'infini Difficile :
  - progression 0,825 ;
  - grille 6×8, 5 couleurs, environ 24 véhicules ;
  - 5 places ouvertes, `tightness` 0,91 ;
  - l'anticipateur doit gagner de 39 à 59 % de ses parties.
- **Pourquoi le 22.**
  - C'est un niveau normal : ni un pic, ni une respiration, ni un niveau qui présente une mécanique (11, 21, 31),
    ni une grande grille 8×10.
    - Une respiration fausserait la difficulté : la Tournée gagne près de 20 points de réussite avec des
      respirations (`roguelike/plan.md`, §5.1).
  - Il se joue en quelques minutes sur un téléphone. Le plateau de la rampe (7×9, 6 couleurs) est plus long.
  - Le défi a la même difficulté chaque jour. Elle vient de la bande visée du générateur, pas des modificateurs
    (`roguelike/plan.md`, §4.3) : une contrainte passée avant la génération change le genre du niveau, presque pas
    sa difficulté (mesuré, `faisabilite.md`, §2).
  - C'est le 4ᵉ échelon de la rampe de la Tournée (7, 12, 17, 22…).
- **Les mécaniques du niveau 22** (groupes, deux garages) sont retirées. Les mécaniques du défi viennent
  seulement des modificateurs, au plus deux par niveau, garages compris (la règle de l'infini).
- **Les places cadenassées** : 2 si les bonus forts sont permis (question 4), aucune sinon. Une place qu'aucun
  bonus ne peut ouvrir ne servirait à rien.
- **Relire le niveau livré.** Après `generate`, on vérifie :
  - aucun assouplissement (`GenInfo.stage` = 0) ;
  - ce que les modificateurs annoncent est là : nombre de garages, banc gardé, nombre de barrières, couleurs
    groupées ;
  - au plus deux mécaniques.

  Sinon, on prend la graine suivante (`graine(jour, 0)` mélangée à k = 1, 2…, au plus 8 fois). Les modificateurs
  ne changent jamais : on change la graine, pas la règle. Au-delà de la période testée, si aucune des 8 graines
  ne convient, le jeu garde la première prouvée.
- **Joué en Difficile**, quelle que soit la difficulté choisie dans le menu. `Play` reçoit `Skill::Hard` : le
  prix de « Reprendre là » et les seuils du coup de pouce suivent la difficulté.
- **Le défi s'ouvre après 10 victoires** (compteur `wins`).
  - Avant, son bouton porte un cadenas et « 10 victoires », comme l'Expert porte ses étoiles.
  - Raison : un niveau Difficile, qui peut avoir le banc ou des barrières, est trop rude pour un premier soir.
- **Le temps de calcul.** Le niveau est généré quand on touche « Jouer ».
  - Une image « Préparation du défi… » s'affiche d'abord. On compte de 0,05 à 0,7 s sur un téléphone d'entrée de
    gamme : c'est une estimation, pas une mesure (`faisabilite.md`, §1).
  - Le calendrier et les cartes ne génèrent jamais de niveau : les modificateurs se calculent sans lui.

## 4. Les modificateurs

- **Un plus, mais un moins.** Chaque modificateur se lit comme un compromis. Les défis quotidiens de *Slay the Spire*
  ont été réécrits ainsi, pour offrir des compromis plutôt que des punitions (`recherche_claude.md`, C16 et [S11]).
  - Le « mais » dit ce qui change en face. La difficulté, elle, reste celle de la bande (§3).
- **Tous sont de la famille (a)** (`roguelike/plan.md`, §4.2). Ils sont passés au générateur avant la génération.
  Le niveau est donc prouvé gagnable avec eux, sans aucun bonus, et rien n'est à reprouver.

| # | Texte | Ce qui change dans les paramètres | Touche |
|---|---|---|---|
| 1 | Une place de plus, mais une couleur de plus. | 6 places ouvertes ; couleurs + 1 | places, couleurs |
| 2 | Le banc, mais une place de moins. | banc ; 4 places ouvertes | places, mécanique |
| 3 | Des barrières qui se lèvent vite, mais il y en a deux. | 2 barrières, k = 1 | mécanique |
| 4 | Une couleur de moins, mais des groupes de voyageurs. | couleurs − 1 ; 2 couleurs groupées | couleurs, mécanique |
| 5 | Pas de bus, mais trois garages. | camionnettes seulement ; 3 garages de 3 voitures | véhicules, mécanique |
| 6 | Moins de véhicules, mais des bus partout. | 60 % de véhicules longs, dont 80 % de bus | véhicules |
| 7 | Que des voitures, mais une couleur de plus. | aucun véhicule long ; couleurs + 1 | véhicules, couleurs |
| 8 | Un grand parking, mais plus de véhicules. | grille 8×10, densité 0,6 | grille |
| 9 | Un petit parking, mais plein à craquer. | grille 5×7, densité 0,85 | grille |

- **Ce qui ne va pas ensemble.** Deux modificateurs qui touchent la même chose ne se combinent pas : 1 et 2 ; 1, 4
  et 7 (les couleurs) ; 5, 6 et 7 (les véhicules) ; 8 et 9.
  - 5 et 9 non plus : un petit parking perdrait ses garages.
  - Deux modificateurs portent au plus deux mécaniques : la règle de l'infini tient d'elle-même.
- **Le calendrier des modificateurs.** Chaque semaine, du lundi au dimanche, prend les 9 modificateurs dans un ordre
  tiré du numéro de la semaine :
  - un par jour du lundi au vendredi ;
  - deux le samedi, deux le dimanche.

  Le lundi ne reprend aucun des deux du dimanche d'avant. Les paires du week-end sont compatibles. Aucun
  modificateur ne revient donc deux jours de suite, ni dans la même semaine.
  - C'est un calcul fermé sur le numéro du jour, sans récurrence sur la veille ni sur ce qui a été joué.
  - Un test le vérifie sur toute la période, et pour toutes les semaines possibles.
  - Plus de 9 modificateurs, plus tard : chaque semaine en prendrait 9.
- **Pourquoi deux le week-end** : on a plus de temps, et la semaine prend un rythme.
- **Écarté : la file cachée.** L'exemple de C16, « + 1 place, mais file visible sur 6 », cache une partie de la
  file.
  - Le jeu ne cache rien (règle de la v0.1 ; `roguelike/plan.md`, §4.1 et §5.18).
  - Les joueurs simulés lisent toute la file : la mesure ne vaudrait plus.
  - Une défaite deviendrait « il fallait deviner ».
- **À mesurer en v0.7, avant de garder un modificateur.** Pour chacun, sur les 396 jours :
  - la part gagnée par l'anticipateur ;
  - le nombre de graines essayées ;
  - le temps de génération.

  Un modificateur hors bande se règle ou s'écarte. Points à surveiller :
  - le n° 1 : avec 6 places ouvertes, le générateur sort de ses réglages, et la pénalité dépasse 0 dans 49 % des
    niveaux (mesuré, `faisabilite.md`, §1) ;
  - le n° 9, une densité que l'infini n'a jamais demandée.

## 5. Les essais, la réussite et les étoiles

- **Un essai commence au premier coup** : toucher un véhicule, asseoir la tête de file ou prendre un bonus.
  - Il s'écrit dans la sauvegarde à ce moment-là. Fermer l'appli avant de perdre ne rend donc pas un premier
    essai gratuit.
  - Ouvrir le défi et revenir au menu sans jouer ne compte pas.
- **Ce qui finit un essai** : une défaite, « Recommencer » après au moins un coup, ou quitter la partie après au
  moins un coup.
- **Annuler** reste dans le même essai. **« Reprendre là »** suit une défaite, qui a fini l'essai : il en commence
  un nouveau.
- **Réussi au premier essai** : gagné pendant l'essai n° 1, sans défaite.
- **Après la première victoire du jour**, les parties suivantes sont de l'entraînement.
  - Le nombre d'essais ne bouge plus.
  - Les étoiles peuvent encore s'améliorer.
- **Le coup de pouce gradué** suit les essais perdus de ce jour, gardés dans la sauvegarde. En Difficile, il vient
  à partir du 5ᵉ essai. Il ne change ni les étoiles ni le premier essai : à ce moment-là, le premier essai est
  déjà passé.
- **Les étoiles** : leur nombre est la question 3. La mécanique est tranchée :
  - **seule l'amélioration paie**, une fois par date, comme en campagne. Sans cette règle, les essais illimités et
    l'archive paieraient à chaque victoire, ce que fait `endless_won` ;
  - elles vont au porte-monnaie **et** au total gagné. Le défi est un niveau Difficile comme un autre ; c'est la
    Tournée qui gardera ses étoiles hors du total qui ouvre l'Expert ;
  - **`record_win` est appelé à chaque victoire**, comme en campagne et dans l'infini, Rejouer compris. Rien de
    neuf à exploiter : rejouer un niveau de campagne paie déjà de la même façon.
- **Bonus et indice** : question 4.
- **Ce qui est noté pour chaque date** :
  - les essais commencés ;
  - l'essai de la première victoire (0 tant que le jour n'est pas réussi) ;
  - les étoiles de la première victoire, et les meilleures ;
  - les aides de la première victoire : Annuler ou « Reprendre là », l'indice, un bonus fort ;
  - la `DEFI_VERSION` du niveau joué.

## 6. L'archive et le calendrier

- **Dans le menu**, la colonne est pleine. La ligne « Infini » se coupe en deux boutons de même hauteur :
  - « Infini », avec son niveau en sous-titre ;
  - « Défi du jour », avec son état : « À jouer », « 2 essais » ou les étoiles du jour.

  À revoir à l'arrivée de la Tournée, qui visait cette même ligne (`roguelike/plan.md`, §4.4).
- **L'écran du défi.**
  - **En haut, la carte du jour choisi** (aujourd'hui par défaut) :
    - son numéro et sa date ;
    - ses modificateurs, chacun avec son icône et son texte ;
    - son état ;
    - « Jouer », et « Partager » s'il est réussi.
  - **Dessous, le calendrier du mois** : 7 colonnes, du lundi au dimanche, et des flèches pour changer de mois,
    de décembre 2026 au mois en cours.
  - **Sous la grille** : « 12 défis réussis en décembre ».
  - Toucher un jour passé le met dans la carte.
  - Pas de série de jours consécutifs : une série punit le jour manqué, et l'archive ne la réparerait pas. Le
    compte du mois la remplace.

| Jour | Ce qu'on voit (sans compter la couleur) |
|---|---|
| à venir | le chiffre seul, pâle, sans bouton |
| pas encore joué | un bouton avec le chiffre |
| essayé, pas réussi | le chiffre et un petit cercle vide |
| réussi | le chiffre, une coche et ses étoiles (1 à 3) |
| réussi au premier essai | en plus, une médaille marquée « 1 » |
| aujourd'hui | un cadre épais autour du bouton |

- **Lecture sans la couleur** (`docs/v1.0.md`, §3) : en plus du calendrier, chaque modificateur a sa propre icône
  (place, banc, barrière, groupe, garage, bus, voiture, grand et petit parking), à côté de son texte.

- **L'écran de victoire du défi** : « Partager », « Calendrier » et « Rejouer ». La défaite reste celle de partout.
- **La première visite** : une carte explique le défi.
  > « Un niveau par jour, le même pour tout le monde. Essais illimités : on note ton premier essai. »
- **Le bouton Retour.** Les deux écrans ont un bouton « Retour » visible.
  - Le bouton Retour d'Android n'est géré sur aucun écran aujourd'hui. C'est le point 7 de la check-list (§4 de
    `docs/v1.0.md`), pour la 0.9.
- **Les mois et les jours** : 12 noms de mois et 7 initiales de jours, dans les six langues. Un calendrier sans le
  nom du mois se lit mal, et ces mots sont faciles à relire.

## 7. Le partage

- **Le texte** (en français ; traduit dans la langue du joueur) :

  ```
  Bouchon ! Défi n° 12 · 12 décembre 2026 · a3f9
  ★★☆ en 3 essais
  https://guiwald.github.io/bouchon/
  ```

  Au premier essai, la deuxième ligne devient « ★★★ du premier coup ».
- **Rien n'y dévoile le niveau** : ni la grille, ni les couleurs, ni les coups, ni le par. Seulement :
  - le numéro et la date ;
  - le code du niveau (§2) ;
  - les étoiles ;
  - les essais.
- **Le résultat partagé est celui de la première victoire**, le résultat officiel. Les étoiles gagnées ensuite, à
  l'entraînement, s'affichent dans le calendrier.
- **On partage un jour réussi** : depuis l'écran de victoire, ou depuis la carte d'un jour réussi.
- **Seulement des caractères du plan de base** (★, ☆, ·), pas d'émoji.
  - Sur Android, la copie passe par `NewStringUTF`, qui attend de l'UTF-8 modifié.
  - Un émoji hors du plan de base y serait mal lu.
- **La copie, selon la plateforme.**
  - **Android** : `clipboard_set` de miniquad appelle `setClipboardText` de l'activité. La méthode existe dans le
    `MainActivity.java` de miniquad 0.4.11, que cargo-quad-apk compile. C'est à vérifier sur émulateur.
  - **Ordinateur** : `clipboard_set` de miniquad.
  - **Web** : le `clipboard_set` de miniquad ne copie pas. Il garde le texte pour un Ctrl+C du navigateur.
    - Il faut donc un import de plus dans `web/bouchon_storage.js`, qui appelle `navigator.clipboard.writeText`
      juste après le toucher.
    - Safari est le plus strict sur ce point : à essayer.
- **Le secours** : après « Partager », un panneau montre toujours le texte. « Copié ! » s'y affiche quand la
  plateforme a pu copier. Si la copie échoue, on peut encore le lire ou en faire une capture.

## 8. La sauvegarde

- **Les résultats vont dans `SaveData`**, un champ `defi` (`#[nserde(default)]`), une petite entrée par date jouée.
  - Ils s'écrivent dans le même `store()` que les étoiles : une victoire et ce qu'elle paie ne peuvent pas se
    séparer si l'appli est tuée entre les deux.
  - Une ancienne version qui réécrirait la sauvegarde perdrait ce champ. Mais Android refuse d'installer une
    version plus ancienne par-dessus, et le web n'a qu'une version : ce retour en arrière n'arrive pas.
- **Les niveaux eux-mêmes**, si la réponse à la question 2 les garde, vont sous une clé à part,
  `bouchon_defi_niveaux_v1`. Environ 1,3 Ko par niveau ne doit pas alourdir chaque `store()`.
- **Une sauvegarde de la v0.6.0 se charge sans rien perdre.** Une sauvegarde témoin, `testdata/save_v0.6.0.json`,
  est produite par le code de la v0.6.0 (commit `b24f6d2`), avec un test comme ceux de la v0.4.2 et de la v0.5.0
  (`testdata/README.md`).

## 9. Les questions posées à Guillaume

Posées le 01/12/2026, en un seul lot.

| Question | Recommandation | Constante |
|---|---|---|
| 1. La date : locale ou universelle ? | **locale** | `DEFI_LOCAL_DATE` |
| 2. Un générateur qui évolue : comment figer le défi ? | **figer par un test** | `DEFI_VERSION`, `DEFI_KEEP_LEVELS` |
| 3. Les étoiles : combien ? | **jusqu'à 4 par jour** : 1 à 3 comme en campagne, + 1 au premier essai | `DEFI_FIRST_TRY_STARS` |
| 4. Les bonus, Mélanger, la Grue et l'indice dans le défi ? | **Annuler et l'indice oui ; + Place, Aimant, Grue, Mélanger non** | `DEFI_BOOSTERS` |

**Question 1 : la date.**
- **Locale** : le défi change à minuit chez le joueur, et le calendrier suit celui du téléphone. Une même date
  donne le même niveau partout.
  - Il faut l'heure locale sur trois plateformes :
    - `localtime_r` sur Android et sur ordinateur (`libc` est déjà dans `Cargo.lock`) ;
    - un import JS de plus sur le web.
  - Le risque : un navigateur qui garde l'ancien JS en cache avec le nouveau WASM refuse de charger le jeu, jusqu'à
    un rechargement. C'est déjà arrivé à chaque import ajouté (`bouchon_vibrate`, v0.4.2).
- **Universelle** : rien à écrire (`miniquad::date::now`). Mais en Espagne, le défi change à 1 h du matin l'hiver
  et à 2 h l'été. Entre minuit et cette heure-là, le jeu montre encore le défi de la veille.

**Question 2 : figer le défi.**
- **Figer par un test** (recommandé) : le défi se calcule toujours par le générateur du jeu. Le test du §2 fige
  l'empreinte des 396 défis.
  - Une retouche du générateur, du solveur ou des joueurs simulés qui changerait un défi fait échouer le test. On la
    refait sans toucher au défi, ou l'on monte `DEFI_VERSION`.
  - Monter `DEFI_VERSION` change tous les défis, passés compris. Les résultats déjà notés restent ; rejouer un jour
    de l'archive donne alors le nouveau niveau.
  - C'est déjà ainsi que sont figés l'infini (`ENDLESS_WITHOUT_BENCH`) et la campagne (`CAMPAIGN_VERSION`).
  - Le partage montre le code du niveau : deux versions qui différeraient se verraient.
- **Garder les niveaux joués dans la sauvegarde** : un jour commencé garde son niveau, même après une mise à jour.
  - Mais les jours de l'archive jamais ouverts changeraient quand même.
  - Et rien ne garantit le même niveau qu'un ami qui a une autre version. Le web se met à jour tout de suite, l'APK
    non.
- **Les deux** : le plus sûr pour les essais en cours, au prix d'environ 1,3 Ko par jour commencé.
- **Écarté : copier le générateur dans un module gelé.** Il faudrait geler `gen.rs`, `solver.rs` et une partie de
  `logic.rs`, soit près de 4 000 lignes.
- **Écarté : embarquer les niveaux** comme la campagne. Cela ferait environ 500 Ko de JSON par an, et une version
  à publier chaque année.

**Question 3 : les étoiles.**
- **Recommandé : jusqu'à 4 par jour.**
  - De 1 à 3 selon la partie, comme un niveau de campagne : le par, sans bonus, sans annulation.
  - **+ 1 pour la réussite au premier essai.**
  - Seule l'amélioration paie (§5). Les jours de l'archive paient pareil : on peut rattraper un jour manqué.
- Pourquoi : c'est l'échelle d'un niveau de campagne. Et le premier essai, l'essai officiel, rapporte quelque chose.
- **Les autres choix** :
  - 1 à 3 seulement ;
  - double le jour même (jusqu'à 6, l'archive à 3) : pousse à jouer chaque jour, mais punit un jour manqué ;
  - aucune : le défi pour l'honneur et le calendrier.

**Question 4 : les bonus et l'indice.**
- **Recommandé : Annuler et l'indice du siège perdu, pas les quatre autres.**
  - Annuler (avec « Reprendre là ») et l'indice plafonnent à ★★. Ils ne changent pas le niveau.
  - + Place, l'Aimant, la Grue et Mélanger changent l'état du niveau. Avec eux, « réussi » ne voudrait plus dire la
    même chose d'un joueur à l'autre.
  - Les essais illimités et le coup de pouce font que personne ne reste coincé.
  - La réserve de Guillaume ne s'use pas sur le défi.
  - Le bouton de secours ne propose alors qu'Annuler.
- **Comme partout** : sa réserve et tous ses bonus, avec les règles d'étoiles habituelles (★ après un bonus fort).
  Le partage reste comparable par les étoiles, mais deux « réussi » ne pèsent plus pareil.
- **Défi nu** : rien, pas même Annuler ni l'indice. C'est le plus pur et le plus rude. La Tournée du jour sera nue
  de cette façon.
- **Plus tard, avec la Tournée** : une réserve du jour, la même pour tous (la brique B5). C'est trop gros pour la v0.7.

## 10. Ce que la Tournée du jour reprendra

La Tournée du jour vient après la 1.0 (`roguelike/plan.md`, §3.5 et §7.7) : 5 niveaux à graine du jour, toujours
joués sans équipement, et un premier essai officiel. Elle reprendra :

- **Le module `src/defi.rs`**, dans la bibliothèque et sans rendu :
  - la date et son numéro ;
  - l'heure locale ;
  - `graine(jour, index)`, avec l'index 0 pour le défi et les index 1 à 8 pour ses niveaux ;
  - `DEFI_VERSION`, commune : la monter change les deux.
- **Relire le niveau livré et prendre la graine suivante** (§3), la brique B2 de la Tournée. Elle sert aussi pour
  ses garages perdus et ses bancs retirés.
- **Le test d'empreinte et la vérification WASM** (§2), étendus à ses niveaux. C'est sa condition de passage : « la
  même empreinte sur 60 dates ».
- **Les essais et le premier essai officiel** (§5) : la même règle, écrite au même moment.
- **Les aides notées avec chaque résultat** (§5) : elle compare des parties nues.
- **L'écran du défi** : une seconde carte et une seconde marque par jour dans le calendrier.
- **Le texte de partage** : une ligne de plus.
- **Ce qu'elle ne reprend pas** : les modificateurs. Ses rues et ses quartiers en tiennent lieu. Le calendrier
  hebdomadaire (§4) peut servir de modèle pour varier ses quartiers.

## 11. Pour le code (second temps)

- **Fichiers.**
  - `src/defi.rs` : nouveau, dans la bibliothèque. Il porte la date, la graine, les modificateurs, les paramètres,
    le niveau relu et l'empreinte.
  - `src/gen.rs` : une fonction publique de paramètres. `endless_params` ne change pas.
  - `src/play.rs` : `PlayKind::Defi(jour)`, les essais, l'écran de victoire, les bonus permis.
  - `src/main.rs` : l'écran du défi, le menu, la préparation.
  - `src/save.rs` et `src/i18n.rs`.
  - `web/bouchon_storage.js` : la date locale et la copie.
  - `README.md` et `docs/v1.0.md`.
- **Les tests.**
  - `save.rs`, `i18n.rs` et `play.rs` sont dans le binaire : `cargo test --lib` ne lance pas leurs tests. Il faut
    aussi `cargo test --release` pour le binaire.
  - Le test des 396 jours part d'une date fixe, jamais de « maintenant ». Il vérifie pour chaque jour :
    - le niveau est valide, prouvé par le solveur et rejoué gagnant dans le moteur ;
    - le niveau a ses modificateurs, avec au plus deux mécaniques ;
    - aucun modificateur ne revient deux jours de suite ;
    - l'empreinte de la période est celle qui est figée.
  - D'autres tests :
    - la date : années bissextiles, jour de la semaine, numéro et retour ;
    - le texte de partage : rien que des caractères du plan de base, et rien du niveau ;
    - les essais : un essai écrit au premier coup, le premier essai, l'amélioration seule payée.
- **La sauvegarde témoin de la v0.6.0** se produit avant de toucher à `save.rs`, par le code du commit `b24f6d2`,
  dans une copie jetable (méthode de `testdata/README.md`).
- **Taille** : M.
