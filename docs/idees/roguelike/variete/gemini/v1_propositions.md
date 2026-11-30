# Gemini, appel 1 : propositions d’objets, d’archétypes et de mesures (30/11/2026)

Modèle : `gemini-4-neon-high`, en bac à sable. Le texte envoyé (12,6 Ko) est reproduit en annexe. La réponse est gardée telle quelle ; elle est jugée dans `../proposition.md`, §9.

---

Voici une proposition de conception chiffrée pour faire de **la Tournée** un mode court (15–20 min, méta bouclée vers la 15ᵉ run) dont chaque partie se lit et se joue différemment, tout en respectant strictement la preuve du solveur, le déterminisme des niveaux et le format mobile portrait.

---

## 1. Mesurer la variété avant de concevoir des objets

Avant d’ajouter du contenu, il faut que la batterie de bots puisse prouver que deux Tournées **se voient** et **se jouent** différemment. Voici **5 indicateurs calculables** sur un échantillon de $N = 1\,000$ runs simulées au front (là où le taux de victoire cible est de $67\%$).

| # | Indicateur | Calcul (par bots / simulateur) | Seuil cible | Ce qu’il ne mesure pas |
|---|---|---|---|---|
| **1** | **Équilibre des archétypes gagnants** ($P_{\max}$ et $H_{\text{norm}}$) | On classe chaque run gagnée dans l’un des $K=5$ archétypes (par cluster sur les objets équipés + composition des rues). $P_{\max}$ = part du plus fréquent ; $H_{\text{norm}} = -\frac{1}{\ln K}\sum p_i \ln p_i$. | $P_{\max} \le 30\%$, aucun archétype $< 10\%$, et $H_{\text{norm}} \ge 0{,}88$. | Deux archétypes aux noms différents qui se jouent pourtant avec la même suite de coups. |
| **2** | **Distance visuelle inter-runs** ($D_{\text{vis}}$) | Distance moyenne (cosinus ou $L_1$ normalisée sur $[0,1]$) entre 2 runs consécutives sur le vecteur de ce qui est **visible à l’écran** sur les 8 rues : part de bus / camionnettes / voitures, nb moyen de couleurs, fréquence des 4 mécaniques, nb moyen de places ouvertes effectives, bonus joués par type. | Moyenne $D_{\text{vis}} \ge 0{,}45$ ; moins de $5\%$ de paires consécutives sous $0{,}25$. | La différence de réflexion : deux grilles visuellement distinctes peuvent appeler le même jeu glouton. |
| **3** | **Divergence tactique des bots** ($\Delta_{\text{tact}}$) | On oppose `look` générique à 4 bots spécialisés (*Sobre*, *Convoi*, *Poids lourds*, *Sapeur* — mêmes 2 coups d’avance, pondération d’évaluation différente). On mesure : (a) le gain du bot spécialisé sur son archétype ; (b) le taux de désaccord de coups sur un même niveau-test. | Gain du spécialiste $\ge +6\text{ pts}$ de victoire de run (ou $+25\%$ tickets à victoire égale) ; désaccord de coups $\ge 30\%$ entre deux archétypes. | L’attrait humain : un bot peut optimiser un micro-gain illisible ou pénible pour un joueur. |
| **4** | **Super-additivité des synergies** ($S_{A,B}$) | Pour une paire d’objets $(A, B)$ : $S_{A,B} = \Delta(A \cup B) - [\Delta(A) + \Delta(B)]$ mesuré en tickets nets gagnés ou en taux de victoire de run au front. | Au moins **10 paires** avec $S_{A,B} \ge +15\%$ en tickets (ou $+4\text{ à }+8\text{ pts}$ de victoire de run), **et aucune paire** ne poussant la victoire au front $> 85\%$. | Les synergies « ressenti » (ex. plaisir d’une grosse cascade) dont le gain comptable reste modeste. |
| **5** | **Sensibilité au contexte / Pivot** ($T_{\text{pivot}}$ et *Pick rate*) | À partir d’un même état de run, on varie uniquement le quartier suivant ou l’Heure de pointe annoncée : part des choix (récompense / kiosque) où l’objet optimal change. Plus taux de prise max d’un objet proposé. | $T_{\text{pivot}} \ge 50\%$ ; **aucun** objet avec un taux de prise $> 75\%$ quand il est proposé (anti auto-pick). | La variété *intra-run* (le fait que le build évolue entre la rue 1 et la rue 8). |

---

## 2. Cinq archétypes de build visibles sur le plateau

Pour que deux runs « aient l’air différentes » dès un coup d’œil sur un écran portrait, chaque archétype modifie soit la **silhouette du parking** (via la famille a), soit l’**occupation du quai** (places ouvertes/pariées et cascades), soit les **mécaniques actives**.

