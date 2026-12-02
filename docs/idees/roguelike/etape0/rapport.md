# Étape 0 de la Tournée : les mesures refaites sur la 1.0

Le 01/12/2026, sur le code de la **v0.9.0**, la candidate 1.0 (commit `46305f5`, code identique au tag `v0.9.0`). Le plan (`../plan.md`, §7.2) demande de refaire sur la 1.0 les mesures prises sur la v0.3.1 et la v0.3.2, avant d'écrire la moindre ligne de la Tournée. Ce document les donne ; le plan est mis à jour.

**Comment lire les chiffres.** Comme dans `../meta/mesures.md` : **(mesuré)** vient des bots ; **(mesuré + calcul)** recompose une run niveau par niveau ; **[estimation]**, personne ne l'a mesuré. Mac M1 Max, 10 cœurs. Le 01/12, la machine était très chargée par d'autres travaux (charge moyenne de 300 à 500) ; **les temps du §3 ont été refaits la nuit du 02/12, sur une machine au repos** (charge de 10 à 16).

## En bref

| Ce que demande l'étape 0 | Résultat | Cible du plan |
|---|---|---|
| Preuve aux réglages de la run | **100 %** : 3 000 niveaux sur un seul fil, et les 32 000 niveaux générés pour la base (56 000 mesures, toutes variantes) | 100 % sur 3 000 générations : **tenue** |
| Niveaux de secours | **0**, et aucun paramètre assoupli | 0 : **tenue** |
| Temps de génération sur ordinateur | p50 **21 ms**, p95 **40 ms**, max **53 ms**, un fil, machine au repos | p95 ≤ 50 ms : **tenue** |
| Temps sur téléphone | **estimé** : p50 vers 0,07 s, p95 vers 0,14 s, pire cas vers 0,2 s sur un téléphone d'entrée de gamme ; 1,5 fois plus dans le navigateur | « Si le p95 dépasse 0,3 s » : sans doute non ; à mesurer sur le téléphone (B11) |
| La table des runs, l'effet d'une place | presque les mêmes chiffres qu'en v0.3.1 (§2) | refaites |
| La base de la Tournée | **46,6 % ± 0,5** de runs gagnées (49,6 % en v0.3.2) : le 7ᵉ niveau a maintenant un banc. Décidé le 02/12 : pas de banc dans la Tournée (§1) | entre 45 % et 55 % : **tenue** |
| Grue et Mélanger relus par le solveur | **oui** : `Model::from_state` relit la couleur de chaque véhicule, et 26 295 solutions trouvées après un bonus se rejouent et gagnent dans le moteur | à vérifier : **vérifié** (les cas « prouvés perdus » reposent sur la lecture du code) |
| Lectures de la réserve globale dans `play.rs` | **13 lignes** (13 en v0.3.1), pour 5 bonus | à compter : la brique B5 reste M |
| Le banc dans le mode infini | **oui** depuis la v0.5.0 : en Difficile, le 7ᵉ niveau de la Tournée a un banc (374 sur 375) | à savoir : **oui** |

## 1. La base de la Tournée

Le protocole de `../meta/mesures.md` (§1), refait à l'identique : 1 000 runs de 8 niveaux, rampe 7 + 5i du mode infini Difficile, bande 0,70–0,80, `tier` 0, mêmes graines, 200 parties de l'anticipateur par niveau et par variante. 56 000 mesures (`outils/resultats_base_v0.9.txt`).

| | v0.3.2 | **v0.9.0** |
|---|---|---|
| Réussite de run, 3 klaxons | 49,6 % ± 0,4 | **46,6 % ± 0,5** |
| 4 klaxons ; 5 klaxons | 66 % ; 78,5 % | 62,7 % ; 74,7 % |
| Un joker vaut un klaxon | exactement | exactement |
| Une place une fois, à la 1ʳᵉ défaite (la Dépanneuse) | +5,3 | **+5,4** |
| Une place sur tous les niveaux | +34,3 | +35,5 |
| Une couleur de moins, bande + 0,1, sur un niveau | +3 | +2,7 |
| La méta moyenne ; la méta pleine | 82 % ; 99 % | 78,7 % ; 98,2 % |
| Anticipateur moyen par niveau | 0,76 | 0,753 |
| Niveaux dans la bande 0,70–0,80 | 27 % | 26 % |

