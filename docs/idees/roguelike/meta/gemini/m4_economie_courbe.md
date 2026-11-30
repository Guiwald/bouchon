# L'économie et la courbe de progression de la Tournée

## 1. Le conflit à résoudre

### Le problème mathématique

Deux décisions du joueur s'opposent directement :
- gagner environ **deux Tournées sur trois** (67 %) sur la Tournée réglée pour lui (Q2) ;
- obtenir entre les runs une **méta-progression verticale** qui rend durablement plus fort pour aller plus loin.

Dans le modèle du plan (8 niveaux, 3 points de patience, soit $k = 2$ échecs permis), un taux par niveau de $p = 0,80$ donne déjà **67,8 %** de réussite de run (calcul). Or une méta verticale agit très vite sur cette courbe :
- ajouter **+1 point de patience** ($3 \to 4$) à $p = 0,80$ fait bondir la réussite de **67,8 % à 83,9 %** (+16,1 points, calcul) ;
- y ajouter des outils qui relèvent $p$ de $0,80$ à $0,85$ monte la réussite à **93,1 %** (calcul).

Sans contrepoids, la méta crée une **courbe de difficulté inversée** (*inverse difficulty curve*) : difficile au début, puis triviale une fois les améliorations achetées ([Game Developer](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHY9ZeFALcMS1AjBhLOayI_wNQEgExGbu6O2LUJ0KRoFnMwYLd1O714tWsF1CSeoEAWaSblQn6_IgsIWJv_sxzVn__ocaeSH7ZQEtW7fotd2mEZflXooIpyXXpwRtTYMeuAYJGhX1K-yMEKWv0O8EJq4kOj1zL4vocxUD6MZO5_Nw==)). Les bonus redeviennent inutiles, ce qui ramène au défaut de la v0.1.

### Trois façons de résoudre le conflit

| Option | Principe | Avantages | Inconvénients |
|---|---|---|---|
| **A. Rampe d'accès** (modèle *Rogue Legacy*) | La Tournée démarre dure (~30–35 % au run 1, $p \approx 0,68$ *[estimation]*). La méta comble l'écart jusqu'à ~67 % vers la run 25. | Sensation immédiate de progrès ; chaque défaite rapporte (*failing upwards*). | Risque de « mur de grind » au début ([Game Developer](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGLHJsQhK_pDML3GOPT_L1cFVvGib-JgBCTzpKqyBpTLY-NDPEVg3Rr0Qc9prUw2TQ_dYxQ0xGe6bHsYDGt__Q5dsWOFjfs4mwreFLuTqAAz_1tbGfcsBQEce4FUVNIDaxzYnDOGofGUa1T9T7SsIN2aeuueJpB5834uvvY_JXRogKFwrP85OE=)). Une fois à 67 %, la méta s'arrête ou casse le jeu. |
| **B. Escalier d'Affluence** (modèle *Hades* + *Dead Cells*) | La base reste autour de 2/3. La méta verticale s'ouvre par paliers liés aux **panneaux d'affluence** et sert à absorber leur surcoût. | Pas de grind obligatoire en base ; 60–80 runs utiles ; la cible ~2/3 tient sur chaque palier d'affluence maîtrisé. | Sans verrou de palier, farmer l'Affluence 0 permettrait de suréquiper et banaliser l'Affluence 0. |
| **C. Tournée qui s'allonge** | On commence à 6 niveaux (~65–70 %), puis la méta rend tenables des Tournées de 8, 10 et 12 niveaux. | « Aller plus loin » pris au sens littéral ; très lisible. | Contredit les sessions courtes sur téléphone : 12 niveaux = 25–35 min *[estimation]*. À 12 niveaux et 3 points, 2/3 exige $p \approx 0,86$ (calcul), donc des niveaux mous ou une défaite très amère au 11ᵉ niveau. |

### Recommandation : l'Option B avec micro-rampe initiale (« Double rampe Équipement × Affluence »)

La meilleure solution combine **une micro-rampe douce au départ** et **l'escalier d'Affluence verrouillé par paliers** :
1. **Runs 1 à 10 (Affluence 0, Palier I du Dépôt).** Le joueur part nu légèrement sous la cible : $p_0 = 0,735$ *[estimation]*, 3 points de patience, soit **48,1 %** de réussite (presque une run sur deux). En 8 à 10 runs, les six premières améliorations bon marché le hissent exactement à **67,8 % (2/3)**. Il ressent vite la progression verticale, sans mur de grind.
2. **Verrou de palier façon Forge légendaire de *Dead Cells*.** Dans *Dead Cells*, la Forge plafonne la qualité d'équipement tant que le joueur ne monte pas en Cellules de Boss ([Dead Cells Wiki](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQH-kg8gY2m-oE3BHEq8dkmLiGpD7CIW7enysLllXDgrIsd5rM-n7Kts_B5szrB_cV90FjvgE2QbLmUBeOIsXif6_Gy7uYoybujNtjkedycp34Ha2pNnfhBO8mI-L8Efu3nC0YJ0C8U=)). Ici, le **Palier II** du Dépôt s'ouvre après une victoire en **Affluence ≥ 2**, et le **Palier III** après une victoire en **Affluence ≥ 5**. Rester en Affluence 0 bloque donc la puissance au Palier I (plafond à **67,8 %**).
3. **Runs 11 à 80 (Affluence 2 à 9+, Paliers II et III).** Chaque nouveau panneau d'affluence réduit le taux de victoire et augmente les gains de méta-monnaie (comme les Cellules de Boss et le Pacte de *Hades*, [Bullet Haven](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQF_kco_jKTkDbF-_a-jVB9FieS3_eE0_EiBvIAgMu9ctihIhSVqoM-PcN7finruTmJvziF5QeRM86oyaCmxG4fSKweVYT_5SpsIur1HpNNFbdIxZOnEHJngOMVoTORhPShnj2X5k8cNmDZ1F92PGGFS-PlxzkXBQHT9zCXdj6b8BjPsJLOUPFg2)). Les Paliers II et III compensent cette hausse pour maintenir le joueur dans une bande tendue de **55 % à 70 %** jusqu'à l'Affluence 9 (tous les 5 panneaux du plan actifs).

---

## 2. Le modèle chiffré

### Formules du modèle de run

Une Tournée compte $N = 8$ niveaux et $L$ points de patience ($k = L - 1$ échecs permis). Chaque défaite fait rejouer le niveau depuis le début (Q3 = a). En essais indépendants de probabilité $p$, gagner la run équivaut à réussir 8 niveaux avant le $(k + 1)$-ième échec (loi binomiale négative), ce qui équivaut exactement à réussir au moins 8 essais sur $N + k$ (queue binomiale) :

$$P(\text{victoire} \mid p, N, k) = \sum_{j=0}^{k} \binom{N - 1 + j}{j} p^N (1 - p)^j = \sum_{m=N}^{N+k} \binom{N + k}{m} p^m (1 - p)^{N + k - m}$$