| Archétype | Ce qu’on voit à l’œil sur le plateau | Façon de jouer demandée | Objets moteurs | Ce qui le fait émerger |
|---|---|---|---|---|
| **1. Poids Lourds** *(Convoi massif)* | Parkings dominés par les **bus (3 cases)**, moins de couleurs, file composée de longues vagues monochromes. | Dégager des couloirs longs tôt, accepter un bus garé longtemps sans créer de siège perdu, synchroniser le départ final d’un bus. | *Ligne scolaire* (a), *Gros porteurs*, *Grue poids lourd*, *Prime de terminus*, *Borne horodateur*. | Quartier **Écoles**, profil *Navette des écoles*, Heure de pointe *Flotte lourde*, tirage tôt de *Ligne scolaire*. |
| **2. Flux Tendu** *(Horloger & Pari)* | **Quai rétréci** (3 ou 4 places ouvertes, cadenas/paris visibles), grilles étroites pleines de **voitures (1 case)**, quai presque vide en permanence. | Jouer au ras du **par**, parier 1–2 places presque à chaque rue, faire repartir les voitures en 0–2 coups, utiliser *Sonde* et *Annuler* chirurgicalement. | *Ruelle piétonne* (a), *Sobriété*, *Rotation*, *Balance de pari*, *Chronotachygraphe*, *Plan de ville*, *Sonde embarquée*. | Quartier **Vieille ville**, Heure de pointe *4 places ouvertes*, panneau *Travaux*, pièce Dépôt *Feuille de route*. |
| **3. Chef de Quai** *(Aimant & Cascades)* | **6–7 couleurs** ou **groupes de 2–3**, quai volontairement rempli de véhicules « amorcés » à 1–2 sièges du plein, puis vidé d’un coup en chaîne. | Retenir les départs pour préparer 3–4 véhicules quasi pleins, déclencher *Aimant* au moment optimal pour enchaîner les cascades et recharger. | *Tarif de groupe* (a), *Covoiturage*, *Double électroaimant*, *Aimant de quai*, *Mégaphone de quai*, *Banc pliable*. | Quartiers **Marché** ou **Gare**, profil *Car du marché*, panneau *Correspondances*, pièce Dépôt *Klaxon d’or*. |
| **4. Sapeur** *(Terrain : Garages & Barrières)* | Grilles fortement structurées par **2 mécaniques actives** (garages qui crachent des voitures + barrières colorées qui coupent les axes). | Prioriser les couleurs de barrières avant les couleurs de tête de file, vider les cases devant les garages pour enchaîner les sorties et encaisser les primes. | *Zone de péage* (a), *Sortie d’usine* (a), *Badge de péage*, *Clé de barrière*, *Rétroviseur de dépôt*, *Carnet de correspondance*. | Quartiers **Zone d’activités** ou **Stade**, Heure de pointe *Barrière à 2 départs*. |
| **5. Maître-Chantier** *(Bonus & Kiosque)* | Beaucoup de **rues bouchées** choisies volontairement, **couleurs repeintes** (*Mélanger*) et extractions (*Grue*) régulières, économie de tickets explosive. | Prendre les rues les plus denses pour les tickets, convertir les bonus excédentaires au kiosque, résoudre les blocages par *Mélanger* / *Grue* plutôt que par la marge de places. | *Déviation rapide* (a), *Bourse de fret*, *Peinture fraîche*, *Rétro-compteur*, *Réservoir auxiliaire*, *Stationnement alterné*. | Panneau *Kiosque cher* (contré par la revente), rues à forte récompense, tirage tôt de *Bourse de fret* ou *Déviation rapide*. |

---

## 3. Catalogue de 26 objets qui changent la façon de jouer

### Règles d’architecture pour préserver le solveur et la clarté
1. **Un seul « Itinéraire » (famille a) actif à la fois** : les reliques qui orientent la génération des rues suivantes occupent un emplacement dédié (*Itinéraire*, remplaçable). Cela évite les conflits entre mécaniques et garantit le plafond d’**au plus 2 mécaniques par rue**.
2. **Tournée du jour** : les objets de famille `(a)` sont retirés du sac en Tournée du jour, afin qu’une même rue produise rigoureusement le même niveau pour tous les joueurs.
3. **Théorème de monotonie pour les relâchements après génération** :
   - Un relâchement qui **élargit les coups légaux** (ex. ouvrir ou abaisser une barrière) ou ajoute une **action facultative** (ex. le banc, un bonus) **préserve à 100 % la preuve « sans rien »** : la solution prouvée reste exécutable à l’identique.
   - En revanche, un relâchement qui **modifie une règle automatique d’embarquement** (ex. casser passivement un groupe en passagers individuels *après* génération) **peut invalider la preuve** : un passager qui montait plus tard monte aussitôt dans un véhicule partiel, décale la file et peut créer un siège perdu là où le niveau était gagnable. Ce type d’effet doit donc être **appliqué avant génération (famille a)** — ou bien re-prouvé (coûteux et risqué).

> **Légende des colonnes :** **Cat.** = Relique (`Rel`), Itinéraire (`Itin`, max 1 actif), Modificateur de bonus (`Mod`), Article de kiosque (`Kio`). **Arch.** = PL (Poids Lourds), FT (Flux Tendu), CQ (Chef de Quai), SAP (Sapeur), MC (Maître-Chantier).

### A. Itinéraires qui orientent les niveaux suivants — Famille (a) *(6 objets)*

| Icône & Nom | Règle (1 ligne) | Cat. / Fam. | Effet sur la preuve | Mesure par bot | Arch. |
|---|---|---|---|---|---|
| 🚌 **Ligne scolaire** | Rues suivantes : +25 % de bus et 1 couleur de moins. | Itin `(a)` | Gratuite (recalée avant preuve). | Delta tickets avec *Gros porteurs* ; `look` vérifie que le taux de victoire reste dans la bande. | PL |
| 🏘️ **Ruelle piétonne** | Rues suivantes : grille max 5 colonnes, surtout des voitures. | Itin `(a)` | Gratuite (avant preuve). | Mesure hausse des départs rapides ($\le 2$ coups) et du taux de tenue du par. | FT |
| 🚧 **Zone de péage** | Ajoute une barrière (si < 2 méc.) aux rues suivantes ; +2 tickets par barrière ouverte. | Itin `(a)` | Gratuite (avant preuve). | Tickets nets gagnés par rue divisés par le delta de victoire de `look`. | SAP |
| 🏭 **Sortie d’usine** | Ajoute un garage (si < 2 méc.) aux rues suivantes ; +1 ticket par sortie de garage (max 4/rue). | Itin `(a)` | Gratuite (avant preuve). | Tickets/rue générés ; sensibilité au risque de siège perdu sur bot glouton vs `look`. | SAP |
| 👥 **Tarif de groupe** | Ajoute 1 couleur en groupes (si < 2 méc.) aux rues suivantes ; +2 tickets par rue avec groupes. | Itin `(a)` | Gratuite (avant preuve). | Mesure l’écart entre `look` et bot *Chef de quai* + tickets nets. | CQ |
| 🚦 **Déviation rapide** | Les rues proposées montent d’1 allure (+1 bande) et rapportent +4 tickets. | Itin `(a)` | Gratuite (bande cible plus haute). | Taux de perte de klaxon supplémentaire vs rendement tickets au kiosque. | MC |

### B. Relâchements de mécanique & information — Famille (b) / (a) *(5 objets)*