(mesuré, puis mesuré + calcul)

**Ce qui a changé : le banc.** Le 7ᵉ niveau de la Tournée (n = 37) est un niveau à banc depuis la v0.5.0. Il garde ses groupes et perd son garage (31,8 véhicules au lieu de 33,7). L'anticipateur y gagne **0,655** de ses parties, contre 0,704 en v0.3.2 : c'est le niveau le plus dur de la run, sous la bande visée, et 13,3 % des runs y meurent. Les sept autres niveaux sont ceux de la v0.4.2, comme le promet la v0.5.0 : mêmes taux à 0,01 près dans l'étude de la variété (§6). Le banc ne durcit pas tous les quartiers : il pèse là où il s'ajoute aux groupes (§6).

**Ce que ça change.** La base reste dans la cible de l'étape 1 (45 à 55 %). Mais le 7ᵉ niveau devient un pic qu'on n'a pas voulu. Trois parades :
- (a) **pas de banc sur la rampe de la Tournée** tant que le quartier Arrêt de car n'existe pas : le 7ᵉ niveau redevient celui de la v0.4.2 (des groupes et un garage), et la base celle de la v0.3.2, mesurée (49,6 %), à condition que les paramètres de la run calculent ce niveau sans banc, garage compris [à vérifier en codant B2]. Le banc reste un décor, comme le prévoit le plan (§5.17, question 8, encore ouverte) ;
- (b) relever d'environ 0,05 la bande des niveaux à banc [estimation, non mesuré] ;
- (c) garder ce pic et l'annoncer.

**Décidé par Guillaume le 02/12/2026 : (a).** Pas de banc dans la Tournée tant que le quartier Arrêt de car n'existe pas. Elle ne change rien qu'on n'ait mesuré ; reste à vérifier, en codant B2, que le 7ᵉ niveau retrouve son garage.

## 2. La table des runs et l'effet d'une place

Le protocole de `../faisabilite.md` (§2 et §3) : 40 runs de 10 niveaux de la rampe du mode infini (n = 6, 10, …, 42), avec ses propres bandes, l'anticipateur sur 40 parties par niveau. Les graines diffèrent de celles de la v0.3.1 (`outils/resultats_generation.txt`).

| | Difficile, v0.3.1 | **Difficile, v0.9.0** | Expert, v0.3.1 | **Expert, v0.9.0** |
|---|---|---|---|---|
| Anticipateur par niveau | 0,59 | **0,59** | 0,34 | **0,33** |
| Le même niveau, +1 place ouverte | 0,81 | **0,82** | 0,71 | **0,70** |
| Une place de moins, niveau regénéré | 0,53 | **0,52** | 0,30 | **0,29** |
| Run de 10 niveaux, 2 échecs permis | 3,9 % | **3,9 %** | 0,0 % | **0,0 %** |
| La même, +1 place partout | 47,7 % | **48,8 %** | 22,0 % | **19,9 %** |
| 5 échecs permis : base ; +1 place | 18,2 % ; 81,4 % | **19,5 % ; 80,0 %** | 0,4 % ; 57,2 % | **0,3 % ; 51,4 %** |

(mesuré, puis calcul)

**Les trois faits du plan tiennent** (§4.3) : le générateur recale une contrainte posée avant la génération (une place de moins ne coûte que 0,07 et 0,04) ; aux taux du mode infini, une run est presque ingagnable ; une place de plus pèse énormément.

## 3. La génération et la preuve

3 000 niveaux de la Tournée (375 runs de 8 niveaux, réglages de la run), générés et prouvés **sur un seul fil** : deux fois le 01/12 sous forte charge, puis trois fois la nuit du 02/12 sur une machine au repos.