Quand un effet ne porte que sur un niveau précis (par exemple la *Place de secours* sur l'heure de pointe), les probabilités $p_1, \dots, p_8$ diffèrent. On calcule alors par programmation dynamique : la probabilité de franchir le niveau $i$ avec exactement $f$ échecs vaut $(1 - p_i)^f p_i$, et on somme les combinaisons telles que $\sum_{i=1}^{8} f_i \le k$.

Le modèle fixe $p_{\text{eff}} = p_0 + \Delta p_{\text{méta}} + \Delta p_{\text{affluence}}$, avec une base nue réglée à $p_0 = 0,735$ *[estimation]* (48,1 % à 3 points) et une habileté humaine tenue constante pour isoler l'effet pur de la méta.

### Effets des panneaux d'affluence retenus pour le calcul

En cohérence avec le plan (§5.15 et §7.6 : 5 à 20 points retirés par panneau sur la base), les 5 panneaux du plan (somme = Affluence 9) sont calibrés ainsi *[estimation]* :
- **Correspondances (1)** : $\Delta p = -0,016$ (−4,9 pts à $p = 0,80$) ;
- **Kiosque cher (1)** : $\Delta p = -0,018$ (−5,5 pts) ;
- **Embouteillage (2)** : $\Delta p = -0,035$ (−10,7 pts) ;
- **Travaux (3)** : $\Delta p = -0,050$ (−15,2 pts) ;
- **Patience courte (2)** : $-1$ point de patience ($k \to k - 1$, soit −24,2 pts de 3 à 2 points, ou −16,1 pts de 4 à 3 points).
- Somme en **Affluence 9** : $\Delta p = -0,119$ et $-1$ point de patience. Deux panneaux de fin de jeu ajoutés au catalogue (ex. *Double pic* +2, $\Delta p = -0,025$) ouvrent l'**Affluence 11** ($\Delta p = -0,144$ et $-1$ patience).

### Taux de victoire selon l'état de la méta et l'Affluence (calcul)

| État du Dépôt (méta verticale) | Gain cumulé *[estimation]* | A0 (0 pan.) | A3 (Travaux) | A6 (Tr+Em+Ki) | A9 (5 pan.) | A11 (fin de jeu) |
|---|---:|---:|---:|---:|---:|---:|
| **Nu** (0/18 rangs, run 1) | $\Delta p = 0$, 3 pts | **48,1 %** | 34,4 % | 22,4 % | 8,4 % | 6,4 % |
| **Palier I complet** (6/18, run 10) | $+0,065$, 3 pts | **67,8 %** | 52,6 % | 37,5 % | 16,4 % | 12,9 % |
| **Paliers I+II** (12/18, run 28) | $+0,115$, 3 pts | 82,0 % | **67,8 %** | 51,7 % | 25,7 % | 20,7 % |
| **Dépôt complet** (18/18, run 65+) | $+0,160$, 4 pts | 97,8 % | 92,3 % | 82,1 % | **60,5 %** | **52,9 %** |

*Lecture de la diagonale en gras* : à chaque palier d'Affluence visé, le joueur équipé retombe dans une zone de **53 % à 68 %** (centrée sur ~2/3). Sans méta, l'Affluence 9 n'est gagnée qu'à **8,4 %** ; avec le Dépôt complet, elle devient jouable à **60,5 %** (et environ ~66 % *[estimation]* en comptant le progrès d'adresse humaine).

### Monnaie de méta-progression : les Jetons de dépôt

Une seule méta-monnaie consommable, les **Jetons**, strictement séparée des étoiles de la campagne et des tickets intra-run. Les tickets et bonus non utilisés en fin de run ne se convertissent pas en Jetons (anti-thésaurisation).

- **Gain de base par run** :
  - **2 Jetons par niveau franchi** (0 à 16 Jetons) ;
  - **+3 Jetons** par quartier complet (niveaux 3 et 6, soit +6 max) ;
  - **+8 Jetons** pour l'heure de pointe réussie (niveau 8).
  - Total de base : **30 Jetons** par victoire ; **11 Jetons** en moyenne sur une défaite au niveau 4 (environ 37 % d'une victoire : l'échec reste productif, mais l'abandon rapide au niveau 1 ne rapporte que 2 Jetons).
- **Multiplicateur d'Affluence** : $\times (1 + 0,15 \times A)$, arrondi à l'entier.
- **Prime de première victoire** (versée une seule fois par palier d'Affluence battu pour la première fois) : $15 + 5 \times A$ Jetons (de 15 J en A0 à 60 J en A9).

| Affluence ($A$) | Multiplicateur | Défaite niv. 2 | Défaite niv. 4 | Défaite niv. 6 | Victoire (niv. 8) | Prime 1ʳᵉ victoire |
|---|---:|---:|---:|---:|---:|---:|
| A0 | ×1,00 | 4 J | 11 J | 18 J | 30 J | 15 J |
| A2 | ×1,30 | 5 J | 14 J | 23 J | 39 J | 25 J |
| A3 | ×1,45 | 6 J | 16 J | 26 J | 44 J | 30 J |
| A5 | ×1,75 | 7 J | 19 J | 32 J | 52 J | 40 J |
| A6 | ×1,90 | 8 J | 21 J | 34 J | 57 J | 45 J |
| A7 | ×2,05 | 8 J | 23 J | 37 J | 61 J | 50 J |
| A9 | ×2,35 | 9 J | 26 J | 42 J | 70 J | 60 J |

### Catalogue et courbe de coûts du Dépôt

Le Dépôt compte **10 postes** (lisible en grille 2×5 en portrait), soit **18 rangs verticaux** répartis en 3 paliers à coûts croissants (inspirés de la progression exponentielle du Miroir de *Hades* — 30 / 500 / 1 000 Ténèbres pour *Death Defiance*, [Basically Average](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFgkepJJfp8nJQlFuY6U_LC4EI6t1UcARntA-y3-BQtIoCgsTGfj-wMHyw-zohJh4hO6qcQUIy7kU9gbClOdGqMtp5wUImLDguMv0gXE-DM88jysZXha5lhyFtT6NCLjePDcP_GqSrG1FCPrkLTGA==) — et des paliers 500 / 3 000 / 10 000 de la Forge de *Dead Cells*, [Dead Cells Wiki](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQH-kg8gY2m-oE3BHEq8dkmLiGpD7CIW7enysLllXDgrIsd5rM-n7Kts_B5szrB_cV90FjvgE2QbLmUBeOIsXif6_Gy7uYoybujNtjkedycp34Ha2pNnfhBO8mI-L8Efu3nC0YJ0C8U=)) :

- **Palier I (ouvert dès A0 — 6 rangs, 210 Jetons, $\Delta p = +0,065$ *[estimation]*)** : Bourse I (15 J), Annuler I (25 J), Relance cartes I (30 J), Sonde I (35 J), Annuler II (50 J), Relance cartes II (55 J).
- **Palier II (débloqué après 1 victoire à A ≥ 2 — 6 rangs, 640 Jetons, $\Delta p = +0,050$ *[estimation]*)** : Remise kiosque I (75 J), Trousse élargie I (90 J), Bourse II (95 J), 4ᵉ carte (110 J), Remise kiosque II (125 J), Trousse élargie II (145 J).
- **Palier III (débloqué après 1 victoire à A ≥ 5 — 6 rangs, 1 800 Jetons, $\Delta p = +0,045$ *[estimation]* et +1 patience)** : Ticket de reprise offert (200 J), Sonde II (230 J), Relance carrefour (270 J), Klaxon de réserve +1 patience (320 J), Prime de maîtrise +1 ticket/par (360 J), Place de secours 1×/run (420 J).
- **Total vertical** : **2 650 Jetons** (rendement décroissant fort : 32 J par $+0,01$ de $p$ au Palier I, 128 J au Palier II, ~400 J au Palier III hors patience).
- **Puits horizontal de fin de courbe (runs 65–80)** : **6 variantes alternées** (150 J chacune, **900 Jetons** total), sur le modèle des faces vertes du Miroir de *Hades* ([Bullet Haven](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQF_kco_jKTkDbF-_a-jVB9FieS3_eE0_EiBvIAgMu9ctihIhSVqoM-PcN7finruTmJvziF5QeRM86oyaCmxG4fSKweVYT_5SpsIur1HpNNFbdIxZOnEHJngOMVoTORhPShnj2X5k8cNmDZ1F92PGGFS-PlxzkXBQHT9zCXdj6b8BjPsJLOUPFg2)). Chaque variante remplace un poste par un effet alternatif de puissance équivalente (ex. échanger la Bourse de départ contre « +50 % à la revente au kiosque »). Total global : **3 550 Jetons**.

### Tableau de progression run par run

Simulation en espérance de gains sur la trajectoire type d'un joueur qui monte progressivement en Affluence à mesure que les paliers s'ouvrent (les taux sont calculés par la formule binomiale à partir des $\Delta p$ *[estimation]*) :

| Run | Affluence jouée | Jetons cumulés / dépensés | Possessions au Dépôt | $p_{\text{eff}}$ / Patience | Réussite attendue (au palier) | Réussite si retour A0 | Ce qui reste à viser |
|---:|:---:|---:|---|:---:|---:|---:|---|
| **1** | A0 | 0 / 0 J | 0/18 (départ nu) | 0,735 / 3 pts | **48,1 %** | 48,1 % | Acheter Bourse I (15 J) dès la 1ʳᵉ ou 2ᵉ run ; gagner sa 1ʳᵉ Tournée. |
| **5** | A0 | ~101 / 70 J | 3/18 : Bourse I, Annuler I, Relance I | 0,770 / 3 pts | **58,6 %** | 58,6 % | Finir le Palier I (Sonde I, Annuler II, Relance II). |
| **10** | A0 | ~217 / 210 J | **6/18 (Palier I complet)** | 0,800 / 3 pts | **67,8 %** | 67,8 % | Poser Affluence 2 (*Embouteillage*) pour débloquer le Palier II. |
| **20** | A3 | ~575 / 470 J | 9/18 : Palier I + Remise I, Trousse I, Bourse II | 0,777 / 3 pts | **60,8 %** | 75,7 % | Finir le Palier II (4ᵉ carte, Remise II, Trousse II) ; viser A5. |
| **40** | A6 | ~1 424 / 1 280 J | 14/18 : Paliers I–II + Ticket reprise, Sonde II | 0,760 / 3 pts | **55,6 %** | 85,3 % | Acheter *Klaxon de réserve* (+1 patience) puis *Place de secours*. |
| **80** | A9 | ~3 539 / 3 400 J | **18/18 vertical** + 5/6 variantes alternées | 0,776 / 3 pts* | **60,5 %** | 97,8 % | 6ᵉ variante, panneaux endgame A10–A12 (~52,9 % en A11), records, Tournée du jour, prestige cosmétique. |

*\*En A9, le panneau « Patience courte » (−1) annule le +1 du Klaxon de réserve : on revient à 3 points de patience, sous pression maximale.*

### Durée totale visée *[estimation]*

- Une victoire dure environ **18 min** *[estimation]* (plan §5.1 : 15 à 20 min) ; une défaite survient en moyenne après 4,2 à 4,5 niveaux franchis (calcul), soit environ **11 min** *[estimation]*.
- Durée moyenne pondérée par run : **~15,5 min** *[estimation]*.
- **Palier I complet (run 10)** : **~2,5 heures** *[estimation]*.
- **Arbre vertical complet (run 65)** : **~17 heures** *[estimation]* (fourchette **13 à 20 heures** *[estimation]*).
- **Cycle complet avec variantes et maîtrise A9 (run 80)** : **~21 heures** *[estimation]* (fourchette **16 à 25 heures** *[estimation]*).

---

## 3. Traduction en jeu des améliorations

Toutes les améliorations ci-dessous appartiennent à la **famille (b) du plan (marge pure)** ou agissent entre les niveaux. **Aucune ne modifie le modèle du solveur ni la preuve** : chaque niveau reste prouvé gagnable avec les seules places ouvertes et sans aucun bonus.

| Type d'amélioration | Effet exact en jeu | Rangs & coût | Effet chiffré sur $p$ / run *(à base 48,1 % → 67,8 %)* | Garantie « prouvé sans bonus » |
|---|---|---:|---|---|
| **Klaxon de réserve** (+1 patience) | Passe la jauge de départ de 3 à 4 points ($k : 2 \to 3$). Plafonné à +1. | 1 rang (320 J, T3) | $\Delta p = 0$, $k : 2 \to 3$. **+19,0 pts** à $p=0,735$ ; **+16,1 pts** à $p=0,800$ (calcul exact). | **Conservée.** Hors niveau ; ne touche aucun coup. |
| **Place de secours** (1×/run) | Une fois par run, ouvre une place cadenassée pour le niveau en cours sans dépenser de *+ Place*. Plafonné à 1×/run. | 1 rang (420 J, T3) | Mesure v0.3.1 : +1 place vaut +0,22 sur un niveau Difficile. Par calcul hétérogène sur 1 niveau clé (heure de pointe) : **+5,3 à +7,9 pts** de réussite de run ($\Delta p_{\text{eff}} \approx +0,022$ *[estimation]*). | **Conservée.** Ouverture après génération ; modèle et frise restent justes. |
| **Annuler renforcé** (charges au départ) | Ajoute +1 puis +2 charges d'*Annuler* dans la réserve de départ (2 → 3 → 4). | 2 rangs (25 / 50 J, T1) | $\Delta p \approx +0,015$ puis $+0,010$ *[estimation]* ; **+4,5 pts** puis **+7,5 pts** cumulés (calcul). | **Conservée.** Rattrape un faux pas humain sans changer le plateau. |
| **Trousse élargie** (bonus utilitaires) | R1 : +1 bonus tiré au départ ; R2 : +1 bonus au choix (Aimant, Grue, Mélanger ou *+ Place*). | 2 rangs (90 / 145 J, T2) | $\Delta p \approx +0,012$ puis $+0,006$ *[estimation]* ; **+3,6 pts** puis **+5,4 pts** cumulés. | **Conservée.** *+ Place* et *Aimant* déjà prouvés sûrs (plan §5.4) ; *Grue* et *Mélanger* à vérifier à l'étape 0. |
| **Relances** (cartes et carrefour) | R1/R2 : 1 puis 2 relances de cartes ou de kiosque par run ; R3 : 1 relance de carrefour par quartier. | 3 rangs (30 / 55 J T1 ; 270 J T3) | $\Delta p \approx +0,012 / +0,010 / +0,006$ *[estimation]* ; **+3,6 / +6,6 / +8,4 pts** cumulés (lisse la variance entre niveaux). | **Conservée.** Agit uniquement entre les niveaux, sur graine déterministe. |
| **4ᵉ choix de carte** | Propose 4 récompenses au lieu de 3 après chaque niveau (et une option de plus au sac). | 1 rang (110 J, T2) | $\Delta p \approx +0,010$ *[estimation]* ; **+3,0 pts** (augmente la fréquence des synergies utiles). | **Conservée.** Tirage entre niveaux. |
| **Sonde embarquée** | R1 : 1 sonde gratuite au départ ; R2 : 1 sonde rechargée à chaque quartier (3/run). | 2 rangs (35 J T1 ; 230 J T3) | $\Delta p \approx +0,010$ puis $+0,006$ *[estimation]* ; **+3,0 pts** puis **+4,8 pts** cumulés (évite de brûler un bonus trop tôt ou trop tard). | **Conservée.** Appelle `solve_state` en lecture seule (50 000 nœuds). |
| **Remise kiosque** | Réduit le prix de tous les articles au kiosque de 1 puis 2 tickets (plancher 1 ticket). | 2 rangs (75 / 125 J, T2) | $\Delta p \approx +0,009$ puis $+0,007$ *[estimation]* ; **+2,7 pts** puis **+4,8 pts** cumulés (permet 1 à 2 achats de plus par run). | **Conservée.** Purement économique, entre niveaux. |
| **Bourse & Prime de maîtrise** | R1/R2 : +3 puis +6 tickets au départ ; R3 : +1 ticket par niveau tenu au par. | 3 rangs (15 J T1 ; 95 J T2 ; 360 J T3) | $\Delta p \approx +0,008 / +0,006 / +0,004$ *[estimation]* ; **+2,4 / +4,2 / +5,4 pts** cumulés (récompense la propreté de jeu). | **Conservée.** Mesuré sur l'occupation déjà calculée. |
| **Ticket de reprise offert** | 1 ticket de reprise gratuit par run (sur défaite, paie le point de patience mais repart de la frise). | 1 rang (200 J, T3) | $\Delta p \approx +0,007$ *[estimation]* ; **+2,1 pts** (réduit l'échec en cascade sur un pic ; économise un achat au kiosque). | **Conservée.** Utilise la frise de `solve_state`. |
| **Variantes alternées** (fin de jeu) | 6 effets de remplacement (ex. −1 Annuler au départ contre +1 Grue ; Bourse troquée contre +50 % à la revente). | 6 × 150 J (après 18/18) | $\Delta p \approx 0$ *[estimation]* (puissance neutre, variété horizontale de style). | **Conservée.** Échanges d'outils de famille (b). |

---

## 4. Mesurer et calibrer avec les joueurs simulés (les bots)

Comme dans l'approche guidée par les données de *Slay the Spire* (plan §11.1 [28]) et les simulations Monte Carlo d'économies de jeu ([Machinations.io](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGX7X7bmBoQQD_min-dRYt3h91doJRSJFgnRsWaPpNwpjtzVb_WMyhpSKGt6kNX4h7c9U6ZFS4mogXZGiJa3Y7xHBLQnjGhwx74d5xkjDW75b4V9zMfYxrVJaH_eH4C6L-MXsls)), l'outil `genruns` du plan (brique B10) doit simuler à la fois les niveaux et la boucle économique.

### Les quatre simulations à faire tourner

1. **Calibration des effets mesurables directement (bots sans bonus + bornes).**
   - *Patience (+1)* et *Place de secours (1×/run)* se simulent **exactement** par l'anticipateur : on fait jouer 1 000 runs avec $k=3$ (au lieu de 2) et avec `+1 place` sur le niveau 8 (ou le premier pic échoué).
   - *Ticket de reprise* se simule en relançant l'anticipateur depuis l'état de la frise au lieu de l'état initial (déjà prévu en B10).
   - *Annuler*, *Trousse* et *Sonde* ne sont pas joués par les bots actuels : on modélise une **borne basse** (0 bonus joué) et une **borne haute** (1 niveau sauvé par *+ Place*, 1 mauvais coup annulé simulé par un tirage d'anticipateur à profondeur 3 sur le coup critique *[estimation]*).
2. **Simulation Monte Carlo de la trajectoire de 80 runs (1 000 campagnes virtuelles).**
   - Un agent économique achète les postes du Dépôt selon 3 profils : **glouton** (le moins cher disponible), **optimal** (priorité patience / place de secours / annuler) et **conservateur** (reste longtemps en A0).
   - On enregistre à chaque run : Jetons gagnés, rang atteint, nombre de runs avant Palier I complet, avant Palier III, et avant 18/18.
3. **Balayage de la matrice Méta × Affluence (4 états × 32 combinaisons de panneaux, 200 runs par cellule).**
   - Vérifie que chaque palier d'Affluence conserve un écart net entre « nu » et « équipé ».
4. **Test de la politique gloutonne au Kiosque avec Remises et Bourse.**
   - Vérifie qu'avec Remise II (−2 tickets) et Bourse II (+6 tickets), le joueur ne peut pas acheter **tout** le stock de chaque kiosque (sinon le choix au kiosque disparaît).

### Cibles chiffrées pour les bots

| Métrique mesurée | Cible | Action si hors cible |
|---|---|---|
| Réussite de run en A0 **nu** (anticipateur) | **42 % – 52 %** | Ajuster `look` de base (de ±0,02). |
| Réussite de run en A0 **Palier I complet** (borne réaliste) | **62 % – 72 %** | Ajuster les rangs du Palier I ou le nombre de charges. |
| Gain d'un poste individuel (hors *Klaxon* et *Place de secours*) | **+2 à +6 pts** de réussite | Réduire l'effet ou remonter son palier si > 8 pts. |
| Part du kiosque achetable par visite (avec Remise II + Bourse II) | **≤ 60 %** des articles | Monter le prix de base au kiosque de +1 à +2 tickets. |
| Runs pour boucler le Palier I (agent moyen) | **8 – 12 runs** | Ajuster le gain par niveau (2 J) ou les prix du Palier I. |
| Runs pour boucler l'arbre vertical (18/18) | **55 – 70 runs** | Ajuster le multiplicateur d'Affluence ($0,15$) ou les prix T3. |
| Réussite en **Affluence 9** avec Dépôt complet (borne haute bots) | **45 % – 65 %** | Réviser les panneaux ou la bande `look` d'Embouteillage. |
| Réussite en **Affluence 9 nu** (0/18) | **3 % – 15 %** | S'assurer que la méta reste utile sans rendre A9 impossible à un génie. |

### Garde-fous contre la banalisation

- **Plafond strict sur les deux leviers explosifs** : jamais plus de **+1 point de patience** permanent et jamais plus de **1 Place de secours** par run. (Dans la v0.3.1, +1 place *partout* faisait passer la réussite de run de 4 % à 48 % en Difficile : un tel effet en méta casserait le jeu.)
- **Verrou de palier par l'Affluence** : aucun joueur ne peut farmer l'Affluence 0 pour obtenir les Paliers II et III.
- **Zéro inflation cachée de l'ordre d'achat** : contrairement à *Rogue Legacy* (+10 or globaux par achat, [Rogue Legacy Wiki](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHMC8YCM3Naqy5cmshAnV7_oB4CmFyiO3W9JcWKmW_iJjYj8idbwxxG4oKvsNpoq3PLHncLlw3Qv8P1VrLHNEAt6_0C7GvA-qm4EvQie33GqyBqjqyaIAPCupS-2R5esuGPBw==)) ou *Vampire Survivors* (+10 % par rang total possédé, [Roosephu](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGPu2_406BEdUoEPgDusO95NMpXzMV1GnUPK1FrdYIX8jLfpLf1EW9p8voQV6sMJ6FyX6f2k7muEOcJt_7_WtBshlkvs4CrSgGH2VWiEAk6buu3CdRlQsAx5B1nd9lia7qm6MaGcPeYJfiNyNlArLrX8HXXEWgNZ4P8fo6LF634d9wAwFcmqW-vGIR5RX9j470=)), chaque rang a un **prix fixe**. Cela supprime le piège du « mauvais ordre d'achat » et évite de devoir tout rembourser pour optimiser.
- **Interrupteur individuel gratuit** : chaque poste acheté peut être coupé avant une run (comme le remboursement libre de *Vampire Survivors*, [Just Game Guides](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEcjZ9n2t5pmCaHvKYGAE5f0SEA6gz5xCvVhnfazNoFIwLgULQySGkdfzbHlgZl31r7AzBeXccHOV1t0K-5mKpK05EHE8JXJaAETmlQC9vxbLVml4g2m8SFp-TXO7H-nCnPUOfF1zvLtEFh_Li1BXLmdHRCyADpUKk=)) pour rejouer « nu » ou tester un défi pur.
- **Mesure sur le joueur réel** : si le joueur-propriétaire dépasse **75 %** de victoires sur 10 runs à son palier d'Affluence courant, l'écran de bilan lui propose directement le panneau suivant.

---

## 5. Seize règles d'économie concrètes (M4-1 à M4-16)

### M4-1 — Une monnaie dédiée : les Jetons de dépôt
- **Description** : La Tournée introduit une méta-monnaie propre, les **Jetons**, dépensée uniquement au Dépôt. Les étoiles de fin de run restent dédiées à la Boutique cosmétique, et les étoiles de la campagne n'entrent jamais au Dépôt.
- **Pourquoi** : Évite l'effondrement économique où un joueur déjà riche en étoiles de campagne achète toute la méta avant sa première Tournée (principe d'étanchéité des sources et puits, [Game Dev Essentials](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQG--3qy6RDq2lpPVWbsyFgTrhFnBujyIhb43pNoow71IYIrWF5wFMyNefkC5vilfGKKK9MP6PUDvDEcu5ttlt8E6BcDtKZv8IHEBvDyQVux7Gdfg91aDvQsqKFREzuiBMQ4FT5dasGgczz_o4HLC0cmXlzPmorttinl5WJSlqX1Zw8pmSF1KhwDwpa0x7DqA_7ITw==)).
- **Effet chiffré** : 0 transfert depuis la campagne ; départ garanti à 0 Jeton au run 1.
- **Taille** : S.
- **Risque** : Multiplication des monnaies à l'écran (parade : n'afficher les Jetons que dans le menu Tournée et au Dépôt, jamais sur le plateau).

### M4-2 — Revenu progressif à l'avancement (*failing upwards*)
- **Description** : Chaque niveau franchi rapporte 2 Jetons, chaque quartier bouclé +3 Jetons (niveaux 3 et 6), et l'heure de pointe +8 Jetons. Les Jetons sont crédités au bilan, victoire comme défaite.
- **Pourquoi** : Rend la défaite productive sans récompenser l'abandon rapide : perdre au niveau 5 rapporte 13 Jetons de base (43 % d'une victoire), contre 2 Jetons au niveau 1.
- **Effet chiffré** : 30 J par victoire A0 ; ~11 J en moyenne par défaite A0 (calcul à $p=0,735$).
- **Taille** : S.
- **Risque** : Tentation de « farmer » le quartier 1 puis d'abandonner (parade : la prime d'heure de pointe et le multiplicateur d'Affluence rendent une victoire 2,5 à 3 fois plus rentable à la minute *[estimation]*).

### M4-3 — Zéro conversion des tickets et bonus restants
- **Description** : Les tickets intra-run non dépensés et les charges de bonus restantes disparaissent à la fin de la Tournée, sans conversion en Jetons.
- **Pourquoi** : Fidèle au plan (§4.3) et à l'exigence que le joueur utilise enfin ses bonus. Convertir le surplus en méta-monnaie récompenserait la thésaurisation.
- **Effet chiffré** : 0 % de conversion ; maintient l'objectif du plan d'au moins 2 bonus consommés par run.
- **Taille** : S.
- **Risque** : Légère déception si le joueur finit avec 15 tickets inutilisés (parade : le kiosque du niveau 6 permet de tout dépenser avant le dernier quartier).

### M4-4 — Multiplicateur d'Affluence sur les Jetons
- **Description** : Le total de Jetons d'une run est multiplié par $1 + 0,15 \times A$, où $A$ est la somme des panneaux d'affluence actifs (arrondi à l'entier).
- **Pourquoi** : Principe « la difficulté est une monnaie » de *Dead Cells* ([Dead Cells Wiki](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQH-kg8gY2m-oE3BHEq8dkmLiGpD7CIW7enysLllXDgrIsd5rM-n7Kts_B5szrB_cV90FjvgE2QbLmUBeOIsXif6_Gy7uYoybujNtjkedycp34Ha2pNnfhBO8mI-L8Efu3nC0YJ0C8U=)) : incite le joueur à quitter l'Affluence 0 dès qu'il maîtrise la base.
- **Effet chiffré** : ×1,00 en A0 (30 J/victoire), ×1,45 en A3 (44 J), ×1,90 en A6 (57 J), ×2,35 en A9 (70 J).
- **Taille** : S.
- **Risque** : Gain trop lent si le joueur préfère monter lentement (parade : même en A2–A3, le Palier II se boucle en ~15–20 runs *[estimation]*).

### M4-5 — Primes de première victoire par palier d'Affluence
- **Description** : La première victoire à un nouveau palier d'Affluence ($A = 0, 1, \dots, 12$) verse une prime unique de $15 + 5 \times A$ Jetons. Battre directement A3 sans avoir fait A1 ni A2 crédite les primes sautées.
- **Pourquoi** : Reprend la logique des primes de Chaleur du Pacte de *Hades* ([Bullet Haven](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQF_kco_jKTkDbF-_a-jVB9FieS3_eE0_EiBvIAgMu9ctihIhSVqoM-PcN7finruTmJvziF5QeRM86oyaCmxG4fSKweVYT_5SpsIur1HpNNFbdIxZOnEHJngOMVoTORhPShnj2X5k8cNmDZ1F92PGGFS-PlxzkXBQHT9zCXdj6b8BjPsJLOUPFg2)) : récompense la prise de risque vers un record, pas la répétition en boucle d'un palier facile.
- **Effet chiffré** : 375 Jetons cumulés de A0 à A9 (~14 % du coût total de l'arbre vertical), avec versement rétroactif pour ne jamais forcer à « grinder » les paliers intermédiaires.
- **Taille** : S.
- **Risque** : Pic soudain de liquidités si un joueur saute de A0 à A5 (parade : les verrous de palier et les coûts T3 absorbent sans peine +150 J).

### M4-6 — Trois paliers de Dépôt verrouillés par l'Affluence
- **Description** : Le Dépôt s'ouvre en trois paliers : Palier I dès le départ (A0), Palier II après une victoire à Affluence ≥ 2, Palier III après une victoire à Affluence ≥ 5.
- **Pourquoi** : Transposition directe des seuils de Cellules de Boss de la Forge de *Dead Cells* ([Dead Cells Wiki](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQH-kg8gY2m-oE3BHEq8dkmLiGpD7CIW7enysLllXDgrIsd5rM-n7Kts_B5szrB_cV90FjvgE2QbLmUBeOIsXif6_Gy7uYoybujNtjkedycp34Ha2pNnfhBO8mI-L8Efu3nC0YJ0C8U=)). Empêche de sur-farmer A0 pour banaliser la Tournée de base.
- **Effet chiffré** : Plafonne la réussite en A0 à **67,8 %** (2/3) tant que le joueur n'affronte pas l'Affluence.
- **Taille** : S.
- **Risque** : Frustration si le verrou semble opaque (parade : afficher clairement « Gagnez en Affluence 2 pour ouvrir le Palier II » sur le cadenas du Dépôt).

### M4-7 — Courbe de coûts géométrique à prix fixes (sans inflation globale)
- **Description** : Chaque rang d'amélioration a un prix fixe, qui croît d'environ ×2,5 à ×3 d'un palier au suivant (210 J en T1, 640 J en T2, 1 800 J en T3). Acheter un poste ne renchérit jamais les autres.
- **Pourquoi** : Évite le piège d'ordre d'achat de *Vampire Survivors* ([Roosephu](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGPu2_406BEdUoEPgDusO95NMpXzMV1GnUPK1FrdYIX8jLfpLf1EW9p8voQV6sMJ6FyX6f2k7muEOcJt_7_WtBshlkvs4CrSgGH2VWiEAk6buu3CdRlQsAx5B1nd9lia7qm6MaGcPeYJfiNyNlArLrX8HXXEWgNZ4P8fo6LF634d9wAwFcmqW-vGIR5RX9j470=)) et *Rogue Legacy* ([Rogue Legacy Wiki](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHMC8YCM3Naqy5cmshAnV7_oB4CmFyiO3W9JcWKmW_iJjYj8idbwxxG4oKvsNpoq3PLHncLlw3Qv8P1VrLHNEAt6_0C7GvA-qm4EvQie33GqyBqjqyaIAPCupS-2R5esuGPBw==)), tout en garantissant des rendements décroissants nets ([Game Developer](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHY9ZeFALcMS1AjBhLOayI_wNQEgExGbu6O2LUJ0KRoFnMwYLd1O714tWsF1CSeoEAWaSblQn6_IgsIWJv_sxzVn__ocaeSH7ZQEtW7fotd2mEZflXooIpyXXpwRtTYMeuAYJGhX1K-yMEKWv0O8EJq4kOj1zL4vocxUD6MZO5_Nw==)).
- **Effet chiffré** : Coût moyen par $+0,01$ de $p_{\text{eff}}$ : ~32 J (T1), ~128 J (T2), ~400 J (T3, hors patience).
- **Taille** : S.
- **Risque** : En T3, plusieurs runs sans achat (parade : 3 à 7 runs entre deux achats T3 en A6–A7, espacement lisible et sans corvée).

### M4-8 — Amorce rapide dès la première session
- **Description** : Le premier poste du Palier I (*Bourse de départ I*, +3 tickets) coûte **15 Jetons** ; les deux suivants coûtent 25 et 30 Jetons.
- **Pourquoi** : Principe de phase pionnière : une première victoire (30 J + 15 J de prime) ou deux défaites au niveau 4 (22 J) suffisent à débloquer un premier outil tangible dès la 1ʳᵉ séance de 20 minutes.
- **Effet chiffré** : 1ᵉʳ achat entre les runs 1 et 2 ; 3 achats dès la run 5 (+10,5 pts de réussite cumulés, de 48,1 % à 58,6 %).
- **Taille** : S.
- **Risque** : Palier I bouclé trop vite si un très bon joueur gagne ses 6 premières runs d'affilée (c'est en fait souhaitable : il passe plus tôt aux panneaux d'affluence).

### M4-9 — Plafonnement dur des deux leviers majeurs
- **Description** : *Klaxon de réserve* est strictement limité à **+1 point de patience** (max 4 points, jamais 5). *Place de secours* est strictement limitée à **1 utilisation par run** (jamais permanente sur toute la run).
- **Pourquoi** : L'étude v0.3.1 prouve qu'une place permanente écrase la difficulté (4 % → 48 % en Difficile). De même, 5 points de patience ($k=4$) montent la réussite à 92,7 % dès $p=0,80$ (calcul).
- **Effet chiffré** : Borne le gain maximal de la méta verticale à $+1$ patience et $\Delta p_{\max} \approx +0,160$ *[estimation]*.
- **Taille** : S.
- **Risque** : Le joueur pourrait souhaiter un 2ᵉ rang de patience (parade : les variantes alternées M4-11 offrent un choix tactique sans gonfler la jauge).

### M4-10 — Interrupteur gratuit par poste du Dépôt
- **Description** : Avant de lancer une Tournée, le joueur peut activer ou désactiver gratuitement n'importe quel poste acheté (et basculer entre sa face normale et sa variante alternée), sans perdre ses Jetons.
- **Pourquoi** : Reprend l'ergonomie sans regret du Miroir de *Hades* ([Bullet Haven](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQF_kco_jKTkDbF-_a-jVB9FieS3_eE0_EiBvIAgMu9ctihIhSVqoM-PcN7finruTmJvziF5QeRM86oyaCmxG4fSKweVYT_5SpsIur1HpNNFbdIxZOnEHJngOMVoTORhPShnj2X5k8cNmDZ1F92PGGFS-PlxzkXBQHT9zCXdj6b8BjPsJLOUPFg2)) et du remboursement gratuit de *Vampire Survivors* ([Just Game Guides](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEcjZ9n2t5pmCaHvKYGAE5f0SEA6gz5xCvVhnfazNoFIwLgULQySGkdfzbHlgZl31r7AzBeXccHOV1t0K-5mKpK05EHE8JXJaAETmlQC9vxbLVml4g2m8SFp-TXO7H-nCnPUOfF1zvLtEFh_Li1BXLmdHRCyADpUKk=)). Permet aussi de rejouer une run « nue » à tout moment.
- **Effet chiffré** : 0 coût de réallocation ; élimine tout risque de « bloquer » une sauvegarde devenue trop facile.
- **Taille** : S–M.
- **Risque** : Micro-gestion avant chaque run (parade : l'état choisi reste mémorisé d'une run à l'autre ; rien à cliquer si on ne change rien).

### M4-11 — Six variantes alternées en fin de courbe (puits horizontal)
- **Description** : Une fois un poste au rang maximal, le joueur peut débloquer sa **variante alternée** pour 150 Jetons (6 variantes au total, 900 J). Exemple : remplacer *Bourse II* (+6 tickets) par *Reprise de stock* (+50 % sur la revente au kiosque) ; remplacer *Klaxon de réserve* (+1 patience) par *Dernier sursaut* (3 pts de patience, mais le 1ᵉʳ échec de l'heure de pointe est gratuit et rend +1 *Annuler*).
- **Pourquoi** : Modèle des talents verts du Miroir de *Hades* : relance la réflexion tactique quand l'arbre vertical arrive à son plafond ([Game Developer](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEE8NOGCxbA-K9KHVCQ-cMFspYzITtHNr0K7c9oiB-drEcWD8y-eiwfV9K-hVsa0gpXKQlZVBLWlK7_7aizkItzZLN-URiNedHETNLD_M-Lx3N-AjauYmHrEBWD1Z0SFybzLjozYN_OewyaKtT40lwpy3hVqOm6tiWiGJv24MdXXQDBK23Y_tMdXe_9LiZ-HMTtg9Xo0wG_GicT5w==)).
- **Effet chiffré** : Absorbe 900 Jetons sur les runs 65 à 80 (~16–18 runs en A9) avec $\Delta p \approx 0$ *[estimation]*.
- **Taille** : M.
- **Risque** : Une variante pourrait dominer l'option de base (parade : test par la politique gloutonne des bots, seuil < 75 % de choix).

### M4-12 — Puits cosmétique de prestige au-delà de la run 80
- **Description** : Une fois les 18 rangs et 6 variantes achetés, les Jetons excédentaires financent des badges de Dépôt, des plaques d'immatriculation spéciales ou des thèmes de kiosque (250 à 500 Jetons l'un), sans aucun effet sur le gameplay.
- **Pourquoi** : Évite l'accumulation morte de monnaie en phase complétionniste sans jamais céder à l'inflation infinie de stats (contre-exemple des *Golden Eggs* de *Vampire Survivors*, qui cassent la courbe).
- **Effet chiffré** : 0 impact sur $p$ ; absorbe 100 % du surplus au-delà de 3 550 Jetons.
- **Taille** : S.
- **Risque** : Faible attrait si les visuels sont trop discrets (parade : réutiliser les motifs/chapeaux déjà dessinés dans le jeu).

### M4-13 — Standardisation du Dépôt dans la Tournée du jour
- **Description** : Dans la Tournée du jour (étape 5 du plan), les améliorations du Dépôt sont soit toutes désactivées (mode nu), soit fixées au Palier I pour tous, indépendamment de la progression locale.
- **Pourquoi** : Garantit que deux joueurs (ou deux essais comparés) jouent exactement la même épreuve sur la même graine quotidienne.
- **Effet chiffré** : 100 % d'équité entre sauvegardes ; aucun avantage lié à l'ancienneté du compte.
- **Taille** : S.
- **Risque** : Surprise de ne pas retrouver ses outils habituels (parade : icône « Équipement standard » affichée à l'accueil de la Tournée du jour).

### M4-14 — Plancher de prix au Kiosque face aux remises
- **Description** : Les remises du Dépôt (*Remise kiosque* −1 puis −2 tickets) s'appliquent à tous les articles, mais aucun article ne peut descendre sous **1 ticket** (et le point de patience garde un plancher à 4 tickets *[estimation]*).
- **Pourquoi** : Empêche qu'une réduction cumulée avec une relique ou un petit prix rende des bonus gratuits, ce qui casserait la tension économique du kiosque.
- **Effet chiffré** : Préserve au moins 1 décision d'arbitrage par visite au kiosque, même au Palier III.
- **Taille** : S.
- **Risque** : Remise perçue comme partiellement perdue sur un article déjà à 2 tickets (parade : fixer tous les prix de base du kiosque à ≥ 3 tickets).

### M4-15 — Télémétrie locale de la courbe d'économie (écran de debug)
- **Description** : L'écran de debug prévu au plan (§7.3) enregistre, par tranche de 10 runs et par niveau d'Affluence : taux de victoire réel, Jetons moyens gagnés, nombre de bonus dépensés et rangs actifs.
- **Pourquoi** : Le joueur-propriétaire joue mieux que l'anticipateur (plan §4.3). Cette télémétrie permet de recalibrer `look` et les prix du Dépôt sur ses vraies parties après 10 puis 30 runs.
- **Effet chiffré** : 100 % local, < 2 Ko de sauvegarde *[estimation]* ; réduit le risque d'une économie mal réglée.
- **Taille** : S.
- **Risque** : Aucun pour le joueur (écran masqué en mode normal).

### M4-16 — Sauvegarde séparée et versionnée du Dépôt (`bouchon_meta_v1`)
- **Description** : L'état du Dépôt (solde de Jetons, rangs achetés, interrupteurs actifs, meilleure Affluence gagnée, primes réclamées) vit dans une structure `nanoserde` dédiée avec valeurs par défaut, séparée de la run en cours (`bouchon_run_v1`) et de la campagne.
- **Pourquoi** : Permet d'ajouter des postes, des variantes ou des panneaux dans une mise à jour ultérieure sans casser une run en cours ni la campagne, et d'offrir un bouton « Remise à zéro du Dépôt » propre.
- **Effet chiffré** : < 500 octets sérialisés *[estimation]* ; 0 risque de corruption croisée avec la campagne.
- **Taille** : S.
- **Risque** : Désynchronisation si une défaite crédite des Jetons deux fois lors d'une fermeture d'appli (parade : écrire les Jetons et clôturer `bouchon_run_v1` dans la même transition atomique de bilan).

---

## Sources consultées

- [Game Developer — Roguelite meta-progression & inverse difficulty curve](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHY9ZeFALcMS1AjBhLOayI_wNQEgExGbu6O2LUJ0KRoFnMwYLd1O714tWsF1CSeoEAWaSblQn6_IgsIWJv_sxzVn__ocaeSH7ZQEtW7fotd2mEZflXooIpyXXpwRtTYMeuAYJGhX1K-yMEKWv0O8EJq4kOj1zL4vocxUD6MZO5_Nw==) (courbe inversée, rendements décroissants).
- [Game Developer — Vertical vs horizontal progression](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEE8NOGCxbA-K9KHVCQ-cMFspYzITtHNr0K7c9oiB-drEcWD8y-eiwfV9K-hVsa0gpXKQlZVBLWlK7_7aizkItzZLN-URiNedHETNLD_M-Lx3N-AjauYmHrEBWD1Z0SFybzLjozYN_OewyaKtT40lwpy3hVqOm6tiWiGJv24MdXXQDBK23Y_tMdXe_9LiZ-HMTtg9Xo0wG_GicT5w==) (équilibre vertical/horizontal).
- [Game Developer — Avoiding forced failure / grind walls](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGLHJsQhK_pDML3GOPT_L1cFVvGib-JgBCTzpKqyBpTLY-NDPEVg3Rr0Qc9prUw2TQ_dYxQ0xGe6bHsYDGt__Q5dsWOFjfs4mwreFLuTqAAz_1tbGfcsBQEce4FUVNIDaxzYnDOGofGUa1T9T7SsIN2aeuueJpB5834uvvY_JXRogKFwrP85OE=) (piège du mur de grind).
- [Bullet Haven — Comparative meta-progression: Rogue Legacy, Dead Cells, Hades](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQF_kco_jKTkDbF-_a-jVB9FieS3_eE0_EiBvIAgMu9ctihIhSVqoM-PcN7finruTmJvziF5QeRM86oyaCmxG4fSKweVYT_5SpsIur1HpNNFbdIxZOnEHJngOMVoTORhPShnj2X5k8cNmDZ1F92PGGFS-PlxzkXBQHT9zCXdj6b8BjPsJLOUPFg2) (Miroir réallouable, Pacte, comparaison des trois modèles).
- [Basically Average — Hades Mirror of Night (Death Defiance)](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQFgkepJJfp8nJQlFuY6U_LC4EI6t1UcARntA-y3-BQtIoCgsTGfj-wMHyw-zohJh4hO6qcQUIy7kU9gbClOdGqMtp5wUImLDguMv0gXE-DM88jysZXha5lhyFtT6NCLjePDcP_GqSrG1FCPrkLTGA==) (coûts 30 / 500 / 1 000 Ténèbres).
- [Dead Cells Wiki — Legendary Forge](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQH-kg8gY2m-oE3BHEq8dkmLiGpD7CIW7enysLllXDgrIsd5rM-n7Kts_B5szrB_cV90FjvgE2QbLmUBeOIsXif6_Gy7uYoybujNtjkedycp34Ha2pNnfhBO8mI-L8Efu3nC0YJ0C8U=) (paliers 500 / 3 000 / 10 000 cellules et verrous par Cellules de Boss).
- [Rogue Legacy Wiki — Manor upgrade costs](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQHMC8YCM3Naqy5cmshAnV7_oB4CmFyiO3W9JcWKmW_iJjYj8idbwxxG4oKvsNpoq3PLHncLlw3Qv8P1VrLHNEAt6_0C7GvA-qm4EvQie33GqyBqjqyaIAPCupS-2R5esuGPBw==) (inflation globale +10 or par achat).
- [Roosephu — Vampire Survivors PowerUp cost formula](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGPu2_406BEdUoEPgDusO95NMpXzMV1GnUPK1FrdYIX8jLfpLf1EW9p8voQV6sMJ6FyX6f2k7muEOcJt_7_WtBshlkvs4CrSgGH2VWiEAk6buu3CdRlQsAx5B1nd9lia7qm6MaGcPeYJfiNyNlArLrX8HXXEWgNZ4P8fo6LF634d9wAwFcmqW-vGIR5RX9j470=) (formule à +10 % par rang total possédé).
- [Just Game Guides — Vampire Survivors free refund](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQEcjZ9n2t5pmCaHvKYGAE5f0SEA6gz5xCvVhnfazNoFIwLgULQySGkdfzbHlgZl31r7AzBeXccHOV1t0K-5mKpK05EHE8JXJaAETmlQC9vxbLVml4g2m8SFp-TXO7H-nCnPUOfF1zvLtEFh_Li1BXLmdHRCyADpUKk=) (remboursement gratuit des améliorations).
- [Slay the Spire Wiki — Ascension](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQH-fgvD0QnetyWYijZkXTmI1tcHXCw9AJJ1uW2AWQI5l3tYZrGAtJShjxdVVmH5FUGrdK734fFzVSDFaw-F7NxJdLY-77OrZnrie-OSRXzDw5ZU-m5BK1CcHjVSjdXUbxMDF97iAw==) (modificateurs cumulatifs de difficulté).
- [Game Dev Essentials — Faucets and sinks](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQG--3qy6RDq2lpPVWbsyFgTrhFnBujyIhb43pNoow71IYIrWF5wFMyNefkC5vilfGKKK9MP6PUDvDEcu5ttlt8E6BcDtKZv8IHEBvDyQVux7Gdfg91aDvQsqKFREzuiBMQ4FT5dasGgczz_o4HLC0cmXlzPmorttinl5WJSlqX1Zw8pmSF1KhwDwpa0x7DqA_7ITw==) (architecture sources et puits).
- [Machinations.io — Economy simulation](https://vertexaisearch.cloud.google.com/grounding-api-redirect/AUZIYQGX7X7bmBoQQD_min-dRYt3h91doJRSJFgnRsWaPpNwpjtzVb_WMyhpSKGt6kNX4h7c9U6ZFS4mogXZGiJa3Y7xHBLQnjGhwx74d5xkjDW75b4V9zMfYxrVJaH_eH4C6L-MXsls) (simulations Monte Carlo des courbes économiques).