| Icône & Nom | Règle (1 ligne) | Cat. / Fam. | Effet sur la preuve | Mesure par bot | Arch. |
|---|---|---|---|---|---|
| 🚧 **Badge de péage** | Chaque barrière demande 1 départ de moins (à 0, elle démarre ouverte). | Rel `(b)` | **Intacte** (monotonie stricte : ensemble des coups légaux élargi, embarquement inchangé). | Delta de victoire de `look` sur rues avec barrière (à plafonner $\le +0{,}10$/rue). | SAP |
| 🔑 **Clé de barrière** | Ouvre immédiatement une barrière au choix dans la rue en cours. | Kio `(b)` | **Intacte** (action facultative qui élargit les coups légaux). | Valeur estimée = différence de victoire de `look` avec/sans la barrière la plus bloquante. | SAP |
| 🪑 **Banc pliable** | Ajoute un banc d’1 place sur chaque rue ayant moins de 2 mécaniques. | Rel `(b)` | **Intacte** (action facultative ; ne pas l’utiliser reproduit la preuve). *À vérifier* : bot `look` doit inclure le banc v1.0. | Gain de taux de victoire de `look` avec banc (vérifier qu’il reste nettement inférieur à +1 place, soit $\le +0{,}08$). | CQ / FT |
| 🔭 **Rétroviseur de dépôt** | Révèle toute la file cachée des garages et signale un coup menant à un siège perdu. | Rel `(b)` | **Intacte** (information pure, zéro changement d’état ; réutilise le vérificateur du solveur). | Écart entre `look` à vision partielle vs vision complète des garages + baisse des défaites par siège perdu. | SAP / FT |
| 🎫 **Billet individuel** | Retire les groupes d’1 couleur sur la prochaine rue à groupes. | Kio `(a)` | **Gratuite si appliqué avant génération** (interdit après génération car casser un groupe automatiquement casse la monotonie d’embarquement). | Réduction de l’écart de difficulté entre rues avec/sans groupes sur le panneau *Correspondances*. | CQ / FT |

### C. Modifications de bonus (sans verbe nouveau) — Famille (b) *(6 objets)*

| Icône & Nom | Règle (1 ligne) | Cat. / Fam. | Effet sur la preuve | Mesure par bot | Arch. |
|---|---|---|---|---|---|
| 🧲 **Double électroaimant** | Aimant agit sur la couleur choisie et sur celle de la tête de file. | Mod `(b)` | **Intacte** (bonus facultatif). | Nombre moyen de véhicules remplis par Aimant (cible : 1,6 à 2,2) et hausse des cascades $\ge 3$. | CQ |
| 🧲 **Aimant de quai** | Un Aimant qui provoque 2+ départs rapporte 3 tickets (+1 Aimant à 3 départs, 1×/quartier). | Mod `(b)` | **Intacte**. | Tickets remboursés + fréquence de déclenchement de la boucle *Aimant*. | CQ |
| 🏗️ **Grue poids lourd** | Début de chaque quartier : +1 Grue utilisable seulement sur bus ou camionnette. | Mod `(b)` | **Intacte** (usage restreint d’un bonus existant). | Gain de survie de `look` dans le quartier *Écoles* vs *Marché* (doit diverger d’au moins $2\times$). | PL |
| 🎨 **Peinture fraîche** | Après un Mélanger, +1 Annuler gratuit (pour ce coup) ; +1 Mélanger par quartier. | Mod `(b)` | **Intacte** (déterministe, aucun hasard ajouté). | Valeur = meilleur état atteint entre « avant Mélanger » et « après Mélanger » selon l’heuristique de `look`. | MC |
| ⏪ **Rétro-compteur** | Gagner une rue sans utiliser d’Annuler ajoute +1 Annuler à votre réserve. | Mod `(b)` | **Intacte**. | Stock d’Annuler accumulé avant les rues 3, 6 et 8 (pics) et valeur de revente au kiosque. | FT / MC |
| 🅿️ **Borne horodateur** | Utiliser + Place sur un pic (rues 3, 6 ou 8) offre 1 Aimant si la rue est gagnée sans défaite. | Mod `(b)` | **Intacte** (pas de place supplémentaire au-delà du bonus standard). | Taux de conservation de + Place jusqu’aux pics ; évite de brûler + Place dès la rue 1. | PL / CQ |

### D. Objets dépendants du quartier, de la rue ou du pari — Familles (a′) et (b) *(9 objets)*