| | 01/12, premier passage | 01/12, second passage | **Nuit du 02/12, trois passages** |
|---|---|---|---|
| Charge de la machine | 390 à 470 | 290 à 380 | **9,6 à 16,3** |
| Temps réel ; temps processeur | – | 73,6 s ; 59,7 s | **62,5 à 63,8 s ; 62,3 à 63,0 s** |
| Génération : p50 ; p95 ; max | 23,7 ms ; 71,3 ms ; 300 ms | 22,5 ms ; 53,0 ms ; 335 ms | **20,7 à 21,0 ms ; 39,5 à 40,0 ms ; 49 à 53 ms** |
| Niveaux les plus lents (p95) | le 7ᵉ, à banc : 96,5 ms | – | le 5ᵉ, le 7ᵉ (à banc), le 6ᵉ et le 8ᵉ : 41 à 42 ms |
| Étapes du générateur | 3 000 « demandée », 0 assoupli, 0 secours | idem | idem |
| Preuve à 300 000 nœuds | 3 000 gagnables, 0 perdu, 0 inconnu | idem | idem |

(mesuré ; `outils/resultats_generation.txt`)

- **Au repos, la cible est tenue.** Le temps réel égale le temps processeur à 1 % près : rien n'attend. Le p95 est de 40 ms, sous les 50 ms du plan, et les trois passages concordent à 0,5 ms près. L'estimation du 01/12 (vers 43 ms) était juste ; les pires cas de 0,3 s venaient de la charge.
- **La v0.3.1** donnait 7 à 48 ms selon la configuration (`../faisabilite.md`, §1) : la génération n'a pas ralenti. Le 7ᵉ niveau, à banc, n'est pas plus lent que le 5ᵉ.
- **La preuve est quasi gratuite** : p50 sous 0,1 ms, p95 0,1 ms, max 8 ms au repos. Le générateur la fait déjà.

### Le téléphone, estimé

Le plan demande un écran de mesure en debug, sur le téléphone de Guillaume (brique B11). Il n'est pas fait : il demande du code et le téléphone. En attendant, une estimation [estimation] :
- **le rapport des processeurs** : un M1 Max fait environ 2 400 points en Geekbench 6 sur un cœur (résultats publiés sur browser.geekbench.com) ; un téléphone d'entrée de gamme comme le Galaxy A16 5G, environ 680 à 735 (relevés publiés pour l'A16 5G et son jumeau F16, version de Geekbench pas toujours dite). Soit un téléphone **3,3 à 3,5 fois plus lent** sur un fil ;
- **la Tournée native sur Android**, à partir des temps au repos : p50 vers **0,07 s**, p95 vers **0,14 s**, pire cas vers **0,2 s** ;
- **dans le navigateur du téléphone** (WASM), environ 1,5 fois plus [estimation] : p95 vers 0,2 s, pire cas vers 0,3 s.

*Sources du rapport des processeurs, vues par une recherche web, pages non rouvertes :* les résultats publiés du M1 Max sur https://browser.geekbench.com (Geekbench 6) ; https://www.gsmarena.com/samsung_galaxy_f16_5g_runs_geekbench_reveals_its_chipset-news-65978.php (le F16 5G, même puce que l'A16 5G : 678 sur un cœur, Geekbench 6.3) ; https://www.91mobiles.com/samsung-galaxy-a16-price-in-india?ty=benchmark-scores (l'A16 5G : 735, version non dite).

**Ce que j'en tire, prudemment.** Le p95 estimé reste sous le seuil de 0,3 s que fixe le plan pour générer pendant le niveau précédent, même dans le navigateur. Générer derrière une transition suffit sans doute, sans fil à part. La mesure sur le téléphone de Guillaume, au début de l'étape 1 (B11), tranchera.

## 4. La Grue et Mélanger

