## Problèmes bloquants

### K1 — Un Dépôt composé à 86 % d'assurances-défaite : aucune progression active ni expressive
- **Problème.** Le joueur demande de récupérer entre chaque run de quoi « aller plus loin » avec les éléments les plus ludiques du genre. Or, le Dépôt (T1–T10) n'est presque qu'un empilement de filets de sécurité : six variantes de seconde chance, aucune pièce qui transforme la manière de résoudre un plateau. Pour un joueur adulte qui trouvait le jeu trop facile, gagner un niveau proprement rend sa méta-progression quasi invisible. Pendant ce temps, les profils de départ asymétriques — moteur n° 1 de rejouabilité des meilleurs roguelikes et convergence de 6 recherches sur 8 (§10, ligne 33) — sont repoussés à l'étape 7.
- **Preuve / calcul.** Cinq pièces sur dix (T3, T5, T7, T9, T10) ne se déclenchent qu'après une défaite : elles pèsent **2 500 km sur 3 610 (69,3 % du budget)** et **7 points de poids sur 12 (58,3 %)**. En ajoutant T1 (Annuler), T2 (Sonde) et T8 (+ Place de secours), **86,1 % du coût (3 110 km)** et **91,7 % du poids (11/12)** relèvent purement de la sécurité défensive. Seules T4 (+5 tickets) et T6 (1 relance) agissent quand on joue bien.
- **Correction proposée.** Remplacer au moins la moitié des redondances défensives (T5, T9, T10) par des améliorations **actives** qui récompensent le beau jeu (ex. relique de départ au choix, prime de par accrue, slot de kiosque bonus, outil de planification). Avancer 2 à 3 profils de car asymétriques (règles de départ distinctes, calibrées dès la conception) à l'étape 4a.