| Icône & Nom | Règle (1 ligne) | Cat. / Fam. | Effet sur la preuve | Mesure par bot | Arch. |
|---|---|---|---|---|---|
| ⏱️ **Chronotachygraphe** | +2 tickets par voiture (1 case) qui part au coup même de son arrivée. | Rel `(b)` | **Intacte**. | Tickets/rue par quartier (doit valoir $\ge 3\times$ plus en *Vieille ville*/*Marché* qu’en *Écoles*). | FT |
| ⚖️ **Balance de pari** | Chaque place pariée paie 5 tickets (au lieu de 3) ; + Place interdit sur rue pariée. | Rel `(a′)` | **Intacte** (pari jamais sous le par). | Rendement marginal par place fermée vs perte de victoire de `look` à $5-1$ et $5-2$ places. | FT |
| 🎟️ **Carnet de groupe** | +1 ticket par groupe embarqué (max 5/rue) ; sinon +1 Annuler dans les rues sans groupes. | Rel `(b)` | **Intacte**. | Écart de valeur entre *Gare* / *Correspondances* et les autres quartiers. | CQ / SAP |
| 🏁 **Prime de terminus** | Si le dernier véhicule à partir est un bus, +4 tickets ; une camionnette, +2 tickets. | Rel `(b)` | **Intacte** (pur critère d’ordre de sortie). | Désaccord de coups entre bot standard et bot *Poids lourds* en fin de niveau + tickets gagnés. | PL |
| 🧭 **Plan de ville** | Propose 3 rues au lieu de 2 et affiche le **par** de chaque rue avant de choisir. | Rel `(b)` | **Intacte** (le par est déjà calculé par le solveur). | Gain de tickets issus des paris + baisse de variance de défaite sur les choix de rues. | FT / MC |
| 📡 **Sonde embarquée** | 1 Sonde gratuite par rue ; +1 ticket si vous gagnez la rue sans l’utiliser. | Rel `(b)` | **Intacte** (réutilise la sonde existante). | Nombre d’erreurs fatales rattrapées avec 1 Annuler (modélisé par un bot bruyant). | FT / MC |
| 💰 **Bourse de fret** | Revendre un bonus au kiosque paie 2× plus ; le kiosque propose +1 relique. | Rel `(b)` | **Intacte**. | Pouvoir d’achat total (tickets dépensés + nb de reliques équipées en fin de run). | MC |
| 🅿️ **Stationnement alterné** | Prochaine rue : ferme 1 place (jamais sous le par) contre 1 Grue immédiate et +2 tickets. | Kio `(a′)` | **Intacte** (borne du par garantie ; indisponible si $\text{marge} = 0$). | Valeur d’une Grue + 2 tickets comparée au coût de $-1$ place sur la rue suivante. | MC / FT |
| 📢 **Mégaphone de quai** | Rues à 6+ couleurs : Prime de convoi sans limite par cascade (plafond de rue porté à 9). | Rel `(b)` | **Intacte**. | Tickets bonus moyens au *Marché* vs *Écoles* (nul si $< 6$ couleurs). | CQ |

*(Note sur la 27ᵉ option de réserve, si vous souhaitez un consommable polyvalent en plus : ⛽ **Réservoir auxiliaire** — Kio `(b)` — « Prochaine rue : votre premier bonus utilisé (hors + Place) n’est pas consommé. »)*

---

## 4. Dix synergies précises et trois anti-synergies à bloquer

### Les 10 synergies qui créent des « moteurs » de run

1. **Ligne scolaire (a) + Gros porteurs + Grue poids lourd** *(Poids Lourds)* : *Ligne scolaire* remplit le parking de bus sans décaler la difficulté (recalage générateur), *Grue poids lourd* résout les bus bloqués en fond de grille, et *Gros porteurs* paie +2 tickets à chaque départ.
2. **Double électroaimant + Klaxon d’or (Dépôt) + Aimant de quai** *(Chef de Quai)* : Un seul *Aimant* vide 2 couleurs simultanément, déclenche une cascade de 3 véhicules → *Klaxon d’or* recharge aussitôt un *Aimant* et *Aimant de quai* verse +3 tickets. Boucle forte, mais naturellement bornée par le nombre de véhicules de la rue.
3. **Zone de péage (a) + Badge de péage (b) + Quartier Stade** *(Sapeur)* : On force l’apparition de barrières partout pour toucher +2 tickets par barrière ouverte, pendant que *Badge de péage* ramène $k=1$ à 0 (ouverture immédiate) et rend $k=2$ trivial.
4. **Balance de pari (a′) + Plan de ville + Sobriété + Feuille de route (Dépôt)** *(Flux Tendu)* : *Plan de ville* révèle le **par** avant d’entrer dans la rue → le joueur choisit les rues à par $\le 3$, parie 2 places sans risque d’impasse (+10 tickets), encaisse +4 de *Sobriété* et recharge un *Annuler* via *Feuille de route*.
5. **Tarif de groupe (a) + Carnet de groupe + Panneau Correspondances** *(Chef de Quai)* : Un panneau d’affluence censé punir le joueur devient un multiplicateur de revenus (+5 tickets/rue) ; le joueur transforme la contrainte d’affluence en stratégie.
6. **Ruelle piétonne (a) + Chronotachygraphe + Rotation** *(Flux Tendu)* : Des grilles étroites riches en voitures (4 places) permettent des embarquements au tour d’arrivée : $+2$ (*Chrono*) $+ 1$ (*Rotation*) = $+3$ tickets par voiture express.
7. **Déviation rapide (a) + Sonde embarquée + Annulation offerte** *(Maître-Chantier)* : Prendre volontairement des rues « bouchées » (+4 tickets/rue) tout en neutralisant le risque d’erreur fatale grâce à la *Sonde* gratuite + le premier *Annuler* gratuit.
8. **Rétro-compteur + Bourse de fret + Panneau Kiosque cher** *(Maître-Chantier)* : Les rues faciles sans *Annuler* fabriquent des *Annuler* en excédent, revendus $2\times$ plus cher grâce à *Bourse de fret*, ce qui finance des reliques malgré la hausse des prix de *Kiosque cher*.
9. **Sortie d’usine (a) + Rétroviseur de dépôt + Quartier Zone d’activités** *(Sapeur)* : On multiplie les garages pour la prime de sortie, et *Rétroviseur* supprime l’aveuglement sur les 2ᵉ et 3ᵉ voitures du garage, permettant de préparer des cascades 3–4 coups à l’avance.
10. **Mégaphone de quai + Covoiturage + Quartier Marché (ou profil Car du marché)** *(Chef de Quai)* : Les 7 couleurs du *Marché* favorisent les quais chargés à 4–5 véhicules amorcés ; un *Aimant* déclenche une cascade de 4–5 départs qui fait sauter le plafond habituel de 3 de la Prime de convoi (10 à 14 tickets en un coup).

### Les 3 anti-synergies (ou failles d’équilibrage) à interdire

1. **L’empilement de marge qui « achète » la run** :
   - *Fait mesuré* : $+1$ place ouverte fait passer `look` de $0{,}59$ à $0{,}81$ par niveau en Difficile (soit une probabilité de réussir 8 niveaux sans bonus qui bondit de $1{,}5\%$ à $18{,}5\%$, et avec 3 klaxons + bonus, le taux de victoire au front dépasse $95\%$).
   - *Règle de protection* : conserver la limite stricte d’**1 seule relique de marge active**, ne jamais permettre à une relique d’ouvrir 2 places à la fois, et limiter *Borne horodateur* / *Stationnement alterné* pour qu’aucune combinaison ne dépasse durablement 6 places ouvertes.
2. **L’auto-pick inconditionnel** :
   - Un objet toujours optimal (*ex.* « +3 tickets par rue », ou *Plan de ville* s’il offrait en plus des tickets) écrase la variété : si son taux de prise dépasse $75\%$, les builds convergent.
   - *Règle de protection* : tout objet puissant doit soit exiger une **condition de plateau** (bus, barrières, $\ge 6$ couleurs, par tenu), soit consommer un emplacement limité (**4 à 5 emplacements de reliques max** au total, dont 1 Itinéraire et 1 Marge).
3. **La collision d’Itinéraires (famille a) avec le plafond de 2 mécaniques** :
   - Cumuler *Zone de péage* + *Sortie d’usine* + *Tarif de groupe* dans un quartier déjà doté d’une mécanique rendrait une ou deux reliques **inertes** (plafond de 2 mécaniques atteint). Pire, *Ligne scolaire* ($-1$ couleur) neutraliserait *Mégaphone de quai* ($\ge 6$ couleurs).
   - *Règle de protection* : l’emplacement unique d’**Itinéraire** (1 seul actif, remplaçable) règle le problème à la racine et rend la règle immédiatement compréhensible (« on ne suit qu’un itinéraire à la fois »).

---

## 5. Combien d’objets faut-il à chaque étape ?

### Modèle chiffré pour *Bouchon !*

Dans une Tournée de 8 niveaux :
- Le joueur choisit parmi 3 options après les niveaux 1 à 7 (environ **7 à 9 reliques vues** en récompense) et visite 2 kiosques (**4 reliques vues**), soit **$v \approx 12$ reliques distinctes vues par run** (tirage sans remise).
- En fin de run, il **tient $k = 4\text{ à }5$ reliques** (1 via Mascotte/profil + 2–3 en récompense + 1–2 au kiosque).

Avec un catalogue de taille $N$ (tirage uniforme sans remise intra-run) :
- Part de reliques déjà vues entre deux runs consécutives : $\approx \frac{v}{N}$.
- Probabilité de voir une paire précise $(A, B)$ dans la même run : $P(A \land B) = \frac{v}{N} \cdot \frac{v-1}{N-1}$.
- Probabilité de voir au moins 2 objets parmi les 5 d’un même archétype : $1 - \frac{\binom{N-5}{v} + 5\binom{N-5}{v-1}}{\binom{N}{v}}$.

| Taille du pool $N$ (reliques) | Déjà-vu entre 2 runs ($v/N$) | Objets tenus en commun (moy. $k^2/N$, $k=5$) | Chance d’une paire précise $(A,B)$ | Chance d’avoir $\ge 2$ pièces d’un archétype (de taille 5) | Diagnostic pour *Bouchon !* |
|---|---|---|---|---|---|
| **8** *(actuel)* | **100 %** | 3,1 / 5 | 100 % | 100 % | Aucune surprise : on voit tout à chaque run. |
| **18–20** *(Étape 1 : MVP)* | 60–67 % | 1,25–1,4 / 5 | 35–42 % | ~96 % | Suffisant pour prouver les 5 archétypes ; redondant dès la 6ᵉ–8ᵉ run. |
| **30–34** *(Étape 2 : Sortie 1.0)* | **35–40 %** | **0,74–0,83 / 5** | **12–15 %** | **~62–69 %** | **Zone optimale pour 15 à 25 runs** : vraie fraîcheur sans dilution des synergies. |
| **45–50** *(Étape 3 : Post-1.0)* | 24–27 % | 0,50–0,55 / 5 | 5,4–6,7 % | ~37–43 % | **Risque de dilution** : nécessite des profils, relances (*Détour*) ou un tirage légèrement pondéré par l’Itinéraire/quartier. |

**Recommandation par jalon :**
- **Jalon 1 (Validation bots & variété)** : **20 objets** (les 5 existants + 15 nouveaux = 3 par archétype, dont 4 Itinéraires).
- **Jalon 2 (Sortie 1.0 — objectif 15 runs très rejouables)** : **30 à 34 objets** (5–6 existants + les 26 ci-dessus, répartis en ~5 Itinéraires, 3 Marges, 6 Modificateurs de bonus, ~14 Reliques de gain/mécanique/quartier, 4–6 articles dédiés de Kiosque) + 6–7 quartiers + 4–5 profils de départ.
- **Jalon 3 (Extensions / Missions)** : **42 à 48 objets maximum**, à condition de lier les ajouts aux profils ou à une pondération douce (ex. $+20\%$ de poids aux objets compatibles avec l’Itinéraire ou les quartiers tirés) pour maintenir la probabilité de synergie au-dessus de $60\%$.

### Repères sur les roguelites courts existants

- ***Balatro*** :
  - *Ce qui est sûr* : **150 Jokers** en version 1.0 (plus 22 Tarots, 12 Planètes, 18 Spectrals, 32 Vouchers, 15 Decks) ; le joueur tient en général **5 Jokers** simultanément. Un catalogue aussi vaste marche parce que le joueur voit **très souvent** la boutique (après chaque blinde, avec relances payantes et boosters) et que beaucoup de Jokers sont substituables par rôle (+Mult, ×Mult, Jetons, Économie).
  - *Ce dont je ne suis pas sûr* : le nombre moyen exact de Jokers distincts vus sur une run standard de 8 Antes (probablement 35 à 55, sans chiffre officiel connu).
- ***Slay the Spire*** :
  - *Ce qui est sûr* : 4 personnages, chacun avec son propre pool d’environ **70–75 cartes** (ce cloisonnement empêche la dilution), plus un pool total de l’ordre de **170–180 reliques** (partagées + propres à chaque classe). Fin de run (Acte 3) : typiquement 25–35 cartes et 12–20 reliques.
  - *Ce dont je ne suis pas sûr* : le décompte exact à l’unité près des reliques après les dernières mises à jour.
- ***Luck be a Landlord*** (roguelite très court, 10–15 min) :
  - *Ce qui est sûr* : fonctionne avec plus de **100 symboles** et des dizaines d’objets/essences, mais compense la taille du pool en montrant 3 symboles après chaque tour (soit 100+ propositions par run).
  - *Ce dont je ne suis pas sûr* : le total exact dans la version actuelle (ordre de grandeur ~140–160 symboles et ~100 objets/essences).
- **Puzzles roguelites déterministes (*Into the Breach*, *Shotgun King*)** :
  - *Ce qui est sûr* : *Into the Breach* (tactique déterministe, info parfaite, runs ~30–45 min) obtient une rejouabilité énorme avec un catalogue d’armes modéré (quelques dizaines) surtout grâce à ses **escouades de départ** (8 de base + 1 secrète, puis +5 dans l’Advanced Edition). *Shotgun King* (échecs roguelite, ~15 min, 12 étages) obtient des runs très distinctes avec un catalogue moyen de cartes blanches/noires en **couplant un pouvoir à une contrainte de plateau** (logique très proche de la famille (a) de *Bouchon !*).
  - *Ce dont je ne suis pas sûr* : le nombre exact d’armes dans *Into the Breach* (après l’Advanced Edition) et le compte exact des cartes de *Shotgun King* (ordre de grandeur : ~40–50 cartes de chaque camp).

---

## 6. Arbitrage du plan : quoi avancer, quoi freiner

### Ce qu’il faut avancer dans le plan

1. **Priorité 1 — Les profils de départ (à avancer immédiatement, dès le jalon 1)** :
   - *Pourquoi* : C’est le meilleur ratio **variété perçue / coût de code** dans un puzzle déterministe (leçon d’*Into the Breach*). Un profil ne demande aucun système nouveau : juste 1 relique de départ (ou 1 Itinéraire), 1 lot de bonus et 1 silhouette de car.
   - *Cible* : 5 profils correspondant aux 5 archétypes (ex. *Omnibus* neutre, *Navette des écoles*, *Car du marché*, *Fourgon de voirie* pour Sapeur, *Mini-navette* pour Flux Tendu) : 2 ouverts dès la run 1, 3 débloqués très vite (runs 2, 4 et 7).
2. **Priorité 2 — Les correspondances de reliques (à intégrer dès la création des 26 objets)** :
   - *Pourquoi* : Les repousser à la fin garantit que les premiers tests sembleront plats. Pas besoin d’un système lourd de « bonus de set » : concevoir directement les 10 synergies mécaniques ci-dessus, et ajouter sur chaque carte un **badge d’école discret** (une icône d’archétype en coin) qui aide le joueur à repérer les paires sans texte supplémentaire.
3. **Priorité 3 — Des missions courtes qui débloquent ~10 objets (au milieu des 15 runs)** :
   - *Pourquoi* : Démarrer la run 1 avec **18–20 objets lisibles**, puis débloquer les **10–12 objets plus techniques** (Itinéraires avancés, *Balance de pari*, *Double électroaimant*) via 6–8 missions organiques (« Tenir le par 3 fois », « Faire une cascade de 3 », « Ouvrir 2 barrières »). Cela évite d’écraser un nouveau joueur tout en renouvelant le tirage entre les runs 3 et 12.

### Ce qu’il faut repousser ou cadrer fermement

1. **La boîte à gants (garder une relique pour la run suivante) → À repousser en dernier (voire à écarter du cœur de la 1.0)** :
   - *Effet pervers sur la variété* : elle incite rationnellement le joueur à **rejouer sa meilleure relique** en boucle, ce qui fait chuter $D_{\text{vis}}$ et grimper $P_{\max}$.
   - *Effet pervers sur l’équilibrage* : démarrer avec une relique supplémentaire gratuite décale le taux de victoire au front et fait doublon avec *Mascotte* (Dépôt) + les profils de départ. Si vous la gardez plus tard, limitez-la à une **relique de gain simple** et interdisez-la en Tournée du jour et aux paliers d’affluence records.
2. **Écran chargé en portrait** :
   - Plafonner à **5 emplacements de reliques visibles max** (1 *Itinéraire* + 1 *Marge* + 3 *Reliques/Modificateurs*) dans un bandeau supérieur d’icônes compact (tap pour l’infobulle, flash visuel discret quand une relique paie des tickets). Ne jamais afficher le texte des règles en permanence sur l’écran de jeu.
3. **Textes en 6 langues** :
   - Imposer un budget strict de **55 à 65 caractères max** par règle en français (l’allemand et le français débordent vite sur mobile), un **lexique fermé** de 12 termes de jeu (*rue, quartier, pic, par, pari, cascade, bus, voiture, barrière, garage, groupe, banc*), et un format visuel homogène « Condition → Effet » plutôt que des phrases avec sous-clauses d’exception.
4. **Dérive de calibration (cible 2/3 au front)** :
   - Ne jamais injecter 26 objets d’un coup sans filet : les intégrer **archétype par archétype** (vagues de 5 objets), relancer les 5 indicateurs de la section 1 à chaque vague, et vérifier systématiquement qu’aucune paire ne franchit le plafond de $85\%$ de victoire au front.


---

## Annexe : le texte envoyé

> Tu es game designer, spécialiste des roguelites courts et des puzzles déterministes. Réponds en français, en Markdown, de façon structurée et chiffrée. Ne copie aucun nom, personnage ou visuel d'un jeu existant : *Bouchon !* est un jeu original. Quand tu cites un jeu de référence, dis ce que tu sais de lui et signale ce dont tu n'es pas sûr.
> 
> # Le jeu : *Bouchon !*
> 
> Un puzzle original « car jam + embarquement de foule », en Rust, joué sur téléphone en portrait et dans le navigateur.
> 
> ## Règles d'un niveau
> 
> - **Parking.** Une grille jusqu'à 7×9. Chaque véhicule porte une flèche fixe. Le toucher le fait sortir dans le sens de sa flèche si la voie est libre jusqu'au bord. Trois véhicules : voiture (1 case, 4 places), camionnette (2 cases, 6 places), bus (3 cases, 10 places).
> - **Places d'attente.** Un véhicule sorti va sur une place d'attente libre : 5 ouvertes, 2 cadenassées. Sans place libre, le coup est refusé.
> - **Foule.** Une file colorée, entièrement visible (information parfaite, déterministe). La personne de tête monte dans le plus ancien véhicule garé de sa couleur. Un véhicule plein part et libère sa place. Plusieurs départs d'affilée font une **cascade**.
> - **Défaite** : places pleines et personne ne monte ; aucun coup possible ; un véhicule ne pourra plus se remplir (« siège perdu »). La défaite est expliquée par une **frise** qui montre jusqu'à quel coup la partie restait gagnable.
> - **Mécaniques** (au plus 2 par niveau) :
>   - **garages** : une case fixe qui sort une voiture de plus quand sa sortie se libère ; on voit la couleur de la suivante ;
>   - **groupes** : une couleur voyage par 2 ou 3 ; un groupe monte d'un bloc dans un véhicule qui a assez de sièges libres ;
>   - **barrières de couleur** : une barrière coupe une voie jusqu'à ce que k véhicules de sa couleur soient partis pleins ;
>   - **banc** (version 1.0) : un banc d'une place à côté de la tête de file ; on peut y asseoir la personne de tête, qui y reste jusqu'à ce qu'un véhicule de sa couleur la prenne.
> - **Le par** : le plus petit nombre de places occupées en même temps qui suffit pour gagner, calculé par le solveur. **Marge** = places ouvertes − par.
> - **Bonus** : Annuler (défait le dernier coup), + Place (ouvre une place cadenassée), Aimant (fait monter les passagers d'une couleur dans les véhicules déjà garés), Mélanger (permute les couleurs entre véhicules du parking de même taille), Grue (sort n'importe quel véhicule du parking, même bloqué).
> 
> ## La technique, qui borne la conception
> 
> - Chaque niveau est **généré** puis **prouvé gagnable sans aucun bonus** par un solveur exact. C'est une promesse du jeu.
> - Des **joueurs simulés** mesurent la difficulté : le glouton, et l'**anticipateur**, qui regarde deux coups plus loin. Le générateur vise une **bande** de taux de victoire de l'anticipateur (`look`). Les bots **ne jouent aucun bonus** ; + Place se simule en ouvrant une place (borne haute).
> - **Fait mesuré décisif** : une contrainte passée au générateur **avant** la génération (une couleur de moins, des garages, des groupes, des bus) **change le genre du niveau, presque pas sa difficulté** : le générateur recale vers sa bande. Une place de moins avant génération ne coûte que 0,04 à 0,06 de taux de victoire de l'anticipateur. Une contrainte posée **après** la génération mord fort, mais il faut prouver le niveau à nouveau, et la preuve échoue souvent.
> - **+1 place ouverte pèse énormément** : l'anticipateur passe de 0,59 à 0,81 par niveau en Difficile.
> - Les modificateurs se rangent en trois familles :
>   - **(a) paramètres d'avant génération** (taille, couleurs, part de bus, garages, groupes, barrières, bande visée) : le générateur recale, la preuve est gratuite ;
>   - **(a′) morsure après coup jusqu'au par** : fermer des places sans descendre sous le par laisse une solution connue, donc gratuit ;
>   - **(b) ressources et marge** (bonus, places ouvertes en plus, patience, monnaie) : un niveau gagnable sans rien le reste avec, preuve gratuite ;
>   - **(c) verbes nouveaux** (marche arrière, sortie à l'envers, autre règle d'embarquement) : coûteux, car le solveur et les bots doivent les apprendre (taille L). Exclus avant la toute dernière étape.
> - Trois idées déjà écartées parce qu'elles cassent le modèle : un départ anticipé (un véhicule part avec un siège vide : un passager se retrouve sans siège), une place temporaire qui se referme (le solveur suppose que les places ne font que se remplir), un cône de chantier posé sur une place (objet nouveau dans l'état).
> 
> # Le mode roguelike : « la Tournée »
> 
> - **8 niveaux** générés en **3 quartiers** (3, 3, puis 2 niveaux). Les niveaux 3 et 6 sont des pics ; le 8ᵉ est l'**heure de pointe**, dont la règle est annoncée dès l'accueil (« 4 places ouvertes », « deux couleurs en groupes », « barrière à 2 départs »…). Durée visée : 15 à 20 minutes.
> - **3 klaxons de patience** pour toute la run ; une défaite en coûte un et fait rejouer le niveau. Pas de 4ᵉ klaxon (décidé).
> - **Réserve de run** : 2 Annuler, 1 + Place et un troisième bonus tiré. Elle meurt avec la run, ne compte pas au score.
> - **Tickets** : la monnaie de la run. 3 par niveau gagné, +2 si l'occupation n'a jamais dépassé le par, +1 sans annulation, +3 par place pariée.
> - **Après chaque niveau gagné** : une récompense **parmi trois** (relique, bonus ou tickets ; tirage en sac ; toujours une option sûre), puis une **rue parmi deux** pour le niveau suivant. Une rue montre sa taille, ses mécaniques, son **allure** (fluide, dense, bouchée : la bande visée) et sa récompense.
> - **Kiosque** entre deux quartiers : 5 articles au plus (bonus, une relique parmi deux, un klaxon, une **sonde** qui dit « encore gagnable / perdu / incertain », un ticket de reprise). On peut y revendre un bonus.
> - **Pari des places** : avant un niveau, fermer 1 ou 2 places (jamais sous le par) contre 3 tickets chacune. Contrats « tenir le par » et « sans bonus ».
> - **Quartiers** : six, trois tirés par run. Écoles (beaucoup de bus), Vieille ville (grilles étroites), Zone d'activités (deux garages), Gare (une couleur en groupes), Marché (sept couleurs, peu de véhicules longs), Stade (une barrière). Plus tard, un quartier « Arrêt de car » avec le banc.
> - **Reliques de gain** (4 ou 5, deux « écoles ») : elles changent ce qui rapporte, pas ce qui est possible.
>   - École **Sobre** : Sobriété (la prime du par passe de 2 à 4 tickets), Rotation (+1 ticket par véhicule reparti au plus 2 coups après s'être garé).
>   - École **Convoi** : Covoiturage (+1 ticket par départ en cascade), Gros porteurs (un bus parti plein rapporte 2 tickets).
>   - **Prime de convoi** : dans une même cascade, chaque véhicule après le premier rapporte 1 ticket, 3 au plus par cascade et 6 au plus par niveau.
> - **Reliques de marge** (une seule active à la fois aujourd'hui) : Place de dépannage (une place cadenassée s'ouvre pour tout un quartier), Annulation offerte (la première annulation de chaque niveau est gratuite), Deuxième souffle (une défaite ne coûte pas de klaxon, une fois par run).
> - **Panneaux d'affluence** (difficulté choisie avant la run) : Travaux (une place fermée après génération sur 3 rues), Embouteillage (toutes les rues prennent une allure de plus), Patience courte (2 klaxons), Kiosque cher, Correspondances (deux couleurs groupées de plus partout).
> 
> ## La méta-progression (fixée, à ne pas rouvrir)
> 
> - Les **kilomètres**, gagnés à chaque run, achètent au **Dépôt 8 pièces à prix fixes**, complet vers la **15ᵉ run** (environ 4 heures) : Dépanneuse (une place s'ouvre après une défaite, une fois par run), Détour (une relance par run des cartes, rues ou kiosque), Feuille de route (tenir le par paie et recharge un Annuler), Klaxon d'or (une cascade de 3 recharge un Aimant), Mascotte (une relique de gain de départ au choix), Sursis de pointe, et deux pièces lourdes ouvertes par l'affluence.
> - Le **car** emporte **2 pièces, plus une par panneau posé, deux au plus**.
> - Plus tard : des **profils de départ** (l'Omnibus, la Navette des écoles avec Gros porteurs au départ et 1 Annuler, le Car du marché avec 2 Aimants), des **missions** qui ajoutent des reliques ou des quartiers au tirage, une **boîte à gants** (une relique gardée pour la run suivante).
> - La **Tournée du jour** (même tournée pour tous) est toujours nue, et une même rue doit donner le même niveau quels que soient les choix du joueur.
> - Cible de réussite : deux runs gagnées sur trois **au front**, l'affluence la plus haute où le joueur gagne encore.
> 
> # La demande du joueur, et le problème
> 
> Le joueur a accepté une méta courte (environ 15 runs) **à une condition** : « si c'est court, il faut que ce soit rejouable, et donc que chaque partie ait l'air différente, grâce aux différents objets combinés différemment ».
> 
> Le catalogue actuel la tient mal :
> - les reliques de gain changent ce qui rapporte, pas la façon de jouer ;
> - une seule relique de marge à la fois ;
> - les correspondances entre reliques (des paires qui valent plus ensemble) sont repoussées à la fin du plan ; les profils, missions et boîte à gants viennent tard.
> 
> # Ce que je te demande
> 
> 1. **Une mesure de la variété**, avant tout objet. Comment dire, avec des bots ou un modèle, que deux Tournées « ont l'air différentes » ? Propose 3 à 5 indicateurs calculables (par exemple : part du build le plus fréquent parmi les runs gagnées ; nombre d'archétypes distincts que prennent des bots ; distance entre deux runs successives sur ce que le joueur voit ; synergie réelle, une paire qui vaut plus que la somme), avec un seuil chiffré pour chacun et ce qu'il ne mesure pas.
> 2. **Des archétypes de build** pour la Tournée, 4 à 6, chacun avec une identité visible sur le plateau (on doit voir la différence à l'œil : d'autres véhicules, d'autres mécaniques, d'autres coups). Pour chacun : les objets qui le composent, la façon de jouer qu'il demande, et ce qui le fait apparaître dans une run (le tirage des quartiers, une relique, un profil).
> 3. **20 à 30 objets** (reliques, cartes, articles du kiosque, règles de quartier), surtout de la famille (a) et de la famille (b), qui **changent la façon de jouer**. Pour chacun : nom (en mots du jeu : transport, rue, car, gare…), règle en une ligne, famille (a), (a′), (b) ou (c), ce qu'il fait à la preuve, comment un bot pourrait mesurer sa valeur, et son archétype. Pense en particulier à :
>    - des objets qui **orientent le genre des niveaux suivants** (famille a : plus de bus, des groupes, des garages, une barrière), puisque le générateur recale la difficulté et que la preuve reste gratuite ;
>    - des objets qui **relâchent une mécanique** après la génération (par exemple lever la première barrière, laisser voyager seuls les passagers d'un groupe) : ils ajoutent des possibilités, donc la preuve « sans rien » devrait tenir, mais dis ce qu'il faudrait vérifier ;
>    - des objets dont **la valeur dépend du quartier** ou de la rue, pour que le bon choix change d'une run à l'autre ;
>    - des **modifications de bonus** (pas de verbe nouveau) : par exemple un Aimant qui agit sur deux couleurs, une Grue limitée aux bus.
> 4. **10 synergies** précises entre ces objets, ou avec les quartiers, panneaux et pièces du Dépôt, et **3 anti-synergies** qu'il faut éviter (un empilement de marge qui achète la run, un choix toujours dominant).
> 5. **Combien d'objets** il faut à chaque étape pour que deux runs diffèrent vraiment, avec un raisonnement chiffré (combien d'objets un joueur tient en fin de run, combien il en voit, combien il en faut dans le tirage). Donne ce que tu sais des tailles de catalogue de roguelites courts (*Balatro*, *Slay the Spire*, *Luck be a Landlord*, puzzles roguelites), en disant ce qui est sûr et ce qui ne l'est pas.
> 6. **Ce qui devrait avancer dans le plan**, parmi : les profils de départ, les missions qui ajoutent des objets au tirage, les correspondances de reliques, la boîte à gants. Et ce qui, au contraire, risque de nuire (écran chargé en portrait, textes à traduire en six langues, calibration).
> 
> Contraintes : rien de la famille (c) ; au plus 2 mécaniques par niveau ; jamais sous le par ; rien qui donne un 4ᵉ klaxon ; rien qui ajoute une pièce au Dépôt ou une place au car ; rien qui mette du hasard dans un niveau. Une icône et une ligne par règle.