**Le code.** `Model::from_state` construit le modèle à partir de l'état : il relit la couleur de chaque véhicule (`src/solver.rs:458`). Mélanger ne fait que repeindre les véhicules du parking (`GameState::set_colors`) : le modèle relit donc le mélange. La Grue gare un véhicule sur une place (`GameState::park`), et le modèle lit les places occupées.

**La vérification de bout en bout** (`outils/etape0_bonus.rs`). Sur 3 000 niveaux aux réglages de la run, on joue la solution prouvée jusqu'à un point tiré dans ses deux premiers tiers, puis on applique un bonus et on résout depuis cet état. Chaque solution trouvée est rejouée dans le vrai moteur :

| Bonus | États | Solution trouvée | Rejouée et gagnante dans le moteur | Prouvés perdus | Inconnus |
|---|---|---|---|---|---|
| Grue, sur chaque véhicule qu'elle peut prendre | 24 836 | 20 742 | **20 742** | 4 060 | 34 |
| Mélanger, le plan complet | 2 878 | 2 775 | **2 775** | 98 | 5 |
| Mélanger, le choix vérifié (`shuffle_choice`) | 2 783 | 2 778 | **2 778** | 0 | 5 |

(mesuré ; `outils/resultats_grue_melanger.txt`)

- **L'indice, la frise et la sonde resteront justes** après la Grue et Mélanger : le solveur raisonne sur le bon état. Le rejeu vérifie les solutions trouvées ; les états « prouvés perdus » ne sont pas vérifiés de façon indépendante, mais ils viennent du même modèle, que la lecture du code montre juste.
- **La Grue peut perdre une partie gagnable** (4 060 cas sur 24 836) : elle gare un véhicule qui n'aurait pas dû l'être. C'est un choix du joueur, et la sonde peut le dire avant.
- **Mélanger, dans sa version vérifiée, ne perd jamais une partie gagnable**, comme le promet la v0.6.

## 5. La réserve globale dans `play.rs`

`play.rs` lit la réserve ou les seuils de déblocage globaux sur **13 lignes** (703, 1554, 1606, 1620, 1643, 1644, 1662, 1664, 1761, 1814, 2808, 2828 et 2943) : 9 lectures de `ctx.save.boosters`, 7 de `booster_unlocked`, parfois sur la même ligne. La v0.3.1 en avait 13 pour 3 bonus ; la 1.0 en a 13 pour 5, grâce à quelques fonctions communes. **La brique B5 (une réserve de run) reste de taille M.**

## 6. La variété, avec le banc

L'étude de la variété (`../variete/proposition.md`, §4.8) est refaite sur la v0.9.0 dans sa configuration retenue, garages réservés à la Zone : 160 runs, mêmes graines (`outils/resultats_variete_v0.9.txt`). La Zone compte maintenant le banc parmi ses deux mécaniques (§5.17 du plan) : au 7ᵉ niveau, elle garde ses garages et le banc, sans groupes. Le CSV note le banc.

**Le banc est au 7ᵉ niveau dans tous les quartiers** (158 à 160 runs sur 160, mesuré). Mais il ne le rend pas toujours plus dur :

| Quartier | 7ᵉ niveau, anticipateur, v0.3.2 | v0.9.0, avec le banc |
|---|---|---|
| Témoin (la rampe sans garages) | 0,72 | **0,62** |
| Gare | 0,72 | **0,62** |
| Marché | 0,73 | **0,58** |
| Vieille ville | 0,74 | **0,67** |
| Zone d'activités (garages et banc) | 0,70 | 0,67 |
| Écoles | 0,74 | 0,76 |
| Stade (barrière et banc) | 0,76 | 0,75 |

(mesuré) Le banc durcit le niveau quand il s'ajoute aux groupes de la rampe ; avec beaucoup de bus ou avec une barrière, non. Les sept autres niveaux sont ceux de la v0.4.2 : mêmes taux à 0,01 près.