### K2 — L'effet « tapis roulant » de la charge `2 + A` : on paie pour être bridé et le choix est résolu d'avance
- **Problème.** La charge du car (`2 + A`, T13) enferme le joueur dans une sensation paradoxale : plus il achète, moins il peut équiper à A0. Pour utiliser ses nouveaux achats, il doit activer des malus conçus pour retirer *plus* de réussite que la place gagnée (§4.4). Le joueur a le sentiment de payer pour courir sur place, pas de devenir plus fort. De plus, la charge ne crée pas de vrais « builds » : c'est un problème du sac à dos à solution unique.
- **Preuve / calcul.** À A0, le car bloque à **2 points sur 12** : **83 %** du Dépôt reste au garage. **T8 (poids 3)** et **T10 (poids 4)** sont impossibles à équiper à A0 (et T10 l'est encore à A1). Dès la 4ᵉ run, le joueur achète T4 et T5 alors que sa charge A0 est déjà pleine (T1 + T3 = 2). Côté arbitrages, T2 et T6 (poids 0) sont des non-choix automatiques ; parmi les pièces payantes, les ratios gain/poids écrasent toute variété (Dépanneuse I : +5,3/pt ; Sursis I : +4,75/pt ; Dépanneuse II : +4,2/pt ; contre Repentir : +1,6/pt et Bourse : +1,5/pt). Bourse, Repentir et Sursis II finissent définitivement au placard.
- **Correction proposée.** Supprimer le système de poids lié aux malus (`2 + A`). Remplacer la charge par **3 ou 4 emplacements dédiés à choix exclusif (variante A ou B)**, tous utilisables dès A0 et bornés en puissance globale (ex. plafond naturel de +8 à +10 points sur la base *[estimation]*). Les panneaux d'affluence ne « louent » plus le droit d'équiper ses achats : ils servent à pousser son record, gagner des galons et débloquer de nouveaux profils ou défis.

### K3 — Contradiction mathématique fatale sur les panneaux d'affluence (T16 vs §4.2 vs §4.4)
- **Problème.** Toute l'architecture du front repose sur la règle d'or du §4.4 : un panneau doit retirer *au moins* autant que le point de charge qu'il ouvre (**4,7 à 5,3 points par point d'affluence**). Or, deux des cinq panneaux violent frontalement cette règle dans le texte même de `(P)`. Pire, T16 ne liste jamais explicitement le coût en affluence de chaque panneau, et la rustine évoquée (« passer à un demi-point ») casse toute l'arithmétique entière du système.
- **Preuve / calcul.** Selon T16, **Kiosque cher** retire **−2 points** et **Correspondances** **−4 points** (chacun pour 1 point d'affluence, déduit du total de 10 et des combinaisons du §4.2 : Patience courte 3 + Travaux réduit 3 + Embouteillage 2 + Kiosque cher 1 + Correspondances 1). Poser Kiosque cher ouvre 1 point de charge valant **+5,3 points** (Dépanneuse) pour −2 points : **gain net de +3,3 points de réussite**, +10 % de km et un galon. Le tableau §4.2 entérine cette absurdité : à la run 5, activer A1 (Kiosque cher) fait **monter** le bot de 60 % à **65 %**. Même biais à moindre échelle pour Correspondances (−4 < +5,3). Enfin, des « demi-points » sont incompatibles avec `charge = 2 + A`, les galons entiers et la prime de 50 km/point ; et le plafond à A9 interdit d'activer les 5 panneaux ensemble (total 10), laissant seulement deux combinaisons quasi identiques à A9.
- **Correction proposée.** Si le lien charge/affluence est supprimé (K2), le problème disparaît : chaque panneau devient un modificateur lisible dont la valeur reflète sa vraie difficulté mesurée (ex. 1, 2 ou 3 points), avec un plafond égal à la somme des panneaux. Si la charge est conservée, retirer ou refondre Kiosque cher et Correspondances pour qu'aucun panneau ne coûte moins de 5 points de réussite mesurés par point d'affluence.

### K4 — Surcharge de systèmes pour un mobile en portrait et coût d'implémentation sous-estimé
- **Problème.** Le §3.1 annonce « trois sous-systèmes, trois écrans ». En réalité, `(P)` empile **dix systèmes méta** (Dépôt, Charge `2 + A`, Panneaux/Galons, Tableau des six, Rodage avec 5 jauges et interrupteurs pré-run, Missions avec preuve solveur et reroll, Album 4 pages × 4 états + rubans, Rétroviseur, Sens interdit, Boîte à gants, Service de nuit, Tableau des départs animé) par-dessus les systèmes de run. L'accueil portrait devient un cockpit surchargé imposant une checklist de pré-vol avant une session courte de 15 minutes. L'estimation « taille M » pour 4a et « taille M » pour 4b (§7) est intenable pour un jeu personnel.
- **Preuve / calcul.** L'accueil portrait doit afficher simultanément : heure de pointe, klaxons, réserve, charge `4/6` + aperçu du panneau suivant, 5 panneaux + galon + multiplicateur, tableau des six + bandeau de conseil, 3 missions + bouton de changement, accès Dépôt, bouton Tournée nue, accès Carnet, réglages de rodage et sens interdits. Côté dev, l'étape **4b** seule cumule : tracker de missions + appels solveur sur branches alternatives + 4 missions secrètes + bots de test, Album 4×4 + animations de ruban, Rétroviseur (10 états sérialisés + mode de jeu dédié), Sens interdit, Boîte à gants, Service de nuit (palette nuit + mini-kiosques + générateur glissant), flip-board animé et 6 langues — soit un chantier **XL à XXL** *[estimation]*, pas M.
- **Correction proposée.** Couper à la racine pour la V1 méta. Ne garder que **3 piliers** : un Dépôt épuré (6 à 8 améliorations sans poids), les Panneaux/Galons, et le Rétroviseur. Renvoyer après retour joueur (ou abandonner) le Sens interdit, le Tableau des six, la Boîte à gants, les 4 états d'Album et les missions validées par solveur.

---

## Problèmes importants

### K5 — T10 (Sursis II), achat ultime du Dépôt, est mathématiquement dominé et crée un mur de grind
- **Problème.** La pièce la plus chère et la plus verrouillée du jeu est un piège : elle coûte deux heures de jeu pour un rendement inférieur à des pièces déjà disponibles. La courbe de prix concentre l'essentiel du coût sur les trois derniers objets, recréant un mur de grind en fin de Dépôt.
- **Preuve / calcul.** Les 3 derniers objets (T8 520 + T9 780 + T10 940 = **2 240 km**) représentent **62,0 %** du coût total du Dépôt (3 610 km). À A6 (65 % de victoire, espérance ~121,9 km/run), T10 seul demande **~7,7 runs (~2,2 h)**. Or, dans le propre tableau mesuré du §4.4, à poids 4 égal :
  - `Sursis II (4)` : **64,8 %** à A0, **53,3 %** sous Embouteillage ;
  - `Sursis I + 2 Dépanneuses (4)` : **69,0 %** à A0, **58,2 %** sous Embouteillage.
  Le calcul binomial à $p = 0,740$ (base 49,58 %) confirme la chute de rendement : Sursis I monte à **59,69 %** (+10,11 pts, soit +5,06/poids) ; Sursis II monte à **66,96 %** (gain marginal **+7,27 pts** pour +2 de poids, soit +3,64/poids). Sursis II perd donc de 4,2 à 4,9 points face à une combinaison moins chère, pour un léger +0,6 pt uniquement sous Patience courte.
- **Correction proposée.** Supprimer T10. Aplatir la courbe des prix pour qu'aucun achat ne dépasse **3 à 4 runs** *[estimation]* au front, et placer une récompense qualitative (profil de car ou mode défi) derrière le galon A5.

### K6 — Erreurs statistiques sur la calibration et seuils faux sur le « Tableau des six » (T17)
- **Problème.** Le document confond un écart type avec un intervalle de confiance fiable, ce qui sous-estime fortement le nombre de runs nécessaires pour calibrer sur le joueur. Surtout, T17 harcèle le joueur pour qu'il monte la difficulté alors qu'il est exactement à sa cible de 2/3.
- **Preuve / calcul.**
  1. À $r = 2/3$, $\sigma = \sqrt{r(1-r)/n}$ vaut **±21,1 pts** sur 5 runs (et non ±22), **±14,9 pts** sur 10 runs et **±8,6 pts** sur 30 runs. C'est un intervalle à **68 %**. À **95 % de confiance** ($\pm 1,96\sigma$), la marge d'erreur est **±29,2 pts** sur 10 runs et **±16,9 pts** sur 30 runs. Calibrer à ±9 pts à 95 % exige **106 runs** (~31 heures), pas 30.
  2. T17 propose de monter d'un panneau dès **3 victoires sur 4**. Pour un joueur dont le vrai taux est exactement $p = 2/3$, la probabilité binomiale de déclencher ce conseil est :
     $$P(X \ge 3 \text{ sur } 4) = \binom{4}{3}\left(\frac{2}{3}\right)^3\left(\frac{1}{3}\right) + \left(\frac{2}{3}\right)^4 = \frac{48}{81} = \mathbf{59{,}3\,\%}$$
     Près de **6 fois sur 10**, le bandeau le pousse à durcir une run déjà pile à l'objectif. Même à 50 % de réussite réelle, le conseil se déclenche **31,3 %** du temps. À l'inverse, le conseil de baisse ($\le 2$ sur 6) se déclenche **10,0 %** du temps à 2/3.
- **Correction proposée.** Supprimer les conseils automatiques de T17 (ne garder au plus qu'un historique discret, sans bandeau). Pour calibrer la bande sur le joueur, utiliser le **taux de réussite par niveau** (80 niveaux dès 10 runs, soit un intervalle à 95 % d'environ ±9 pts *[estimation]* autour de $p = 0,80$) plutôt que le taux binaire de run.

### K7 — Accrocs au déterminisme, à la garantie « prouvé sans bonus » et à la promesse « moteur inchangé »
- **Problème.** Le §1 affirme que « rien ne change dans le moteur, le solveur ni le générateur ». Quatre mécaniques de `(P)` contredisent cette promesse, et deux d'entre elles mettent en danger le déterminisme ou la résolvabilité.
- **Preuve / calcul.**
  1. **T11 (Mélanger rodé)** propose « deux permutations avant de valider » : si elles sont tirées au moment de l'usage, du hasard entre dans le niveau (contraire au déterminisme à information parfaite) ; si elles ne sont pas filtrées par `solve_state`, elles peuvent rendre le niveau ingagnable ou imposer deux appels solveur en direct sur mobile.
  2. **T16 (Travaux réduit)** ferme une place « jamais sous le par » : si un niveau généré a `places == par` (ou si le joueur veut en plus parier une place avant le niveau, §3.2), soit le panneau est muet, soit le générateur doit rejeter et regénérer (modification du générateur).
  3. **T21 (Missions)** exige de ne nommer une technique que « si l'autre coup menait à une impasse prouvée » : il faut interroger le solveur sur des branches alternatives.
  4. **T26 (Service de nuit)** baisse la bande jusqu'au plancher **0,50**, alors que le générateur ne descend pas sous 0,48 : avec un build complet et un mini-kiosque tous les 2 arrêts, la pression plafonne au lieu de croître, ce qui risque d'étirer les runs sans fin réelle.
- **Correction proposée.** Remplacer Mélanger rodé par une règle déterministe et réversible (ou sans altération de solvabilité). Assumer la contrainte de Travaux dans le générateur (ou la remplacer par une contrainte sur le pari/kiosque). Retirer la condition solveur des missions. Ajouter au Service de nuit une contrainte réellement croissante au-delà du plancher de 0,50 (ex. suppression du kiosque puis retrait d'une place au-dessus du par).

### K8 — Contradiction avec Q3 (a) et défauts des pièces T5 (Billet de reprise) et T2 (Sonde)
- **Problème.** Le joueur a tranché Q3 (a) : on rejoue le niveau après une défaite, et « Reprendre là » devient un ticket vendu au kiosque. Vendre **T5** en permanent au Dépôt réintroduit Q3 (b) dès la ligne de départ et vide le kiosque d'une de ses raretés. De plus, la Sonde (**T2**) tolère une réponse **« incertain »** qui brise la confiance dans un outil payé 60 km.
- **Preuve / calcul.** T5 court-circuite aussi la réflexion du second essai en révélant la position exacte du dernier état gagnable (indice déguisé), et n'est même pas mesuré (bloqué derrière B10). T2 pèse 0 (toujours équipée sans arbitrage) et incite à vérifier ses coups au bouton plutôt qu'à lire le plateau.
- **Correction proposée.** Retirer T5 du Dépôt et le laisser exclusivement au kiosque (respect strict de Q3 a). Retirer T2 du Dépôt (ou ne la conserver que si `solve_state` garantit 0 % de réponses « incertain » dans le budget temps mobile).

### K9 — Additivité non démontrée entre la réserve de départ (+20,9 pts) et les pièces du Dépôt
- **Problème.** Les gains mesurés de T3, T7, T9 et T10 proviennent de la base **sans réserve** (49,6 %), mais sont additionnés sur une Tournée complète qui intègre déjà une réserve valant **+20,9 points** (39,1 % → 60,0 %, §4.1). Or les outils de sauvetage se chevauchent fortement sur les mêmes niveaux critiques (pics 3, 6, 8).
- **Preuve / calcul.** Une + Place en réserve et une Dépanneuse sauvent le même type de blocage ; un Annuler et un Sursis absorbent les mêmes erreurs. L'argument du §8 (« au moins 60 % de la force mesurée : 61 % ») additionne des gains marginaux isolés (`25,2 / 40,75 = 61,8 %`) et tombe déjà à **53,9 %** (`25,2 / 46,75`) si T8 atteint sa borne haute (+14). Toute la courbe du §4.2 repose donc sur une superposition linéaire non simulée.
- **Correction proposée.** Dès l'étape 2, simuler une heuristique simple d'usage de la réserve (ex. jouer + Place sur le premier niveau critique) conjointement avec les pièces du Dépôt, avant de figer les coûts et les seuils de charge/affluence.

### K10 — Incitations au « stalling » en niveau et contradiction du Rétroviseur payant (T23)
- **Problème.** Deux mécaniques créent des incitations contraires au plaisir pur du puzzle : retarder la fin d'un niveau gagné pour farmer des tickets, et transformer le Rétroviseur en corvée rentable après chaque défaite.
- **Preuve / calcul.**
  1. Le **compteur de cascade** (×1, ×2, ×3 tickets) et **T11** (Aimant +2 tickets/véhicule, Grue +3 tickets) poussent un joueur optimisateur à différer des départs sûrs ou à dépenser un bonus inutile sur un niveau déjà résolu juste pour grossir sa bourse.
  2. **T23 (Rétroviseur)** rapporte **+10 km** à la première réussite hors run d'une position perdue. Cela contredit directement le garde-fou du §8 (*« aucune aide ne dépend d'une défaite »*) et transforme la défaite en tâche ménagère (« aller vider son Rétroviseur pour encaisser 10 km »).
- **Correction proposée.** Récompenser en tickets la **propreté** (par tenu, efficacité) plutôt que le gaspillage tardif de bonus, et plafonner les tickets de cascade par niveau. Mettre la récompense du Rétroviseur à **0 km** : vaincre le puzzle qui nous a battu est sa propre récompense.

### K11 — Réflexes F2P sans argent et décalque trop reconnaissable de *Balatro* et *Hades II*
- **Problème.** Plusieurs détails reproduisent des mécanismes de rétention F2P sans justification pour un jeu solo personnel. Par ailleurs, la combinaison de plusieurs emprunts donne une silhouette trop proche de *Balatro*.
- **Preuve / calcul.**
  - *Réflexes F2P* : **3 missions épinglées avec « 1 changement gratuit »** (T21, copie des quêtes journalières gacha) ; **2 tampons offerts d'office** à la 1ʳᵉ run (T22, astuce marketing de carte de fidélité pré-tamponnée) ; **paliers cosmétiques à 10 000 km** (T14), soit ~75 runs / ~23 heures de jeu *[estimation]* bien après la fin du Dépôt (3 610 km), sur le modèle d'un Battle Pass horaire.
  - *Originalité* : empiler exactement **8 niveaux → mode infini après le 8ᵉ (T26) + tampons de difficulté sur chaque carte de collection (T22) + score Base × Mult à tonalité ascendante (§5.1)** recrée presque trait pour trait l'habillage de *Balatro*, accolé à une Emprise de *Hades II* (T13).
- **Correction proposée.** Supprimer le rationnement du reroll de mission, les 2 tampons offerts et les paliers à 10 000 km. Remplacer le scoring Base × Mult à pitch ascendant par une signature propre au parking (ex. prime de fluidité continue ou jauge de trafic fluide) afin que la Tournée ait sa propre identité.

---

## Problèmes mineurs

### K12 — Inexactitudes de calcul sur le rythme initial, la durée des défaites et les arrondis
- **Problème.** Plusieurs chiffres présentés comme « (calcul) » ne correspondent pas aux formules données par le document lui-même.
- **Preuve / calcul.**
  1. **« Les trois premiers achats vers la 3ᵉ run, soit 40 minutes »** (§1, §4.2, §4.3) : T1 (30) + T2 (60) + T3 (110) = **200 km**. À 60 % de victoire à A0, l'espérance vaut **72,4 km/run** ($0{,}60 \times 100 + 0{,}40 \times 31{,}23$). Il faut donc **2,76 runs complètes** (~50 min), ce qui rend les 3 pièces utilisables à la **4ᵉ run**, pas à la 3ᵉ. Dans le propre récit du §6 (run 1 perdue = 45 km, run 2 gagnée = 100 km), le joueur n'a que **145 km** avant la 3ᵉ run.
  2. **Durée d'une run perdue : « 14 à 17 minutes »** (§4.2) : avec les paramètres de l'auteur (1,8 min/victoire, 1,3 min/défaite, 0,25 min/transition, 1 min accueil+bilan), la moyenne vaut **13,5 min** à $p = 0,741$ (4,20 niveaux gagnés), **14,1 min** à $p = 0,796$ (4,48 niveaux), et ne dépasse même pas **15,0 min** à $p = 0,90$ (93 % de victoire). 17 minutes n'est pas une durée moyenne, seulement un cas de défaite au niveau 7–8.
  3. **Arrondis en Annexe 1 & 4** : pour 8 niveaux et 2 défaites tolérées (perdu à la 3ᵉ), $p = 0,741$ donne **49,87 %** (et non 49,6 %, qui vient de $p = 0,740$ : 49,58 %) ; $p = 0,774$ donne **59,85 %** (60,0 % exact : $p = 0,7745$) ; $p = 0,796$ donne **66,57 %** (2/3 exact : $p = 0,7963$).
- **Correction proposée.** Corriger les jalons (3 premières pièces à la 4ᵉ run / ~50 min ; durée moyenne d'une défaite : 13,5 à 14,5 min) et porter les $p$ de l'annexe à 4 décimales.

### K13 — La « monnaie unique » en fait coexister quatre
- **Problème.** Le §3.2 revendique une seule monnaie (les kilomètres), mais le §7 (§3.4) conserve les **étoiles de la Boutique** au bilan, en plus des **kilomètres**, des **galons** (monnaie d'accès), des **tickets** de run et des **crans de rodage**.
- **Preuve / calcul.** Un bilan qui distribue à la fois des kilomètres, des étoiles, un galon, des tampons de mission et des crans de rodage surcharge la lecture mobile et contredit la simplicité revendiquée.
- **Correction proposée.** Retirer les étoiles de la Boutique du bilan de la Tournée (les livrées et cosmétiques de la Tournée viennent uniquement des galons ou des paliers de kilomètres raisonnables).

### K14 — T11 (Rodage des bonus) arrive trop tard et ne change pas assez le jeu
- **Problème.** Le joueur n'utilise jamais ses bonus. Le rodage (T11) est conçu pour résoudre ce problème, mais il est repoussé à l'étape **4a** (bien après l'introduction des bonus en étape 2) et 3 variantes sur 5 (Aimant, Grue, + Place) ne jouent que sur des tickets. De plus, les interrupteurs pré-run pour activer ou non chaque variante ajoutent une couche d'interface inutile.
- **Preuve / calcul.** Pendant toute l'étape 2 et l'étape 3, rien n'incite encore ce joueur à toucher à sa réserve. Une fois débloquée, une variante qui ne donne que +2 ou +3 tickets n'a aucune raison d'être désactivée avant la run.
- **Correction proposée.** Déplacer le rodage dès l'étape 2 (version simple, 3 à 5 usages utiles), remplacer les primes en tickets par de petits effets tactiques (ex. Annuler sur 2 coups, Grue qui peut reposer sur une place libre au choix) et activer la version rodée automatiquement sans interrupteur.

### K15 — T24 (Sens interdit) est prématuré
- **Problème.** `(P)` conditionne lui-même le sens interdit à un catalogue de plus de 12 reliques. Concevoir, débloquer (galon A3 + missions), interfacer et exempter (Tournée du jour) un système anti-dilution avant d'avoir un problème de dilution est de la sur-ingénierie.
- **Preuve / calcul.** Avec 10 à 12 reliques tirées 3 par 3 sur 7 inter-niveaux (21 tirages par run), la dilution n'existe pas encore.
- **Correction proposée.** Retirer T24 de l'étape 4b ; ne le rouvrir à l'étape 7 que si le catalogue dépasse 18–20 reliques *[estimation]*.

---

## Ce qui est très bien et doit rester

- **La discipline empirique avant le code.** Avoir testé la v0.3.2 par bots a déjà évité trois erreurs majeures du plan : la rampe `6 + 5i` trop douce, le panneau Travaux trop brutal et la place permanente au kiosque qui cassait la run. Cette méthode doit rester la règle d'or.
- **La préservation stricte de la garantie « prouvé gagnable sans bonus » (MD10).** Le générateur ne lit jamais la méta ; aucun niveau ne devient impossible sans amélioration. C'est l'âme de *Bouchon !*.
- **Les kilomètres à la distance, même en défaite, fortement pondérés sur la fin de run (T12).** Gagner 55 km sur les deux derniers niveaux (15 + 15 + 25) contre 0 au niveau 1 supprime le farming rapide par abandon, tout en garantissant qu'une belle run perdue au niveau 6 laisse une trace. La non-conversion des tickets et bonus restants est également excellente.
- **Un Dépôt fini à prix fixes.** Aucun renchérissement punitif des autres achats, aucun puits infini de statistiques.
- **Le Rétroviseur (T23, une fois ses 10 km retirés).** Idée remarquablement originale et sur mesure pour un puzzle déterministe : rejouer gratuitement la position précise où l'on a échoué est la plus belle forme de méta-progression par la connaissance.
- **Les deux écoles de reliques ancrées dans le plateau (Sobre vs Convoi).** Créer une tension entre la sobriété du par et l'accumulation contrôlée pour des départs groupés est exactement le genre de synergie qui rend un roguelike de puzzle mémorable.
- **La Tournée du jour toujours nue et le bouton « Tournée nue » (T15).** Indispensables pour garder une mesure pure du talent et une équité parfaite sur le défi quotidien.
- **La reformulation franche de Q2 (« deux sur trois au front »).** Mettre la contradiction sur la table dans le §9 évite de concevoir une méta verticale qui trahirait la demande du joueur.

---

## Les 5 changements les plus importants

1. **Remplacer les assurances-défaite redondantes par une méta active et des profils de départ (K1, K5).** Supprimer T5, T9 et T10 (trop défensifs, redondants ou dominés) au profit d'outils qui enrichissent le *beau jeu* et de 2–3 profils de car asymétriques dès l'étape 4a.
2. **Supprimer la charge couplée aux malus (`2 + A`) et recaler les panneaux (K2, K3).** Remplacer la charge par 3–4 emplacements à variantes exclusives (utilisables dès A0, plafonnés en puissance par conception) pour que chaque achat se sente immédiatement sans forcer le joueur à « louer » son équipement contre des malus — ce qui élimine du même coup l'exploit de Kiosque cher (+3,3 pts nets).
3. **Tailler drastiquement dans le périmètre de l'étape 4b pour un vrai jeu mobile portrait (K4, K11, K15).** Garder 3 piliers en V1 (Dépôt épuré, Panneaux/Galons, Rétroviseur sans km) et couper ou reporter Sens interdit, Tableau des six, Boîte à gants, 4 états d'Album, tampons offerts, paliers à 10 000 km et missions à preuve solveur.
4. **Avancer un rodage des bonus simple et tactique dès l'étape 2, et simuler réserve + Dépôt ensemble (K9, K14).** Répondre immédiatement au fait que le joueur n'utilise pas ses bonus, sans récompenser le *stalling* en tickets (K10), et vérifier l'additivité réelle avant de fixer les prix.
5. **Corriger les méthodes de calibration et les accrocs au déterminisme (K6, K7, K8).** Calibrer la bande sur le taux de victoire *par niveau* (et non sur 10–30 runs binaires), retirer la suggestion trompeuse de T17 (59,3 % de faux positifs à 2/3), supprimer T2/T5 du Dépôt et verrouiller Mélanger rodé, Travaux et le Service de nuit sur des règles 100 % déterministes et prouvées.
