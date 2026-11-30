# Proposition consolidée : méta verticale et économie de la Tournée

## 1. La boucle en bref : le Dépôt municipal

La méta-progression de la Tournée repose sur une **double rampe Équipement × Affluence** : le joueur devient durablement mieux outillé pour franchir des panneaux d'affluence de plus en plus durs, tout en restant autour de **deux Tournées gagnées sur trois** à son palier courant.

- **Une seule monnaie durable : les Jetons de dépôt.** Strictement séparée des étoiles de la campagne et des tickets de run. Les tickets et bonus restants en fin de Tournée ne se convertissent pas en Jetons (zéro prime à la thésaurisation).
- **Chaque run paie, même perdue.** On gagne **2 Jetons par niveau franchi**, **+3 Jetons par quartier bouclé** (niveaux 3 et 6) et **+8 Jetons à l'heure de pointe** (niveau 8) `*[estimation]*`. Le total est multiplié par `1 + 0,15 × Affluence` `*[estimation]*`, plus une prime unique de première victoire par palier d'Affluence (`15 + 5 × A` `*[estimation]*`, versée rétroactivement si on saute des paliers).
- **Trois paliers verrouillés par l'Affluence.** Le Dépôt s'affiche en portrait sur une grille sobre à **prix fixes** (aucune inflation cachée selon l'ordre d'achat).
  - **Palier I (ouvert dès A0)** : 6 rangs rapides (210 Jetons `*[estimation]*`), bouclés en 8 à 10 runs `*[estimation]*`. Ils hissent la réussite de **48,1 % à 67,8 %** *(calcul sur base estimée)*.
  - **Palier II (débloqué après 1 victoire à A ≥ 2)** : 6 rangs (640 Jetons `*[estimation]*`).
  - **Palier III (débloqué après 1 victoire à A ≥ 5)** : 6 rangs (1 800 Jetons `*[estimation]*`), incluant les deux leviers majeurs plafonnés (+1 patience max et 1 Place d'urgence par run).
- **Personnalisation sans regret.** Chaque poste acheté possède un **interrupteur gratuit** avant le départ. Une fois un poste au rang max, on peut acheter sa **face B** (6 variantes alternées, 150 Jetons l'une `*[estimation]*`) et basculer librement. Quatre outils transverses (prévision des quartiers, casiers scellés anti-dilution, boîte à gants, banc d'essai) se débloquent par jeu et exploration (Primes et Collection), sans coût en Jetons.
- **Garantie intacte.** Chaque niveau reste **prouvé gagnable sans aucun bonus** par le solveur exact. Tous les éléments durables agissent hors niveau ou en marge pure (famille b du plan).
- **Sauvegarde et Tournée du jour.** L'état du Dépôt vit dans une sauvegarde versionnée dédiée (`bouchon_meta_v1`), séparée de la run (`bouchon_run_v1`) et de la campagne. La **Tournée du jour** applique un équipement standardisé identique pour tous.

---

## 2. Catalogue des 28 éléments durables (PA1 à PA28)

Les effets `Δp` sont des estimations d'équilibrage `*[estimation]*` qui s'additionnent à la probabilité de niveau de base `p₀ = 0,735` `*[estimation]*` (les effets en points de réussite de run sont calculés autour de la zone 48 %–68 %).

### A. Palier I — L'équipement de base (ouvert dès A0 · 210 Jetons · Δp = +0,065 `*[estimation]*`)

| ID | Nom | Règle exacte | Coût & déblocage | Effet chiffré estimé | Effet sur la garantie |
|---|---|---|---|---|---|
| **PA1** | **Fond de caisse I** | Démarre chaque Tournée avec +3 tickets `*[estimation]*`. | 15 J · A0 | `Δp ≈ +0,008` `*[estimation]*` (+2,4 pts) | Aucun (hors niveau). |
| **PA2** | **Marche arrière I** | +1 charge d'*Annuler* dans la réserve de départ (2 → 3). | 25 J · A0 | `Δp ≈ +0,015` `*[estimation]*` (+4,5 pts) | Aucun (rattrape un faux pas humain). |
| **PA3** | **Nouveau tirage I** | 1 relance par run utilisable sur un lot de cartes ou l'étal du kiosque. | 30 J · A0 | `Δp ≈ +0,012` `*[estimation]*` (+3,6 pts) | Aucun (entre niveaux, RNG déterministe). |
| **PA4** | **Radar embarqué I** | Démarre chaque Tournée avec 1 Sonde gratuite en réserve. | 35 J · A0 | `Δp ≈ +0,010` `*[estimation]*` (+3,0 pts) | Aucun (`solve_state` en lecture seule). |
| **PA5** | **Marche arrière II** | +1 charge d'*Annuler* supplémentaire au départ (3 → 4). | 50 J · A0 (après PA2) | `Δp ≈ +0,010` `*[estimation]*` (+3,0 pts) | Aucun (famille b). |
| **PA6** | **Nouveau tirage II** | +1 relance par run sur cartes ou kiosque (1 → 2 par run). | 55 J · A0 (après PA3) | `Δp ≈ +0,010` `*[estimation]*` (+3,0 pts) | Aucun (entre niveaux). |

### B. Palier II — L'atelier et le guichet (débloqué après 1 victoire à A ≥ 2 · 640 Jetons · Δp = +0,050 `*[estimation]*`)

| ID | Nom | Règle exacte | Coût & déblocage | Effet chiffré estimé | Effet sur la garantie |
|---|---|---|---|---|---|
| **PA7** | **Carte d'abonné I** | −1 ticket sur tous les articles du kiosque (plancher 1 ticket ; patience min. 4 `*[estimation]*`). | 75 J · Victoire A ≥ 2 | `Δp ≈ +0,009` `*[estimation]*` (+2,7 pts) | Aucun (économie entre quartiers). |
| **PA8** | **Coffre de service I** | +1 bonus aléatoire supplémentaire dans la réserve de départ. | 90 J · Victoire A ≥ 2 | `Δp ≈ +0,012` `*[estimation]*` (+3,6 pts) | Aucun (*+ Place* et *Aimant* prouvés sûrs ; *Grue*/*Mélanger* à vérifier étape 0). |
| **PA9** | **Fond de caisse II** | +3 tickets supplémentaires au départ (+6 tickets au total `*[estimation]*`). | 95 J · Victoire A ≥ 2 (après PA1) | `Δp ≈ +0,006` `*[estimation]*` (+1,8 pt) | Aucun (hors niveau). |
| **PA10** | **Quatrième voie** | Propose 4 cartes de récompense au lieu de 3 après chaque niveau (grille 2×2). | 110 J · Victoire A ≥ 2 | `Δp ≈ +0,010` `*[estimation]*` (+3,0 pts) | Aucun (paramètre `k` du sac). |
| **PA11** | **Carte d'abonné II** | −1 ticket supplémentaire au kiosque (−2 au total, mêmes planchers). | 125 J · Victoire A ≥ 2 (après PA7) | `Δp ≈ +0,007` `*[estimation]*` (+2,1 pts) | Aucun (prix de base ≥ 3 tickets). |
| **PA12** | **Coffre de service II** | Le bonus supplémentaire du départ devient au choix (*Aimant*, *Grue*, *Mélanger* ou *+ Place*). | 145 J · Victoire A ≥ 2 (après PA8) | `Δp ≈ +0,006` `*[estimation]*` (+1,8 pt) | Aucun (même réserve qu'en PA8). |

### C. Palier III — Les outils de pointe (débloqué après 1 victoire à A ≥ 5 · 1 800 Jetons · Δp = +0,045 `*[estimation]*` et +1 patience)

| ID | Nom | Règle exacte | Coût & déblocage | Effet chiffré estimé | Effet sur la garantie |
|---|---|---|---|---|---|
| **PA13** | **Billet de reprise offert** | 1 ticket « Reprendre là » gratuit au départ (sur défaite, paie le point de patience mais repart de la frise). | 200 J · Victoire A ≥ 5 | `Δp ≈ +0,007` `*[estimation]*` (+2,1 pts) | Aucun (frise de `solve_state`). |
| **PA14** | **Radar embarqué II** | Recharge 1 Sonde au début de chaque quartier (3 Sondes par run). | 230 J · Victoire A ≥ 5 (après PA4) | `Δp ≈ +0,006` `*[estimation]*` (+1,8 pt) | Aucun (`solve_state` lecture seule). |
| **PA15** | **Déviation de carrefour** | 1 relance gratuite des deux rues proposées au carrefour par quartier. | 270 J · Victoire A ≥ 5 (après PA6) | `Δp ≈ +0,006` `*[estimation]*` (+1,8 pt) | Aucun (génération après choix). |
| **PA16** | **Klaxon de réserve** | +1 point de patience au départ (3 → 4). **Plafonné strictement à +1.** | 320 J · Victoire A ≥ 5 | `Δp = 0`, `k : 2 → 3` (**+16,1 à +19,0 pts**, calcul) | Aucun (hors niveau). |
| **PA17** | **Prime de régularité** | +1 ticket gagné à chaque niveau terminé au par ou mieux. | 360 J · Victoire A ≥ 5 (après PA9) | `Δp ≈ +0,004` `*[estimation]*` (+1,2 pt) | Aucun (lu sur le relevé existant). |
| **PA18** | **Place d'urgence** | 1 fois par run, ouvre gratuitement une place cadenassée pour le niveau en cours sans dépenser de *+ Place*. **Plafonné à 1×/run.** | 420 J · Victoire A ≥ 5 | `Δp ≈ +0,022` `*[estimation]*` (+5,3 à +7,9 pts sur l'heure de pointe, calcul) | Aucun (ouverture après preuve ; modèle juste). |

### D. Outils transverses et continuité (débloqués par jeu et Collection · 0 Jeton)

| ID | Nom | Règle exacte | Coût & déblocage | Effet chiffré estimé | Effet sur la garantie |
|---|---|---|---|---|---|
| **PA19** | **Bulletin de trafic** | Affiche dès l'accueil l'ordre des 3 quartiers et la mécanique des 2 pics (en plus de l'heure de pointe). | 0 J · Prime : finir 3 Tournées `*[estimation]*` | `Δp ≈ +0,003` `*[estimation]*` (meilleure planification) | Aucun (quartiers déjà tirés au départ). |
| **PA20** | **Casiers scellés** | Permet de sceller 1, 2 puis 3 reliques du catalogue pour les exclure du sac de la prochaine run (gratuit entre runs). | 0 J · Collection : 8 / 16 / 24 entrées `*[estimation]*` | Anti-dilution (`Δp ≈ +0,003 à +0,006` `*[estimation]*`) | Aucun (filtre le tirage en sac). |
| **PA21** | **Boîte à gants** | Après toute run ayant passé le quartier 1, conserve **1 relique** pour démarrer la run suivante avec elle (usage unique, non ré-archivable deux fois de suite). | 0 J · Victoire A ≥ 2 | Continuité (`Δp ≈ +0,005 à +0,010` `*[estimation]*`, borné) | Aucun (reliques de famille b uniquement ; coupée en Tournée du jour). |
| **PA22** | **Banc d'essai** | Mini-run d'entraînement de 3 niveaux (niveaux 6, 7 et 8 avec trousse fixe) : gains en Jetons réduits de moitié, aucun record ni prime d'Affluence. | 0 J · Atteindre le quartier 3 à 3 reprises `*[estimation]*` | `Δp = 0` en run officielle (entraînement ciblé) | Aucun (réutilise la rampe 6–8). |

### E. Six Variantes alternées — Faces B (puits horizontal de fin de courbe · 900 Jetons · Δp ≈ 0 `*[estimation]*`)

Chaque face B remplace gratuitement sa face A avant le départ, à puissance équivalente, pour renouveler les styles de jeu une fois le poste parent au rang maximal.

| ID | Nom (poste parent) | Règle exacte | Coût & déblocage | Effet chiffré estimé | Effet sur la garantie |
|---|---|---|---|---|---|
| **PA23** | **Reprise de stock** *(PA9)* | Remplace les +6 tickets de départ par +50 % sur la revente de tout bonus au kiosque. | 150 J · Après PA9 | `Δp ≈ 0` `*[estimation]*` (style économe) | Aucun (économie kiosque). |
| **PA24** | **Frein moteur** *(PA5)* | Remplace les +2 *Annuler* de départ par « 1ʳᵉ annulation gratuite sur chaque pic et sur l'heure de pointe ». | 150 J · Après PA5 | `Δp ≈ 0` `*[estimation]*` (sécurité tardive) | Aucun (famille b). |
| **PA25** | **Courtoisie au kiosque** *(PA6)* | Remplace les 2 relances globales par « 1ʳᵉ relance gratuite à chaque kiosque + 1 relance de cartes ». | 150 J · Après PA6 | `Δp ≈ 0` `*[estimation]*` (orienté achats) | Aucun (entre niveaux). |
| **PA26** | **Dernier sursaut** *(PA16)* | Garde 3 points de patience, mais la 1ʳᵉ défaite sur l'heure de pointe ne coûte aucun point et rend +1 *Annuler*. | 150 J · Après PA16 | `Δp ≈ 0` `*[estimation]*` (assure le boss final) | Aucun (hors niveau). |
| **PA27** | **Étal d'occasion** *(PA11)* | Remplace la remise −2 tickets par +2 articles supplémentaires au kiosque (7 au lieu de 5) dont 1 à moitié prix. | 150 J · Après PA11 | `Δp ≈ 0` `*[estimation]*` (profondeur de choix) | Aucun (plancher 1 ticket conservé). |
| **PA28** | **Panier d'outils** *(PA12)* | Remplace les 2 bonus du Coffre de service par un lot fixe (+1 *Aimant*, +1 *Grue*, pas de *+ Place* de départ). | 150 J · Après PA12 | `Δp ≈ 0` `*[estimation]*` (style chirurgical) | Aucun (*Grue* vérifiée à l'étape 0). |

---

## 3. La courbe run par run (tenue de la cible « 2 sur 3 »)

### Résolution du conflit 2/3 vs méta verticale

Sur 8 niveaux avec `L` points de patience (`k = L - 1` échecs permis, niveau rejoué depuis le début selon Q3a), la probabilité de gagner la Tournée vaut :

$$P(\text{victoire} \mid p, 8, k) = \sum_{j=0}^{k} \binom{7 + j}{j} p^8 (1 - p)^j$$

- **Base nue légèrement tendue (`p₀ = 0,735` `*[estimation]*`, 3 points → 48,1 % *(calcul)*)** : on gagne presque une run sur deux dès le départ (zéro mur de grind), tout en ressentant immédiatement chaque achat du Palier I.
- **Plafond A0 à exactement 2/3** : le Palier I complet (+0,065 `*[estimation]*`) amène `p_eff = 0,800` → **67,8 %** *(calcul)*. Rester en A0 ne débloque pas le Palier II : la Tournée de base ne peut jamais devenir triviale.
- **Montée en Affluence** : dès que le joueur active les panneaux pour débloquer les Paliers II et III, le surcoût des panneaux absorbe la puissance supplémentaire et maintient sa réussite dans une bande tendue de **55 % à 68 %**.

### Barème de gains en Jetons `*[estimation]*`

| Affluence (`A`) | Multiplicateur | Défaite niv. 2 | Défaite niv. 4 | Défaite niv. 6 | Victoire (niv. 8) | Prime 1ʳᵉ victoire |
|---|---:|---:|---:|---:|---:|---:|
| A0 | ×1,00 | 4 J | 11 J | 18 J | 30 J | 15 J |
| A2 | ×1,30 | 5 J | 14 J | 23 J | 39 J | 25 J |
| A3 | ×1,45 | 6 J | 16 J | 26 J | 44 J | 30 J |
| A5 | ×1,75 | 7 J | 19 J | 32 J | 52 J | 40 J |
| A6 | ×1,90 | 8 J | 21 J | 34 J | 57 J | 45 J |
| A9 | ×2,35 | 9 J | 26 J | 42 J | 70 J | 60 J |

### Trajectoire type (runs 1, 5, 10, 20, 40, 80)

Les taux de victoire sont calculés à habileté humaine constante par la formule binomiale à partir des paramètres `Δp` `*[estimation]*` (hors effet variable de la Boîte à gants `PA21`, qui apporte un léger surcroît de confort dès A2).

| Run | Affluence jouée | Jetons cumulés / dépensés `*[estimation]*` | Possessions au Dépôt | `p_eff` / Patience | Réussite au palier *(calcul)* | Si retour A0 *(calcul)* | Objectif du moment |
|---:|:---:|---:|---|:---:|---:|---:|---|
| **1** | A0 | 0 / 0 J | 0/18 (départ nu) | 0,735 / 3 pts | **48,1 %** | 48,1 % | Acheter `PA1` (15 J) dès la 1ʳᵉ séance ; 1ʳᵉ victoire. |
| **5** | A0 | ~101 / 70 J | 3/18 (`PA1`, `PA2`, `PA3`) + `PA19` | 0,770 / 3 pts | **58,6 %** | 58,6 % | Boucler le Palier I (`PA4`–`PA6`). |
| **10** | A0 | ~217 / 210 J | **6/18 (Palier I complet)** + 1ᵉʳ scellé (`PA20`) | 0,800 / 3 pts | **67,8 %** | 67,8 % | Poser A2 (*Embouteillage*) pour ouvrir le Palier II et `PA21`. |
| **20** | A3 | ~575 / 470 J | 9/18 (T1 + `PA7`, `PA8`, `PA9`) + `PA21`, `PA22` | 0,777 / 3 pts | **60,8 %** | 75,7 % | Finir le Palier II (`PA10`–`PA12`) ; viser A5. |
| **40** | A6 | ~1 424 / 1 280 J | 14/18 (T1–T2 + `PA13`, `PA14`) | 0,760 / 3 pts | **55,6 %** | 85,3 % | Acheter `PA16` (+1 patience) puis `PA18` (Place d'urgence). |
| **80** | A9 | ~3 539 / 3 400 J | **18/18 vertical** + 5/6 faces B (`PA23`–`PA27`) | 0,776 / 3 pts* | **60,5 %** | 97,8 % | 6ᵉ face B (`PA28`), A10–A12, records, Tournée du jour. |

*\*En A9, le panneau « Patience courte » (−1) annule le +1 de `PA16` : retour à 3 points de patience sous pression maximale.*

- **Durées visées `*[estimation]*`** (moyenne pondérée ~15,5 min/run : ~18 min par victoire, ~11 min par défaite) :
  - Palier I complet (run 10) : **~2,5 heures** `*[estimation]*`.
  - Arbre vertical complet 18/18 (run 65) : **~17 heures** (fourchette 13–20 h) `*[estimation]*`.
  - Cycle complet avec 6 faces B et maîtrise A9 (run 80) : **~21 heures** (fourchette 16–25 h) `*[estimation]*`.

---

## 4. Les paliers de défi (Affluence)

Les 5 panneaux du plan (somme = Affluence 9) sont calibrés dans la fourchette de 5 à 20 points du plan `(B)`, puis prolongés par 2 panneaux de fin de jeu pour les joueurs qui veulent dépasser A9 :

- **Correspondances (+1)** : `Δp = -0,016` `*[estimation]*` (−4,9 pts sur base 67,8 %).
- **Kiosque cher (+1)** : `Δp = -0,018` `*[estimation]*` (−5,5 pts).
- **Embouteillage (+2)** : `Δp = -0,035` `*[estimation]*` (−10,7 pts).
- **Travaux (+3)** : `Δp = -0,050` `*[estimation]*` (−15,2 pts).
- **Patience courte (+2)** : −1 point de patience (`k → k - 1`, soit −24,2 pts de 3 à 2 points, −16,1 pts de 4 à 3 points, calcul).
- **Panneaux de fin de jeu (+2 à +3, après victoire A9)** : ex. *Double pic* (+2, `Δp = -0,025` `*[estimation]*`, 2 mécaniques actives sur les niveaux 3 et 6) → ouvre **A11–A12**.

### Escalier d'Affluence et matrice de victoire *(calcul)*

| État du Dépôt | A0 (0 pan.) | A3 (*Travaux*) | A6 (*Tr+Em+Ki*) | A9 (5 pan.) | A11 (+*Double pic*) | Rôle du palier |
|---|---:|---:|---:|---:|---:|---|
| **Nu** (0/18) | **48,1 %** | 34,4 % | 22,4 % | 8,4 % | 6,4 % | Découverte (runs 1–4). |
| **Palier I** (6/18) | **67,8 %** | 52,6 % | 37,5 % | 16,4 % | 12,9 % | Cible 2/3 atteinte ; incite à passer à A2+. |
| **Paliers I+II** (12/18) | 82,0 % | **67,8 %** | 51,7 % | 25,7 % | 20,7 % | Milieu de parcours ; ouvre la route vers A5. |
| **Complet** (18/18) | 97,8 % | 92,3 % | 82,1 % | **60,5 %** | **52,9 %** | Sommet (A9 ~66 % `*[estimation]*` avec progrès humain). |

- **Tournée du jour** : équipement figé (nu ou Palier I standard) pour garantir l'équité sur la graine quotidienne.
- **Banc d'essai (`PA22`)** : permet de pratiquer le mur des niveaux 6–8 en 6 minutes `*[estimation]*` avant de tenter un nouveau record d'Affluence.

---

## 5. Ce qu'on mesure avec les bots (`genruns`)

L'outil `genruns` (brique B10 du plan) simule simultanément les niveaux et l'économie du Dépôt via quatre bancs de test :

1. **Calibration directe + bornes sur les bonus (1 000 runs par état).**
   - `PA16` (+1 patience), `PA18` (Place d'urgence 1×/run) et `PA13` (Ticket de reprise depuis la frise) sont simulés **exactement** par l'anticipateur.
   - Les outils humains (*Annuler*, *Trousse*, *Sonde*) sont encadrés par une **borne basse** (0 bonus joué) et une **borne haute** (1 niveau sauvé par *+ Place* + 1 mauvais coup rattrapé via tirage anticipateur profondeur 3 `*[estimation]*`).
   - L'impact de `PA21` (Boîte à gants) est mesuré en injectant 1 relique médiane dès le niveau 1.
2. **Monte Carlo sur 80 runs (1 000 campagnes virtuelles).**
   - Trois agents acheteurs : **glouton** (le moins cher), **optimal** (priorité patience / place d'urgence / annuler) et **conservateur** (reste longtemps en A0).
   - Vérifie le tempo réel : runs jusqu'au Palier I, Palier II, Palier III et 18/18.
3. **Matrice Méta × Affluence (4 états × 32 combinaisons de panneaux, 200 runs/cellule).**
   - Vérifie la séparation nette entre « nu » et « équipé » à chaque palier, et l'absence de combinaison dégénérée.
4. **Test de politique gloutonne au Kiosque et sur les faces B.**
   - Vérifie qu'avec `PA9` (+6 tickets) et `PA11` (−2 tickets), le joueur ne peut pas vider tout l'étal à chaque visite.
   - Vérifie qu'aucune face B (`PA23`–`PA28`) ne dépasse **75 %** de préférence face à sa face A.

### Cibles chiffrées et garde-fous

| Métrique mesurée | Cible | Correction si hors cible |
|---|---|---|
| Réussite A0 **nu** (anticipateur) | **42 % – 52 %** | Ajuster `look` de base de ±0,02. |
| Réussite A0 **Palier I complet** (borne réaliste) | **62 % – 72 %** | Ajuster le nombre de charges ou `PA1`–`PA6`. |
| Gain d'un poste isolé (hors `PA16` et `PA18`) | **+2 à +6 pts** de run | Réduire l'effet ou monter son palier si > 8 pts. |
| Part du kiosque achetable par visite (`PA9` + `PA11`) | **≤ 60 %** du stock | Remonter les prix de base au kiosque (+1 à +2 tickets). |
| Tempo du Palier I (agent moyen) | **8 – 12 runs** | Ajuster le gain/niveau ou les coûts T1. |
| Tempo de l'arbre vertical 18/18 | **55 – 70 runs** | Ajuster le multiplicateur (0,15) ou les coûts T3. |
| Réussite **A9 équipé** (borne haute bots) | **45 % – 65 %** | Recalibrer les panneaux ou `Embouteillage`. |
| Réussite **A9 nu** (0/18) | **3 % – 15 %** | Garantir que la méta reste décisive sans rendre A9 impossible. |
| **Télémétrie joueur réel** (écran de debug) | **≤ 75 %** sur 10 runs | Si > 75 % au palier courant, suggérer le panneau suivant au bilan. |

---

## 6. Tri des idées M1-x et M4-x

| ID | Décision | Justification / Intégration |
|---|---|---|
| **M1-1** | **Écartée** | Budget de Capacité remplacé par verrous d'Affluence (`M4-6`) + plafonds durs (`M4-9`) + interrupteur libre : plus sobre en portrait et compatible avec A9. |
| **M1-2** | **Retenue** | Intégrée sous forme des 6 faces B alternées (`PA23`–`PA28`) à bascule gratuite. |
| **M1-3** | **Retenue** | Déclinée en `PA2`, `PA4`, `PA5`, `PA8`, `PA12`, `PA13`, `PA14` sans jamais donner de + Place permanent. |
| **M1-4** | **Retenue** | `PA16` (Klaxon de réserve, +1 patience) en face A et `PA26` (Dernier sursaut, anti-heure de pointe) en face B. |
| **M1-5** | **Retenue** | Déclinée en `PA1`, `PA7`, `PA9`, `PA11`, `PA17` + faces B `PA23` et `PA27`. |
| **M1-6** | **Retenue** | Intégrée en `PA3`, `PA6` (cartes/kiosque), `PA15` (carrefour) + face B `PA25`. |
| **M1-7** | **Retenue** | Intégrée en `PA20` (Casiers scellés, 1 à 3 reliques bannies, débloqués via la Collection). |
| **M1-8** | **Retenue** | Face A retenue dans `PA19` (Bulletin de trafic) ; face B écartée pour éviter la double génération sur mobile. |
| **M1-9** | **Retenue** | Intégrée en `PA10` (Quatrième voie, grille 2×2 au Palier II). |
| **M1-10** | **Retenue** | Intégrée en `PA21` (Boîte à gants, 1 relique reportée 1 seule fois, débloquée à A ≥ 2). |
| **M1-11** | **Plus tard** | La Patine des reliques (rang II) ajoute une 2ᵉ couche verticale ; à envisager après équilibrage des 18 rangs. |
| **M1-12** | **Retenue** | Le Carnet de primes (3 objectifs actifs) débloque `PA19` et guide les premières runs sans grind. |
| **M1-13** | **Écartée** | Double monnaie remplacée par une seule monnaie (`M4-1`) + verrous d'Affluence (`M4-6`), plus lisible sur téléphone. |
| **M1-14** | **Plus tard** | La Prolongation (niveaux 9–10) est une bonne extension post-A9, hors socle initial pour garder les runs courtes. |
| **M1-15** | **Retenue** | Reprise et chiffrée par la courbe progressive de Jetons (`M4-2`, `M4-4`, `M4-5`). |
| **M1-16** | **Plus tard** | Les Badges de régulateur asymétriques apporteront un fort second souffle à l'étape 5/7 après le socle vertical. |
| **M1-17** | **Retenue** | Intégrée en `PA22` (Banc d'essai des niveaux 6–8, gains réduits, aucun record). |
| **M1-18** | **Plus tard** | Démarrer avec une grille 2×5 sobre ; habiller le Dépôt vectoriel en 5 postes une fois les valeurs validées. |
| **M1-19** | **Retenue** | Les paliers de Collection (8 / 16 / 24 entrées) débloquent gratuitement les 3 emplacements de `PA20`. |
| **M1-20** | **Écartée** | Pas de conversion vers la Boutique d'étoiles afin de préserver l'étanchéité totale entre campagne et Tournée. |
| **M4-1** | **Retenue** | Une seule monnaie dédiée : les Jetons de dépôt, étanche avec la campagne. |
| **M4-2** | **Retenue** | Barème progressif à l'avancement (2 J/niv., +3/quartier, +8 heure de pointe). |
| **M4-3** | **Retenue** | Zéro conversion des tickets et bonus non dépensés en fin de run. |
| **M4-4** | **Retenue** | Multiplicateur d'Affluence `× (1 + 0,15 × A)` sur les Jetons. |
| **M4-5** | **Retenue** | Primes de première victoire (`15 + 5 × A`) avec versement rétroactif des paliers sautés. |
| **M4-6** | **Retenue** | Trois paliers du Dépôt verrouillés par l'Affluence (A0, A ≥ 2, A ≥ 5). |
| **M4-7** | **Retenue** | Prix fixes en courbe géométrique (210 J / 640 J / 1 800 J), zéro piège d'ordre d'achat. |
| **M4-8** | **Retenue** | Amorce rapide dès la 1ʳᵉ session (`PA1` à 15 J, `PA2` à 25 J). |
| **M4-9** | **Retenue** | Plafonds durs sur `PA16` (+1 patience max) et `PA18` (1 Place d'urgence/run max). |
| **M4-10** | **Retenue** | Interrupteur gratuit et bascule face A/B sur chaque poste acheté. |
| **M4-11** | **Retenue** | Les 6 faces B (`PA23`–`PA28`, 900 J) forment le puits horizontal de fin de courbe. |
| **M4-12** | **Plus tard** | Puits cosmétique de prestige interne au Dépôt au-delà de 3 550 J, à brancher après le cœur de boucle. |
| **M4-13** | **Retenue** | Équipement standardisé en Tournée du jour pour garantir l'équité quotidienne. |
| **M4-14** | **Retenue** | Planchers au kiosque (1 ticket min., patience min. 4, prix de base ≥ 3). |
| **M4-15** | **Retenue** | Télémétrie locale par tranches de 10 runs dans l'écran de debug pour recalibrer sur le joueur réel. |
| **M4-16** | **Retenue** | Sauvegarde séparée et versionnée `bouchon_meta_v1`, écrite atomiquement au bilan. |

---

## 7. Questions fermées pour le joueur

1. **Règle d'équipement du Dépôt avant une run :**
   - **(a) Tout cumulable par paliers d'Affluence + interrupteur gratuit et faces A/B** *(Recommandé : zéro calcul d'allocation sur téléphone, compatibilité directe avec la montée jusqu'à A9)*.
   - **(b) Budget de Capacité plafonné (façon *Hades II*)** où l'on ne peut activer qu'une partie de ses modules à chaque run.

2. **Point de départ de la Tournée nue (run 1, A0) :**
   - **(a) Micro-rampe : ~48 % au run 1 → 67 % (2/3) au run 10** *(Recommandé : sensation immédiate de monter en puissance dès la première soirée sans mur de grind)*.
   - **(b) Départ directement à ~65–67 % au run 1**, la méta servant presque aussitôt à monter en Affluence (moins de ressenti vertical en A0).

3. **Durée de l'arbre vertical complet (18 rangs) :**
   - **(a) Cycle long (~65 runs / 17 h `*[estimation]*` pour 18/18, ~80 runs avec les 6 faces B)** *(Recommandé : laisse le temps d'apprécier chaque palier d'Affluence jusqu'à A9)*.
   - **(b) Cycle condensé (~35 runs / 9 h `*[estimation]*` pour 18/18)** en divisant environ par deux les coûts des Paliers II et III.

4. **Boîte à gants (`PA21`, conserver 1 relique d'une run à la suivante) :**
   - **(a) Incluse dès le premier lot du Dépôt (débloquée à A ≥ 2)** *(Recommandé : crée le lien vivant le plus fort entre deux runs, sans empilement permanent)*.
   - **(b) Reportée en lot 2** avec les Badges de régulateur pour garder la première version du Dépôt strictement centrée sur les 18 rangs.

5. **Équipement en Tournée du jour (étape 5) :**
   - **(a) Palier I standard pour tous** *(Recommandé : préserve le plaisir des outils de confort de base — 1 relance, 1 Sonde, 3 Annuler — tout en garantissant l'équité)*.
   - **(b) Mode nu (0 amélioration du Dépôt)** pour un défi quotidien pur.