| | v0.3.2 | **v0.9.0** |
|---|---|---|
| Témoin, run d'un seul quartier | 54,0 % | **48,3 %** |
| Quartiers : du plus dur au plus doux | Gare 45,7 % – Vieille ville 59,7 % | **Marché 39,6 % – Stade 57,2 %** |
| Zone d'activités | 47,2 % | 45,9 % |
| Selon le décor (120 décors) | 43,5 % à 60,6 %, écart type 3,5 | **38,6 % à 59,5 %, écart type 4,1** |
| Une place sur un quartier : Gare ; Stade | +7,8 ; +16,0 | **+7,0 ; +15,9** |
| Billets de groupe (3 en 2 + 1) : prouvés gagnables | 3 669 sur 3 669 | **3 494 sur 3 494** |
| Billets de groupe et une place, en Gare | +21,6 au lieu de +18,1 | **+19,9 au lieu de +16,6** |
| Le Deuxième souffle : toute la run ; un quartier | +16,0 ; +8,7 à +11,4 | **+15,6 ; +8,9 à +10,9** |
| Ce qu'on voit, les tickets des reliques de ligne (V4) | – | inchangés à 0,1 près |
| Paires de reliques qui peuvent payer un même départ | 7 sur 10 | **7 sur 10** |

(mesuré, puis mesuré + calcul)

**Le modèle du tirage, relancé sur ces niveaux** (2 000 Tournées par politique, `--v2`) :

| | Distance de main | À décor égal | Même ensemble de lignes |
|---|---|---|---|
| La proposition, politique mixte | **0,62** (0,63 sur la v0.3.2) | **0,47** (0,48) | **6 %** (5 %) |
| La proposition, politique prudente | 0,80 (0,81) | 0,74 (0,74) | 8 % (8 %) |
| Le plan, politique mixte | 0,13 (0,12) | 0,13 (0,12) | 100 % (100 %) |

(modèle, sur des niveaux mesurés)

**Ce que ça change.**
- **Les conclusions de l'étude tiennent, mesurées comme modélisées** : les décors changent ce qu'on voit, la valeur d'une place dépend du quartier, la levée partielle des groupes garde la preuve et se renforce avec une place, et la main suit le décor.
- **Les écarts de difficulté entre décors grandissent un peu** (écart type 4,1 au lieu de 3,5), surtout parce que le banc durcit le 7ᵉ niveau des quartiers à groupes. Avec la parade (a) du §1, décidée le 02/12/2026 (pas de banc sur la rampe), ils redeviendraient ceux de la v0.3.2 [à vérifier]. Le décalage de bande par quartier reste nécessaire dans les deux cas.

## 7. Ce qui n'est pas fait

- **L'écran de mesure sur le téléphone** (B11) : du code et le téléphone de Guillaume. Il passe au début de l'étape 1.
- **Le balayage des bandes** (`../meta/mesures.md`, §8) et la bande qui donne deux runs sur trois : non refaits. Ils servent au réglage de l'étape 1, qui se fait sur Guillaume.
- **Les temps sur une machine au repos** : faits la nuit du 02/12 (§3).
- **La rampe sans banc** (décidée le 02/12/2026, §1) : vérifier, en codant B2, que le 7ᵉ niveau retrouve ses groupes et son garage, et la base ses 49,6 %.

## Les outils

- `outils/etape0_gen.rs` : la génération, la preuve et les temps sur un seul fil (partie A) ; la table des runs et l'effet d'une place (partie B). `cargo run --release --example _etape0_gen -- ab`, après l'avoir copié dans `examples/`.
- `outils/etape0_bonus.rs` : la Grue et Mélanger. `cargo run --release --example _etape0_bonus -- 375`.
- La base : `../meta/outils/etude_meta.rs`, inchangé (`-- base.csv 1000 7 0.75 1`), analysé par `../meta/outils/report.py`.
- La variété : `../variete/outils/etude_variete.rs`, qui note maintenant le banc et le compte parmi les deux mécaniques de la Zone (`-- variete_gz.csv 160 0 200 gz`), analysé par `../variete/outils/analyse_variete.py`, puis `modele_variete.py --v2` et `paires.py`.
- Les CSV ne sont pas gardés : ils se refont à l'identique.
