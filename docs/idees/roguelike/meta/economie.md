# L'économie de la méta verticale de la Tournée

Ce document chiffre une méta-progression **verticale** pour la Tournée : ce qu'on garde d'une run à l'autre rend plus fort. Il dit comment la concilier avec la cible de deux runs sur trois (décision Q2 du plan), ce que rapporte une run, ce que coûte chaque amélioration et combien de temps dure le tout. Il est écrit pour Guillaume, qui décide.

**Les marques.**
- **(mesuré)** : un chiffre de `faisabilite.md`, pris sur la v0.3.1.
- **(calcul)** : un chiffre que j'ai calculé avec le modèle du §2. Les scripts étaient jetables ; la méthode est en annexe.
- **[estimation]** : une valeur que personne n'a mesurée. Il faudra la remplacer par une mesure (§4).
- **[hypothèse]** : un choix de réglage, ou une durée de jeu.

**Les noms proposés**, comme noms de travail :
- les **kilomètres** (km) : la monnaie de la méta ;
- le **Dépôt** : l'écran où on les dépense, entre deux runs ;
- la **dotation** : ce que le car peut emporter du Dépôt pour une run.

**Les renvois.** [S1] à [S17] renvoient aux sources du §7. « Plan » renvoie à `plan.md`, « faisabilité » à `faisabilite.md`, « Gemini » à `meta/gemini/m4_economie_courbe.md`.

---

## En bref

- **Le conflit.** Une méta verticale rend la Tournée plus facile à chaque achat. Sans contrepoids, la Tournée de base passe de 60 % à 93 % de réussite quand le Dépôt est complet (calcul). La cible de deux sur trois ne tient plus. On retrouve le défaut d'aujourd'hui : un jeu trop facile, des bonus qui dorment.
- **Ma recommandation : le front d'affluence, avec une dotation.**
  - Deux runs sur trois reste la cible, mais **là où l'on joue** : au front, c'est-à-dire à l'affluence la plus haute qu'on tient.
  - La méta sert à **aller plus loin dans l'affluence**. Avec le Dépôt complet, on tient deux sur trois avec quatre panneaux (affluence 7) au lieu d'aucun.
  - **La dotation** limite ce qu'on emporte : 2 points d'équipement à l'affluence 0, un de plus par point d'affluence. La Tournée de base plafonne ainsi à 70 % au lieu de 93 % (calcul).
  - **Une rampe courte.** La Tournée nue est réglée à 60 %. Les trois premiers achats (200 km, vers la 3ᵉ run) la portent à 2/3.
- **L'économie.**
  - Une run gagnée rapporte 100 km à l'affluence 0 ; une défaite, 32 km en moyenne.
  - Un multiplicateur (×1,0 à ×1,9) et une prime de record paient l'affluence.
  - Le Dépôt compte 11 rangs pour 4 710 km. Au front, il est complet vers la **39ᵉ run**, après **environ 11 h 30** de jeu [estimation].
- **Le Klaxon n'est pas vendu.** Un point de patience permanent vaut +14 points de run à lui seul (calcul). Je le remplace par le **Sursis** : la première défaite du dernier quartier ne coûte pas de klaxon (+8,7 points), puis dès le 2ᵉ quartier (+4,8 de plus).
- **La garantie reste intacte.** Tout ce que vend le Dépôt est de la famille (b) : de la marge. Rien ne touche la bande `look`, le générateur ou le solveur. Chaque niveau reste prouvé gagnable sans bonus.
- **Deux défauts du plan, trouvés en chemin.**
  - Le panneau Travaux, tel qu'il est écrit, retire environ 35 points de run (calcul), loin des 5 à 20 visés.
  - La place ouverte pour toute la run, vendue au kiosque, porte la run à 93 %, au-delà du plafond de 75 % que le plan se fixe.
- **Gemini calcule juste.** J'ai retrouvé tous ses chiffres binomiaux. Ses erreurs sont ailleurs : dans les entrées (une place de plus, Travaux), dans la durée d'une défaite, et dans un verrou qui bloque l'achat mais pas l'usage (§6).

---

## 1. Le conflit

### 1.1 Le conflit, simplement

- Une méta **verticale** : chaque run laisse quelque chose qui rend la suivante plus facile.
- Une cible **fixe** : gagner environ deux runs sur trois.
- Si la difficulté ne bouge pas, chaque achat éloigne de la cible. Avec le Dépôt que je propose, la Tournée de base irait de 60 % à 93 % (calcul, §2.5).
- Or le joueur visé trouve déjà le jeu facile et n'utilise pas ses bonus (plan, §3.3). À 93 %, ils redormiraient.

Il n'y a que trois façons d'en sortir :
1. la méta s'arrête quand la cible est atteinte ;
2. la difficulté monte avec la méta, au choix du joueur ;
3. la méta ouvre un contenu plus long, qui demande plus de force.

Les études de genre disent la même chose avec d'autres mots. Le vrai problème est le calibrage : trop faible, la méta ne compte pas ; trop forte, elle écrase le défi de la run [S16]. La règle courante : la méta doit « enrichir, pas banaliser » le défi de chaque run [S15].

### 1.2 Ce que cela change au plan

- **Le plan disait le contraire.** Selon lui, la méta élargit le choix et ne rend pas le joueur plus fort (§1 et §5.16). Ce document revient sur ce point, à la demande de Guillaume.
- **La partie horizontale du plan reste** : catalogue, quartiers, cosmétiques, records par affluence.
- **La décision Q2 doit être relue.** Je propose : « deux runs sur trois **au front** ». À l'affluence 0, la Tournée part de 60 % et plafonne à 70 %.

### 1.3 Trois façons de le résoudre

| | A. La rampe | B. Le front d'affluence | C. La Tournée qui s'allonge |
|---|---|---|---|
| **Principe** | On part sous 2/3. La méta y amène, puis s'arrête. | 2/3 reste la cible, au front. La méta permet de tenir 2/3 avec plus de panneaux. | La méta ouvre des Tournées de 10, puis de 12 niveaux. |
| **Chiffres** | Partir à 50 %. Sursis I, Dépanneuse I et Reprise portent la run à 68 % (calcul), pour 780 km, soit une douzaine de runs. | Front de l'affluence 0 à l'affluence 7 en 39 runs. Tournée de base plafonnée à 70 % par la dotation (calcul, §2). | À 3 klaxons, 2/3 demande p = 0,830 sur 10 niveaux et p = 0,855 sur 12, contre 0,796 sur 8 (calcul). |
| **Pour** | Simple. Le progrès se sent vite. | « Aller plus loin » a un sens concret : plus d'affluence. Elle réutilise les panneaux du plan. La verticale dure une quarantaine de runs. | Le sens littéral d'« aller plus loin ». |
| **Contre** | Les douze premières runs ne tiennent pas Q2. La verticale s'arrête vers la 12ᵉ run : ensuite, il n'y a plus de force à gagner. | Sans garde-fou, la Tournée de base monte à 93 %. Pour sentir la méta, il faut poser des panneaux. | Une Tournée de 12 niveaux gagnée dure environ 27 minutes [estimation]. Perdre au 11ᵉ niveau coûte cher. La méta doit fournir +0,06 de p par niveau. |

**Une quatrième voie, écartée.** La bande `look` suivrait la méta pour garder 2/3 en permanence. Le joueur paierait des améliorations qu'il ne sentirait jamais. C'est un élastique, pas une progression.

### 1.4 Ma recommandation : B, avec une dotation et une rampe courte

- **Le front.** La cible de deux sur trois s'applique à l'affluence où l'on joue. Le record, le multiplicateur et les primes se gagnent au front.
- **La dotation.** Le car du Dépôt emporte une **charge** limitée : 2 points à l'affluence 0, plus 1 par point d'affluence. Chaque amélioration a un poids : 0, 1 ou 2. Ce qu'on a acheté reste acquis. Avant la run, on choisit ce qu'on emporte.
  - Sans dotation, la Tournée de base finit à 93 %. Avec, elle plafonne à 70 % (calcul).
  - Le précédent existe. Dans *Hades II*, le nombre de cartes d'Arcanes qu'on peut équiper dépend d'une jauge, le Grasp [S17]. Ici, la jauge grandit avec l'affluence, pas avec la méta.
- **La rampe courte.** La Tournée nue est réglée à 60 % pour Guillaume, sur ses runs mesurées (§2.3). Les trois premiers achats la portent à 66,5 %, vers la 3ᵉ run.
  - Sur 5 runs, personne ne distingue 60 % de 67 % : l'écart type d'une proportion sur 5 runs est d'environ 22 points (calcul). Ce que le joueur sent, ce sont les objets.
- **Pourquoi B plutôt que A.** A règle le conflit en arrêtant la verticale vers la 12ᵉ run. B la fait durer une quarantaine de runs, et la relie au seul levier que le plan donne déjà au joueur : les panneaux.
- **Pourquoi pas C.** C demande des niveaux plus doux, ou accepte des défaites très tardives. Une « Grande Tournée » pourra venir plus tard, comme variante.

---

## 2. Le modèle chiffré

### 2.1 La formule de base

Une run compte N = 8 niveaux. On a 3 klaxons : la 3ᵉ défaite arrête la run. On peut donc perdre k = 2 fois. Chaque niveau se gagne avec la probabilité p. Une défaite fait rejouer le même niveau.

$$P(\text{gagner la run}) = \sum_{j=0}^{k} \binom{N-1+j}{j}\, p^{N}\, (1-p)^{j}$$

Ce que dit la formule, morceau par morceau :
- Pour gagner, il faut 8 victoires avant la 3ᵉ défaite.
- Le terme j compte les runs gagnées avec exactement j défaites.
- **p⁸** : les 8 victoires. **(1 − p)ʲ** : les j défaites.
- **C(7 + j, j)** : les façons de placer ces j défaites. La dernière partie jouée est toujours la 8ᵉ victoire. Les j défaites se rangent donc n'importe où parmi les 7 + j parties d'avant.

**Un exemple, à p = 0,80.**
- p⁸ = 0,1678.
- j = 0 : 0,1678.
- j = 1 : 8 × 0,2 × 0,1678 = 0,2684.
- j = 2 : 36 × 0,04 × 0,1678 = 0,2416.
- Total : **0,678**, soit 68 %.

**Une autre lecture, identique.** Gagner, c'est réussir au moins 8 parties sur les 8 + k premières jouées. Les deux formules donnent le même nombre (vérifié par le script, à 10⁻¹² près).

**Réussite de run selon p et la patience** (calcul, essais indépendants) :

| p par niveau | 1 klaxon | 2 | **3** | 4 | 5 |
|---|---|---|---|---|---|
| 0,70 | 5,8 % | 19,6 % | 38,3 % | 57,0 % | 72,4 % |
| 0,74 | 9,0 % | 27,7 % | **49,6 %** | 68,5 % | 82,1 % |
| 0,77 | 12,4 % | 35,1 % | 58,6 % | 76,7 % | 88,1 % |
| 0,80 | 16,8 % | 43,6 % | **67,8 %** | 83,9 % | 92,7 % |
| 0,84 | 24,8 % | 56,5 % | **79,4 %** | 91,5 % | 96,9 % |
| 0,90 | 43,0 % | 77,5 % | 93,0 % | 98,1 % | 99,6 % |

À 3 klaxons, une run sur deux demande p = 0,741, deux sur trois p = 0,796, quatre sur cinq p = 0,842 (calcul). **Je retrouve les chiffres du plan** (§4.3).

### 2.2 Ce que le modèle ajoute

**Des niveaux de difficulté différents.** On calcule alors pas à pas. On note f(i, r) la chance de finir la run depuis le niveau i, avec r défaites encore permises :

$$f(i, r) = p_i \cdot f(i+1, r) + (1 - p_i) \cdot f(i, r-1)$$

En mots : on gagne le niveau i et on passe au suivant, ou on le perd et on le rejoue avec une défaite de moins en réserve.
- Exemple : niveaux normaux à 0,84, pics (3 et 6) à 0,76, heure de pointe à 0,70. La run se gagne à 67,5 %. C'est la même chose qu'un taux uniforme de 0,799 (calcul).
- Les pics peuvent donc être nettement plus durs que le reste, sans changer la cible.

**Une place de plus divise l'échec par deux environ** (mesuré, puis calcul).
- Mesure : avec une place ouverte de plus, l'anticipateur passe de 0,59 à 0,81 en Difficile, et de 0,34 à 0,71 en Expert (faisabilité, §2).
- Lu en taux d'échec : 0,41 devient 0,19 (× 0,46) et 0,66 devient 0,29 (× 0,44). Les deux mesures donnent le même facteur.
- J'en tire la règle du modèle : **une place de plus multiplie le taux d'échec par 0,45**. Ajouter +0,22 à un niveau qui est déjà à 0,80 n'aurait pas de sens : on dépasserait 1.

**Une place fermée après coup** (mesuré). En Difficile, l'anticipateur passe de 0,53 à 0,21 sur les niveaux restés gagnables. Lu de la façon la plus douce, l'échec est multiplié par 1,68.

**La bande suit à moitié** (mesuré). Une bande relevée de 0,13 n'a relevé le taux obtenu que de 0,07 (0,77 puis 0,84). La pente vaut 0,54.

**Les objets que les bots ne jouent pas.** Trois valeurs sont des estimations. Je les ai réglées pour retomber sur la cible du plan.
- **Un Annuler** sauve une partie qui allait être perdue avec la probabilité 0,15 [estimation].
- **Une + Place**, ouverte au moment critique, la sauve avec la probabilité 0,40 [estimation]. La borne mesurée est 0,55 : c'est l'effet d'une place ouverte dès le départ.
- **Un ticket de reprise** fait repartir de la frise : le taux d'échec de cette partie est multiplié par 0,5 [estimation].
- **Le réglage.** Avec ces valeurs, la réserve de départ du plan (2 Annuler, 1 + Place, 1 bonus tiré) ajoute environ 21 points de run. Le plan vise 10 à 25 points (§7.4). Avec des valeurs plus généreuses (0,25 et 0,45), elle en ajouterait 28 : trop.

**Le joueur humain.** Quand Guillaume rejoue un niveau, il a vu la frise. J'ajoute donc un facteur ρ : au 2ᵉ essai d'un niveau, le taux d'échec est multiplié par ρ = 0,6 [hypothèse]. Les colonnes « humain » l'utilisent. Elles ne remplacent pas la mesure de l'étape 1.

**Où se perdent les runs.** À la base, 36 % des défaites tombent aux niveaux 7 et 8. Une run perdue a franchi 4,5 niveaux en moyenne (calcul). C'est pour cela que le Sursis du dernier quartier vaut autant.

### 2.3 La base : la réserve du plan comprise

- **p** désigne le taux de l'anticipateur au premier essai, sans bonus. Les cartes entre les niveaux et le kiosque y sont repliés : la bande les absorbe, puisque le plan la règle sur la réussite totale.
- La réserve de départ du plan est comptée à part, parce que la méta y ajoute des charges.

| Réussite visée, réserve du plan comprise | p par niveau nécessaire (calcul) |
|---|---|
| 50 % | 0,662 |
| **60 % (la Tournée nue proposée)** | **0,703** |
| 2/3 | 0,731 |
| 75 % | 0,766 |

Pour Guillaume, ce p n'est qu'un repère. Le réglage se fait sur la part de runs qu'il perd vraiment (plan, étape 1).

**Bot ou Guillaume : sur qui règle-t-on les 60 % ?**
- **Les tableaux sont en « bot »** : la bande y donne 60 % à l'anticipateur.
- **Pour un joueur qui apprend de ses défaites** (ρ = 0,6), cette même bande donne déjà 65,8 % à la 1ʳᵉ run. Q2 serait tenue dès le départ ; la rampe ne se sentirait que dans les objets.
- **Pour une vraie rampe chez Guillaume**, ses 60 % mesurés demandent une bande plus basse : p = 0,677, où le bot ne gagne que 54 % (calcul). Toutes les colonnes « bot » baissent alors d'environ 6 points.
- **Ma recommandation** : régler sur Guillaume, à 60 % mesurés. Les colonnes « bot » restent l'outil de calibrage, et le front affiché se calcule sur ses propres runs (MD19).

### 2.4 La patience, les places et les cartes

À la base (p = 0,703), en calcul :

| État | Bot, sans réserve | Bot, réserve du plan | Humain (ρ = 0,6), réserve |
|---|---|---|---|
| 3 klaxons | 39,1 % | **60,0 %** | 65,8 % |
| 4 klaxons | 57,8 % | 74,2 % | 81,1 % |
| 5 klaxons | 73,2 % | 84,5 % | 90,8 % |
| 3 klaxons + Sursis I (niveaux 7–8) | | 68,7 % | |
| 3 klaxons + Sursis II (niveaux 4–8) | | 73,5 % | |
| 3 klaxons + 1 Dépanneuse | | 64,4 % | |
| 4 klaxons + 1 Dépanneuse | | 78,0 % | |

**La place ouverte pour toute la run**, que le plan vend au kiosque (§5.6) :
- achetée au départ : 60,0 % → **93,3 %** ;
- achetée au premier kiosque (niveaux 4 à 8) : **82,4 %** ;
- pour le dernier quartier seulement (niveaux 7 et 8) : 69,1 %.

Le plan fixe pour elle un plafond de 75 % (§7.4). Il n'est tenu que dans le dernier cas.

**Une carte de plus au choix** (calcul). Chance que la carte voulue soit proposée :

| Sac | 3 cartes proposées | 4 cartes proposées |
|---|---|---|
| 4 sortes (étape 1) | 75 % | 100 % |
| 8 sortes | 38 % | 50 % |
| 12 sortes (étape 2 et après) | 25 % | 33 % |

L'effet sur la run dépend de ce que valent les cartes. Je l'estime faible : +0,7 point [estimation].

### 2.5 La réussite selon l'état du Dépôt et l'affluence

**Les panneaux, un par un**, à la base (p = 0,703, 3 klaxons) :

| Panneau (points) | Modèle | Effet sur la run | Dans 5–20 points ? |
|---|---|---|---|
| Travaux (3), tel qu'écrit : ~6 niveaux sur 8 | échec × 1,68 (mesuré, lecture douce) | **−35,1** | non |
| Travaux réduit (3) : pics et heure de pointe | idem, 3 niveaux | −20,7 | limite |
| Embouteillage (2) | −0,054 sur les 5 rues (pente 0,54 mesurée) | −8,3 | oui |
| Patience courte (2) | un klaxon de moins (exact) | −19,0 | oui, mais pèse 3 points |
| Kiosque cher (1) | échec × 1,03 [estimation] | −2,2 | non |
| Correspondances (1) | −0,015 par niveau [estimation] | −3,7 | non |

Pour la suite, j'utilise **Travaux réduit** (règle MD14).

**Une réserve sur Travaux réduit.** Travaux ne ferme une place que « si la marge le permet », jamais sous le par. Or les pics et l'heure de pointe sont les niveaux les plus serrés : la marge y manque souvent. En Expert, une place fermée après coup a rendu 72 niveaux sur 80 ingagnables (mesuré). Le modèle applique pourtant la morsure aux trois niveaux.
- **L'autre placement** : une rue par quartier (niveaux 2, 5 et 7). L'effet est presque le même : −20,2 points (calcul).
- **Il chevauche Embouteillage** : ensemble, ils retirent 31,8 points au lieu de 27,1.
- **Je recommande les rues** si la mesure montre que la marge manque aux pics (§4.1). Les tableaux qui suivent utilisent les pics ; la sensibilité est donnée après le tableau du front.

**La matrice**, avec la dotation. Pour chaque total d'affluence, je prends les panneaux qui laissent la meilleure réussite, et le meilleur équipement qui tient dans la charge (calcul, bot) :

| Dépôt | A0 | A2 | A4 | A6 | A7 | A8 | A9 | A0 **sans** dotation |
|---|---|---|---|---|---|---|---|---|
| vide | 60,0 | 54,0 | 45,6 | 30,3 | 26,4 | 18,2 | 15,6 | 60,0 |
| 3 rangs | 66,5 | 61,1 | 53,5 | 39,0 | 35,0 | 23,4 | 20,6 | 66,5 |
| 5 rangs | 68,5 | 66,0 | 58,9 | 45,5 | 41,6 | 26,2 | 23,4 | 70,9 |
| 7 rangs | 70,0 | 72,8 | 68,9 | 56,1 | 52,1 | 36,2 | 32,8 | 79,6 |
| 9 rangs | 70,0 | 73,5 | 74,0 | 66,6 | 64,7 | 50,2 | 46,8 | 86,5 |
| 11 rangs (complet) | 70,0 | 73,5 | 74,0 | 69,5 | **68,5** | 58,7 | 57,4 | **92,7** |

Les panneaux retenus : A2 = Kiosque cher + Correspondances ; A4 = + Embouteillage ; A6 = Travaux + Embouteillage + Kiosque cher ; A7 = les mêmes + Correspondances ; A8 et A9 ajoutent Patience courte.

Ce qu'on lit :
- **Sans dotation**, la base monte de 60 % à 92,7 %.
- **Avec**, elle plafonne à 70 %.
- **La diagonale tient deux sur trois** : chaque état a une affluence où la run reste entre 62 et 69 %.
- **Un défaut visible** : à partir de 7 rangs, A2 rapporte plus qu'A0 (72,8 contre 70,0). Les deux petits panneaux coûtent moins que la charge qu'ils ouvrent. Il faut les renforcer (règle MD13).

**Le front, rang par rang.** Le front est l'affluence la plus haute où la run reste à 62 % ou plus (calcul) :

| Rangs | Dernier achat | Front | Bot | Humain |
|---|---|---|---|---|
| 0 | | A0 | 60,0 | 65,8 |
| 1 | Annuler I | A0 | 61,5 | 67,1 |
| 2 | Sonde | A0 | 62,2 | 67,8 |
| 3 | Dépanneuse I | A1 | 64,6 | 68,4 |
| 4 | Bourse | A2 | 62,6 | 66,6 |
| 5 | Reprise | A3 | 62,1 | 64,9 |
| 6 | Choix élargi | A3 | 62,8 | 65,6 |
| 7 | Sursis I | A4 | 68,9 | 73,5 |
| 8 | + Place I | A6 | 64,8 | 70,7 |
| 9 | Dépanneuse II | A7 | 64,7 | 69,5 |
| 10 | Sursis II | A7 | 65,3 | 70,4 |
| 11 | + Place II | A7 | 68,5 | 73,3 |

Aucun rang ne fait monter le front de plus de 2 points. A8 et A9 restent au-delà : 58,7 % et 57,4 % pour le bot, 62 % et 60 % pour l'humain. Ce dernier palier se gagne à l'adresse.

**La courbe tient-elle si mes estimations de panneaux sont fausses ?** Quatre variantes (calcul, 4 000 trajectoires chacune) :

| Variante | Front final | Réussite au front final | Dépôt complet (run médiane) |
|---|---|---|---|
| Les tableaux de ce document | A7 | 68,5 % | 39ᵉ |
| Travaux sur trois rues (2, 5, 7) | A7 | 65,6 % | 41ᵉ |
| Kiosque cher et Correspondances durcis à −4,5 points chacun (MD13) | A7 | 65,3 % | 42ᵉ |
| Les deux à la fois | A7 | 62,2 % | 44ᵉ |
| Travaux tel que le plan l'écrit (~6 niveaux) | **A6** | 63,8 % | 42ᵉ |

- La forme ne change pas : le front finit à A6 ou A7, le Dépôt entre la 39ᵉ et la 44ᵉ run.
- Avec des petits panneaux durcis, le front monte un peu plus lentement en chemin : A2 au lieu de A3 vers la 10ᵉ run.
- Les lignes du front à 62,1–62,8 % n'ont pas de marge : avec ces variantes, elles tombent d'un point d'affluence.

### 2.6 Les monnaies : ce que rapporte une run

**Les kilomètres** se gagnent à la fin de la run, gagnée ou perdue.
- Chaque niveau gagné : **5 km** au 1ᵉʳ quartier, **10** au 2ᵉ, **15** au 3ᵉ.
- Le terminus (la run gagnée) : **+25 km**.
- Le total d'une run gagnée : 15 + 30 + 30 + 25 = **100 km**.
- Le multiplicateur d'affluence : **× (1 + 0,1 × A)**.
- La **prime de record** : 50 km par point d'affluence au-dessus de son record, à la première victoire. Les points sautés sont payés aussi.
- Les tickets et les bonus restants ne se convertissent pas.

| Issue | A0 (× 1,0) | A3 (× 1,3) | A6 (× 1,6) | A9 (× 1,9) |
|---|---|---|---|---|
| Défaite au 1ᵉʳ niveau | 0 | 0 | 0 | 0 |
| Défaite après 2 niveaux | 10 | 13 | 16 | 19 |
| Défaite après 4 niveaux | 25 | 33 | 40 | 48 |
| Défaite après 6 niveaux | 45 | 59 | 72 | 86 |
| Défaite au 8ᵉ niveau | 60 | 78 | 96 | 114 |
| **Victoire** | **100** | **130** | **160** | **190** |

**Ce que rapporte une run en moyenne**, et à la minute (calcul ; durées du §2.9) :

| Situation | Réussite | km par défaite | km par run | Minutes par run | km par minute |
|---|---|---|---|---|---|
| Tournée nue, A0 | 60,0 % | 32 | 73 | 16,8 | 4,3 |
| Dépôt complet, A0, avec dotation | 70,0 % | 27 | 78 | 17,3 | 4,5 |
| Dépôt complet, A0, sans dotation | 92,7 % | 41 | 96 | 18,7 | 5,1 |
| **Dépôt complet, au front (A7)** | 68,5 % | 36 × 1,7 | **135** | 18,0 | **7,5** |

Le front rapporte 1,7 fois plus à la minute que l'affluence 0. Rester en bas pour amasser ne paie pas.

### 2.7 Les coûts : le Dépôt rang par rang

| # | Rang | Ce qu'il fait | Poids | Effet seul (calcul) | Coût | Cumul | Achat (run médiane, p10–p90) |
|---|---|---|---|---|---|---|---|
| 1 | Annuler I | +1 Annuler au départ | 1 | +1,6 [estimation] | 30 | 30 | 1 (1–2) |
| 2 | Sonde | une sonde au départ | 0 | +0,7 [estimation] | 60 | 90 | 1 (1–3) |
| 3 | Dépanneuse I | après un bouchon, une place cadenassée s'ouvre pour rejouer ce niveau, une fois par run | 1 | +4,5 | 110 | 200 | 3 (2–4) |
| 4 | Bourse | +5 tickets au départ | 1 | +1,5 [estimation] | 170 | 370 | 5 (4–6) |
| 5 | Reprise | un ticket de reprise au départ | 1 | +3,7 [estimation] | 250 | 620 | 7 (6–9) |
| 6 | Choix élargi | 4 cartes au lieu de 3 | 0 | +0,7 [estimation] | 330 | 950 | 10 (8–12) |
| 7 | Sursis I | la 1ʳᵉ défaite du 3ᵉ quartier ne coûte pas de klaxon | 2 | +8,7 | 420 | 1 370 | 14 (12–16) |
| 8 | + Place I | +1 + Place dans la réserve | 2 | +8,1 [estimation] | 520 | 1 890 | 18 (16–21) |
| 9 | Dépanneuse II | une 2ᵉ dépanneuse par run | 1 | +3,5 de plus | 780 | 2 670 | 24 (22–27) |
| 10 | Sursis II | le Sursis vaut dès le 2ᵉ quartier | 2 | +4,8 de plus | 940 | 3 610 | 31 (28–34) |
| 11 | + Place II | une 2ᵉ + Place dans la réserve | 2 | +6,8 de plus [estimation] | 1 100 | 4 710 | 39 (36–43) |

- **Les prix montent de 1,2 à 2 fois d'un rang au suivant.** Le premier coûte 30 km : une run gagnée paie les deux premiers rangs. C'est le modèle de la gourde de *Dead Cells* : 5 cellules le premier rang, puis 50, 150 et 300 [S10].
- **Le prix par point monte** : 24 km le point pour la Dépanneuse I, 48 pour le Sursis I, 196 pour le Sursis II. Les derniers rangs rapportent moins par kilomètre.
- **Un rang retiré : Annuler II.** Dans le modèle, un 5ᵉ Annuler ne vaut que +0,3 point. Je ne vends pas un rang qui ne fait rien.
- **Le plus long écart entre deux achats** : 8 runs en médiane, 10 au pire sur dix joueurs (calcul). Entre deux, le compteur avance à chaque run.
- **Les poids** : 1 point de charge vaut environ 4 à 5 points de run à la base. La Sonde et le Choix élargi pèsent 0 : ils informent, ils ne sauvent rien.
- **Les 11 rangs pèsent 13 points**, et la charge plafonne à 11, à l'affluence 9. Même au sommet, on ne peut pas tout emporter : il reste un choix.
- **La réserve dépasse la cible du plan, au front.** La réserve de départ du plan ajoute déjà 21 points ; la + Place I et la + Place II en ajoutent environ 8 et 7. On dépasse les 10 à 25 points que le plan vise (§7.4). C'est voulu : au front, les panneaux reprennent cette marge. À l'affluence 0, la dotation (2 points) ne laisse emporter qu'une seule + Place.

### 2.8 Le tableau run par run

Un joueur qui suit le front, en médiane sur 4 000 trajectoires simulées (calcul). L'achat se fait dans l'ordre du §2.7, dès qu'on a de quoi. On joue l'affluence la plus haute qui reste à 62 % ou plus.

| Run | Temps joué [estimation] | Ce qu'on possède | Affluence jouée | Réussite attendue (bot / humain) | A0 avec dotation | km en poche | Ce qui reste à viser |
|---|---|---|---|---|---|---|---|
| **1** | 0 | rien | A0 | 60,0 % / 65,8 % | 60,0 % | 0 | Annuler I (30 km) et Sonde (60) : une run gagnée les paie. |
| **5** | 1,2 h | Annuler I, Sonde, Dépanneuse I | A1 (Kiosque cher) | 64,6 % / 68,4 % | 66,5 % | 55 | Bourse (170), Reprise (250). Premier record. |
| **10** | 2,6 h | + Bourse, Reprise | A3 (Embouteillage, Kiosque cher) | 62,1 % / 64,9 % | 68,5 % | 150 | Choix élargi (330), puis Sursis I (420), le premier grand achat. |
| **20** | 5,5 h | + Choix élargi, Sursis I, + Place I | A6 (Travaux réduit, Embouteillage, Kiosque cher) | 64,8 % / 70,7 % | 70,0 % | 350 | Dépanneuse II (780), Sursis II (940). |
| **40** | 11,5 h | les 11 rangs, complets vers la 39ᵉ run | A7 (+ Correspondances) | 68,5 % / 73,3 % | 70,0 % | 490 | Plus rien à acheter. A8 et A9 : 59 % et 57 % pour le bot. |
| **80** | 23,5 h | les 11 rangs | A7 à A9 | 68,5 % à A7 ; 57 à 62 % à A9 | 70,0 % | ~5 500 au compteur | Le record d'A9, le catalogue, la Tournée du jour. Plus de puissance à gagner. |

**Ce que fait un joueur qui ne pose jamais de panneau** (calcul) :
- avec la dotation, sa Tournée monte de 60 % à 70 % et s'arrête là, dès le 7ᵉ rang (vers la 15ᵉ run). Les rangs suivants ne lui servent à rien à l'affluence 0. Rien ne l'oblige à les acheter : pas de grind ;
- sans la dotation, elle monterait à 92,7 %.

### 2.9 La durée totale [estimation]

Rien dans le dépôt ne mesure le temps de jeu. Mes hypothèses :
- une partie gagnée : 1,8 minute ; une partie perdue : 1,3 minute ;
- entre deux niveaux (relevé, carte, carrefour) : 0,25 minute ;
- accueil et bilan : 1 minute.

**Les durées qui en sortent :**
- Une run gagnée compte 8 parties gagnées et 1,1 partie perdue en moyenne : **environ 19 minutes**.
- Une run perdue compte 4,5 parties gagnées et 3 parties perdues : **environ 14 à 17 minutes**. Une défaite compte toujours ses trois parties perdues.
- Une run moyenne : **17 à 18 minutes**.

**Le total, au front :**

| Repère | Run (médiane) | Temps joué |
|---|---|---|
| La Tournée de base à 2/3 (3 rangs) | 3ᵉ | ~40 minutes |
| Le premier grand achat (Sursis I) | 14ᵉ | ~4 heures |
| Le Dépôt complet | 39ᵉ (36ᵉ–43ᵉ) | **~11 h 30** (10 h 30 – 12 h 30) |
| 80 runs | 80ᵉ | ~23 h 30 |

Si une partie prend 2,25 minutes, le milieu de la fourchette du plan, tout s'allonge d'environ 20 % : le Dépôt complet arrive après 14 heures.

---

## 3. Chaque type d'amélioration

Effet à la base (60 %), en points de réussite de run, sauf mention.

| Type | Ce qu'il fait en jeu | Effet chiffré | D'où vient le chiffre | La garantie « prouvé sans rien » |
|---|---|---|---|---|
| **Klaxon** (patience 3 → 4 → 5) | un point de patience de plus au départ | +14,2 (4 klaxons) ; +24,5 (5) | calcul exact | gardée (famille b). **Pas vendu** : trop gros pour un rang (MD9). La patience reste au kiosque, plafonnée à 4. |
| **Sursis I / II** | la 1ʳᵉ défaite du 3ᵉ quartier (puis dès le 2ᵉ) ne coûte pas de klaxon | +8,7 ; puis +4,8 | calcul exact, même modèle que la patience | gardée : rien ne touche le niveau |
| **Dépanneuse I / II** | après un bouchon, une place cadenassée s'ouvre pour rejouer ce niveau | +4,5 ; puis +3,5 | mesuré (échec × 0,45) + calcul | gardée : la place s'ouvre après la génération ; le modèle la connaît (`unlocked`) |
| **+ Place de réserve I / II** | une + Place de plus dans la réserve | +8,1 ; puis +6,8 | estimation (sauvetage 0,40 ; borne mesurée 0,55, qui donnerait +14) | gardée : état représentable (faisabilité, §2b) |
| **Annuler I** | un Annuler de plus | +1,6 (un 2ᵉ rang : +0,3, retiré) | estimation, réglée sur la cible de la réserve du plan | gardée |
| **Reprise** | un ticket de reprise au départ | +3,7 | estimation (échec × 0,5 depuis la frise) ; mesurable par B10 | gardée : `solve_state` existe déjà |
| **Sonde** | une sonde au départ | +0,7 pour un humain ; 0 pour un bot | estimation | gardée : lecture seule |
| **Bourse** | +5 tickets au départ | +1,5 | estimation (passe par le kiosque) | gardée |
| **Choix élargi** | 4 cartes au lieu de 3 | la carte voulue sort à 100 % au lieu de 75 % (sac de 4), 33 % au lieu de 25 % (sac de 12) ; run : +0,7 | calcul pour l'offre ; estimation pour la run | gardée : tirage entre les niveaux |
| **Place ouverte pour toute la run** | une place de plus sur les 8 niveaux | +33 (93,3 %) | mesuré + calcul | gardée, mais **exclue** : elle achète la run (MD15) |
| **Rue plus fluide, couleur de moins** | la bande remonte pour un niveau | +0,054 de p par 0,10 de bande | mesuré (pente 0,54) | gardée (famille a), mais **exclue** : la méta ne touche pas la bande (MD10) |
| **Niveau à outil, verbe nouveau** | un niveau qui exige un bonus | | | **changée** en « gagnable avec ce que tu as » : exclu de la méta |

Ce qu'il faut retenir :
- **Les deux leviers sûrs sont la patience et la place.** Ce sont les seuls que les bots mesurent. Ils donnent 65 % de l'effet du Dépôt (calcul).
- **Une même place vaut deux fois plus quand elle sauve la partie.** La Dépanneuse s'ouvre après qu'on a perdu un klaxon : +4,5. La + Place sauve la partie en cours : +8,1. La différence vient du moment, pas de la place.

---

## 4. Ce qu'il faudra mesurer avec les bots, et les garde-fous

### 4.1 Les mesures

L'outil est `genruns` (brique B10). Une fonction légère, l'anticipateur seul, rend 1 000 runs abordables en quelques minutes (faisabilité, §3).

| Ce qu'on mesure | Comment | Cible | Si c'est hors cible |
|---|---|---|---|
| **La base** | 1 000 runs de l'anticipateur, réserve du plan en borne haute | 55 à 65 % | régler la bande |
| **La règle d'une place** sur des niveaux de run (bande 0,70–0,80) | cloner le `LevelDef` avec une place de plus | échec × 0,40 à 0,50 | recaler la Dépanneuse et la + Place |
| **La Dépanneuse** | rejouer le niveau perdu avec une place de plus | +3 à +6 points | changer son poids ou son prix |
| **Le Sursis** | exact ; un test unitaire suffit | +8,7 et +4,8 à p = 0,703 | |
| **La + Place I, en borne haute** | une place ouverte dès le départ de la partie perdue | 10 points au plus | sinon, poids 3 (MD9) : à la borne mesurée (0,55), elle vaudrait +14, autant qu'un klaxon |
| **La part des niveaux où Travaux mord** | relire le par des niveaux livrés, pics et rues séparés | savoir où la marge permet de fermer une place | placer Travaux là où il mord (MD14) |
| **La reprise** | l'anticipateur repart de l'état de la frise (B10) | échec × 0,3 à 0,7 | changer le prix |
| **Chaque panneau seul**, à trois états du Dépôt | 200 runs par cas | 5 à 20 points ; chaque point d'affluence coûte au moins 4,5 points | renforcer, ou changer le poids (MD13, MD14) |
| **Les 32 combinaisons de panneaux** × 4 états du Dépôt | 200 runs par cellule | la diagonale du §2.5 entre 60 et 72 % | |
| **Le front** | pour chaque rang, l'affluence la plus haute à 62 % ou plus | jamais plus de 2 points gagnés par rang ; A9 entre 45 et 65 % avec le Dépôt complet | changer l'ordre ou les prix |
| **L'affluence 0 avec dotation** | Dépôt complet, meilleur équipement de 2 points | 72 % au plus | baisser la dotation de base |
| **L'économie** | 1 000 trajectoires de 80 runs, deux politiques (au front, à A0) | Dépôt complet en 35 à 55 runs au front ; jamais plus de 10 runs sans achat ; le front rapporte au moins 1,3 fois plus à la minute | régler les prix ou le multiplicateur |

**Ce que les bots ne mesurent pas** : Annuler, + Place, Sonde, Bourse. Les bots ne jouent aucun bonus (faisabilité, §3).
- On encadre leur effet entre deux bornes : 0 (le bonus ne sert pas) et « une place ouverte au départ ».
- La vraie valeur viendra des runs de Guillaume (MD20).
- C'est une raison de plus pour que la méta passe d'abord par la patience et la place (MD11).

### 4.2 Les garde-fous contre la banalisation

1. **La dotation** (2 + A). Sans elle, la base finit à 92,7 %. Avec, à 70 %.
2. **Pas de Klaxon au Dépôt.** Quatre klaxons au plus, kiosque compris. Le Sursis ne s'ajoute pas à la relique Deuxième souffle (MD16).
3. **Aucun rang au-dessus de 10 points** à la base. Le plus gros, le Sursis I, en vaut 8,7.
4. **La bande ne lit jamais le Dépôt.** Le générateur et le solveur ne savent pas qu'il existe.
5. **Pas de place pour toute la run** au kiosque, sauf pour le dernier quartier (MD15).
6. **Un panneau doit coûter plus que la charge qu'il ouvre** (MD13). Sinon, poser un panneau rendrait la run plus facile.
7. **Les interrupteurs.** On peut toujours jouer nu. La Tournée du jour se joue sans Dépôt (MD18).
8. **La mesure sur Guillaume.**
   - S'il gagne plus de 80 % de ses 10 dernières runs à son affluence, le bilan lui propose le panneau suivant.
   - S'il gagne plus de 80 % à l'affluence 0, avec la dotation, on baisse la dotation de base ou la bande.
   - S'il gagne moins de 50 %, l'écran du Dépôt lui montre l'affluence qui lui convient.

Un repère venu d'ailleurs : dans *Hades*, le mode Dieu ne rend pas les ennemis plus faibles. Il rend le héros un peu plus résistant à chaque mort, de 20 % à 80 % au plus, pour qu'il apprenne les ennemis au fil des runs [S2]. Une progression verticale peut aider à apprendre, si elle a un plafond.

---

## 5. Les règles d'économie

### MD1 — Une monnaie à part : les kilomètres
- **Description.** La méta a sa propre monnaie, les km, dépensée seulement au Dépôt. Les étoiles restent à la Boutique. Les tickets et les bonus restants ne se convertissent pas.
- **Raison.** Une monnaie, un usage. Convertir le reste de la run paierait la thésaurisation (plan, §4.3). *Rogue Legacy* fait payer l'or non dépensé à Charon pour entrer [S7] : chez nous, rien ne sort de la run.
- **Effet chiffré.** 100 km par run gagnée à l'affluence 0 ; 0 km venu des tickets.
- **Taille.** S.
- **Risque.** Une monnaie de plus à l'écran. On ne l'affiche qu'au bilan et au Dépôt.

### MD2 — Payer la distance, par quartier
- **Description.** Chaque niveau gagné paie 5, 10 ou 15 km selon son quartier. Le terminus ajoute 25 km.
- **Raison.** « Aller plus loin » paie, même dans une défaite. Abandonner tôt ne rapporte rien.
- **Effet chiffré.** Une défaite rapporte 32 km en moyenne, un tiers d'une victoire (calcul). Une défaite au 8ᵉ niveau en rapporte 60. Une défaite au 1ᵉʳ niveau, 0.
- **Taille.** S.
- **Risque.** Perdre au 1ᵉʳ niveau ne paie rien. Cela arrive dans 1 run sur 100 environ (calcul).

### MD3 — Le multiplicateur d'affluence
- **Description.** Le gain d'une run est multiplié par 1 + 0,1 × A.
- **Raison.** La difficulté choisie doit payer mieux que la facilité, comme les Cellules de Boss de *Dead Cells*, qui doublent puis triplent les cellules gagnées [S8].
- **Effet chiffré.** Au front, 7,5 km par minute ; à l'affluence 0, 4,5 (calcul).
- **Taille.** S.
- **Risque.** Trop faible pour attirer un joueur prudent. Le front reste rentable dès A3.

### MD4 — La prime de record
- **Description.** À la première victoire au-dessus de son record d'affluence, on gagne 50 km par point gagné, points sautés compris.
- **Raison.** Payer le progrès, pas la répétition. *Hades* redonne ses récompenses à chaque point de Chaleur, mais sauter plusieurs points d'un coup les fait perdre [S4]. Ici, sauter ne coûte rien.
- **Effet chiffré.** 450 km jusqu'à A9, soit 10 % du Dépôt.
- **Taille.** S.
- **Risque.** Une rentrée soudaine si l'on saute de A0 à A5. Elle ne paie que deux rangs.

### MD5 — Un Dépôt fini, à prix fixes
- **Description.** 11 rangs, 4 710 km en tout. Aucun achat répétable, aucune stat sans fin. Acheter un rang ne change pas le prix des autres.
- **Raison.** Pas d'inflation possible : les sources ne dépassent pas des puits qui n'existent plus [S14]. Pas de piège d'ordre d'achat : dans *Rogue Legacy*, chaque achat renchérit tous les autres de 10 pièces [S6].
- **Effet chiffré.** Complet vers la 39ᵉ run au front (calcul).
- **Taille.** S.
- **Risque.** Après la 39ᵉ run, plus de puissance à gagner. C'est voulu (MD17).

### MD6 — Un premier achat après la première run
- **Description.** Le premier rang coûte 30 km, le deuxième 60.
- **Raison.** La première séance doit laisser quelque chose. *Dead Cells* vend son premier rang de gourde 5 cellules [S10].
- **Effet chiffré.** Annuler I est acheté après la 1ʳᵉ run en médiane, après la 2ᵉ au pire sur dix joueurs (calcul).
- **Taille.** S.
- **Risque.** Aucun.

### MD7 — La dotation
- **Description.** Le car emporte 2 points d'équipement à l'affluence 0, plus 1 par point d'affluence. On choisit ce qu'on emporte avant chaque run.
- **Raison.** C'est le garde-fou qui tient deux sur trois pour un joueur qui ne pose aucun panneau. Le Grasp de *Hades II* limite de la même façon les cartes équipées [S17].
- **Effet chiffré.** Tournée de base plafonnée à 70 % au lieu de 92,7 % (calcul).
- **Taille.** M (un écran de choix, une jauge).
- **Risque.** Le joueur peut se sentir bridé. On affiche clairement « Charge du car : 4 / 6 » et ce qu'un panneau de plus permettrait d'emporter.

### MD8 — Le poids suit l'effet
- **Description.** Un point de charge pour environ 4 à 5 points de run. Poids 0 pour ce qui informe sans sauver (Sonde, Choix élargi).
- **Raison.** La dotation n'a de sens que si les poids sont justes.
- **Effet chiffré.** Poids 1 : Dépanneuse (+4,5), Reprise (+3,7). Poids 2 : Sursis I (+8,7), + Place (+8,1).
- **Taille.** S.
- **Risque.** Des effets estimés donnent des poids faux. On les recale après la mesure (§4.1).

### MD9 — Aucun rang au-dessus de 10 points, et le Sursis au lieu du Klaxon
- **Description.** Aucun rang ne vaut plus de 10 points à la base. Le Dépôt ne vend pas de klaxon. Il vend le Sursis, en deux rangs.
- **Raison.** Un klaxon permanent vaut +14,2 ; cinq klaxons portent la base à 84,5 % (calcul). Le Sursis vise le moment où les runs meurent : 36 % des défaites tombent aux niveaux 7 et 8.
- **Effet chiffré.** Sursis I +8,7, puis Sursis II +4,8. Le front ne monte jamais de plus de 2 points par rang.
- **Taille.** S.
- **Risque.** Le Sursis est moins lisible qu'un klaxon. L'icône : un klaxon barré au-dessus du 3ᵉ quartier. Autre risque : la + Place I, estimée à +8,1, pourrait valoir +14 à la borne mesurée. Si la mesure le confirme, elle passe au poids 3.

### MD10 — La méta passe par la marge, jamais par la bande
- **Description.** Le Dépôt ne vend que des ressources de la famille (b) : patience, places, charges, informations. Il ne change ni la bande `look`, ni les paramètres du générateur.
- **Raison.** La preuve « gagnable sans rien » reste gratuite (faisabilité, §2). La mesure des bots reste propre.
- **Effet chiffré.** 0 changement dans `gen.rs`, `solver.rs` et `logic.rs`.
- **Taille.** S (c'est une règle).
- **Risque.** Il exclut des idées séduisantes, comme une rue toujours fluide.

### MD11 — Mesurable d'abord
- **Description.** Au moins 60 % de l'effet du Dépôt passe par des leviers que les bots mesurent : la patience (le Sursis) et la place (la Dépanneuse).
- **Raison.** Les bots ne jouent aucun bonus. Une méta faite d'Annuler et de Sondes ne se calibre que sur le joueur, lentement.
- **Effet chiffré.** 65 % dans le Dépôt proposé (calcul).
- **Taille.** S.
- **Risque.** Moins de variété au Dépôt.

### MD12 — Une rampe courte
- **Description.** La Tournée nue est réglée à 60 % pour Guillaume. Les trois premiers rangs la portent à 2/3.
- **Raison.** Le progrès se sent tout de suite. L'écart avec Q2 ne dure que trois runs et ne se voit pas : 22 points d'écart type sur 5 runs.
- **Effet chiffré.** 60,0 % → 66,5 % pour 200 km, vers la 3ᵉ run (calcul).
- **Taille.** S.
- **Risque.** Si la base est mal réglée, la rampe part de trop bas. L'étape 1 mesure son taux réel.

### MD13 — Un point d'affluence coûte plus que la charge qu'il ouvre
- **Description.** Chaque point d'affluence doit retirer au moins 4,5 points de run, soit ce que vaut un point de charge.
- **Raison.** Sinon, poser un panneau rendrait la run plus facile.
- **Effet chiffré.** Le défaut existe avec mes estimations : à partir de 7 rangs, A2 donne 72,8 % contre 70,0 % à A0. Kiosque cher (−2,2) et Correspondances (−3,7) sont trop doux.
- **Taille.** S (un réglage).
- **Risque.** Durcir ces deux panneaux les rend moins tentants. On peut aussi les passer à un demi-point.

### MD14 — Le poids d'un panneau suit son effet mesuré
- **Description.** On pèse chaque panneau par son effet mesuré. Travaux ne ferme une place que sur trois niveaux : de préférence une rue par quartier (2, 5 et 7), sinon les pics et l'heure de pointe. Patience courte passe à 3 points.
- **Raison.** Le plan vise 5 à 20 points par panneau. Travaux tel qu'écrit en retire 35 ; Patience courte en retire 19 pour 2 points.
- **Effet chiffré.** Travaux réduit : −20,2 sur les rues, −20,7 sur les pics. Le front monte alors jusqu'à A7, et A9 devient jouable à 57 % (calcul). Avec Travaux tel qu'écrit, le front s'arrête à A6.
- **Taille.** S à M (les 32 combinaisons à simuler).
- **Risque.** Les mesures de Travaux viennent du Difficile de la v0.3.1, à 0,53. À refaire sur les bandes de run. Aux pics, la marge manque souvent : la morsure y serait plus rare que dans le modèle.

### MD15 — Pas de place pour toute la run au kiosque
- **Description.** La place ouverte pour toute la run sort du kiosque. On garde une place pour le dernier quartier seulement.
- **Raison.** Elle casse le plafond que le plan se fixe (75 %).
- **Effet chiffré.** Pour toute la run : 93,3 %. Achetée au premier kiosque : 82,4 %. Pour le dernier quartier : 69,1 % (calcul).
- **Taille.** S.
- **Risque.** Le kiosque perd son article le plus désirable. La relique Place de dépannage, limitée à un quartier, le remplace.

### MD16 — Pas de cumul de pardons
- **Description.** Quatre klaxons au plus, kiosque compris. Le Sursis ne s'additionne pas avec la relique Deuxième souffle : si l'on a le Sursis, cette relique quitte le sac.
- **Raison.** Le Sursis II plus le Deuxième souffle approchent cinq klaxons.
- **Effet chiffré.** Cinq klaxons : 84,5 % à la base (calcul). On reste sous 75 % à l'affluence 0.
- **Taille.** S.
- **Risque.** Une relique de moins dans le sac.

### MD17 — Le compteur kilométrique, puits final sans boutique
- **Description.** Une fois le Dépôt complet, les km continuent de s'afficher sur un compteur. Des paliers (1 000, 5 000, 10 000 km) ouvrent des prouesses, donc des cosmétiques, par le système existant (`Feat`).
- **Raison.** Pas de deuxième boutique de cosmétiques, pas de stat sans fin. La monnaie devient un score.
- **Effet chiffré.** Environ 5 500 km sur le compteur à la 80ᵉ run (calcul). Aucun effet sur la réussite.
- **Taille.** S.
- **Risque.** Un compteur qui ne sert plus à rien peut lasser. Il garde son sens comme record de distance.

### MD18 — Les interrupteurs, et la Tournée du jour sans Dépôt
- **Description.** Chaque rang se coupe gratuitement avant une run ; le choix est gardé. La Tournée du jour se joue sans Dépôt.
- **Raison.** On peut toujours rejouer nu. Dans la Tournée du jour, tout le monde joue la même chose. *Vampire Survivors* permet de rembourser ses améliorations, et de couper celles qui sont au maximum [S5].
- **Effet chiffré.** La Tournée du jour reste à la réussite nue du jour, quelle que soit l'ancienneté du joueur.
- **Taille.** S à M.
- **Risque.** Un peu de gestion avant chaque run. Le choix est gardé d'une run à l'autre.

### MD19 — Le front affiché, jamais imposé
- **Description.** Le Dépôt affiche l'affluence où Guillaume gagne environ deux runs sur trois. Après 3 victoires sur ses 4 dernières runs à la même affluence, le bilan propose le panneau suivant. Il ne l'impose jamais.
- **Raison.** La cible de deux sur trois vit au front ; il faut le montrer.
- **Effet chiffré.** Au front, la run reste entre 62 et 69 % pour le bot, 65 et 74 % pour l'humain, à chaque rang (calcul).
- **Taille.** S.
- **Risque.** Une proposition répétée agace. Une fois par affluence, au plus.

### MD20 — Une télémétrie locale, et un recalage
- **Description.** Chaque run note dans l'écran de debug : affluence, charge, rangs emportés, bonus utilisés, issue, niveaux franchis, durée.
- **Raison.** Quatre effets sur onze sont des estimations. Seules les runs de Guillaume les fixeront. Comparer les gains et les dépenses de chaque monnaie dans le temps, c'est la base du métier [S13] [S14].
- **Effet chiffré.** Après 20 runs, on recale les estimations des sauvetages, puis les poids et les prix.
- **Taille.** S.
- **Risque.** Aucun pour le joueur : l'écran est caché.

---

## 6. La comparaison avec Gemini

### 6.1 Ce qui est juste

J'ai refait ses calculs avec mon script. **Tous ses chiffres binomiaux sont exacts** :
- les sept valeurs citées : 67,8 %, 83,9 %, 93,1 %, 48,1 %, +19,0, 92,7 %, −24,2 ;
- les vingt cases de son tableau « méta × affluence », dans son modèle ;
- les sept cases de son tableau run par run ;
- ses revenus en Jetons : je retrouve 100 avant la 5ᵉ run et 217 avant la 10ᵉ, pour ses « ~101 » et « ~217 » ;
- 12 niveaux à 3 points demandent bien p ≈ 0,86 (0,855) ;
- ses sources sur *Hades* (30, 500 et 1 000 Ténèbres pour le Défi de la mort [S1]) et *Rogue Legacy* (+10 pièces par achat [S6]) se vérifient.

Nous arrivons à la même forme : une rampe courte, puis l'affluence. Et nous partageons beaucoup de règles : une monnaie à part, rien de converti, la défaite qui paie, un multiplicateur d'affluence, des primes de record versées même pour les paliers sautés, des prix fixes, des interrupteurs, une Tournée du jour standard, une sauvegarde à part, une télémétrie. Ces idées sont bonnes ; je les reprends.

### 6.2 Où il se trompe

| Ce que dit Gemini | Ce que je trouve | Pourquoi |
|---|---|---|
| La Place de secours, une fois par run, vaut **+5,3 à +7,9 points** | **+3,7 à +4,7** (calcul) | Il ajoute +0,22 au niveau. Ce +0,22 a été mesuré sur un niveau à 0,59. La mesure dit autre chose : une place de plus divise l'échec par deux environ. Sur un niveau à 0,80, cela donne +0,11, pas +0,22. |
| Travaux retire **0,05** par niveau (−15 points) | **−31 points** à p = 0,80, dans la lecture la plus douce (calcul) | La mesure d'une place fermée après coup : 0,53 → 0,21 (faisabilité, §2), soit −0,32 par niveau, six fois 0,05. Même lue au plus doux, elle fait perdre 0,14 à un niveau à 0,80. |
| Ses panneaux sont « en cohérence avec le plan (5 à 20 points) » | Correspondances : −4,9. Patience courte : −24,2. | Deux panneaux sur cinq sortent de la fourchette, d'après ses propres chiffres. |
| Le verrou des paliers « plafonne la réussite en A0 à **67,8 %** tant que le joueur n'affronte pas l'Affluence » (M4-6) | 82,0 %, puis **97,8 %** | La phrase est vraie, mais le garde-fou ne tient que jusqu'à la première victoire à l'affluence 2. Le verrou bloque l'**achat**, pas l'**usage** : ensuite, on revient à A0 avec le Palier II. Sa propre colonne « retour A0 » le montre. Seuls ses interrupteurs, laissés au choix du joueur, ramènent la base à 2/3. |
| Une défaite dure **~11 minutes** ; une run moyenne, 15,5 | Une défaite : 16 à 18 minutes. Une run moyenne : 19 à 21 (calcul) | Une défaite contient 4,2 parties gagnées **et 3 parties perdues**. Il n'a compté que les premières. À son propre rythme (18 minutes pour 8 niveaux), ses durées totales sont 20 à 35 % trop courtes : 3 à 3,5 heures pour le Palier I, 21 à 23 heures pour l'arbre complet. |
| Vampire Survivors : « +10 % par rang total possédé », et un piège d'ordre d'achat | Prix = prix de base × (1 + rangs déjà pris) + ⌊20 × 1,1^(rangs pris en tout)⌋ ; depuis la v0.7.2, l'ordre d'achat ne compte plus [S5] | Ce sont les frais, partis de 20 pièces, qui montent de 10 % par achat, pas le prix. Et le piège qu'il veut éviter a disparu du jeu. |
| Les arrondis de son tableau des Jetons | 43,5 → 44, mais 52,5 → 52, 61,5 → 61 et 70,5 → 70 | Deux règles d'arrondi dans un même tableau. Sans gravité. |
| La puissance de sa méta | Plus des quatre cinquièmes de son Δp (0,131 sur 0,160) viennent d'effets que les bots ne mesurent pas : de +0,006 à +0,015 par rang | Seuls le Klaxon (exact), la Place de secours (mesurée) et le ticket de reprise (mesurable) sont calibrables. Le reste est une estimation, sans le dire assez. |
| Le modèle « p_eff = p₀ + Δp méta + Δp affluence » | Les effets ne s'additionnent pas en p. Avec le Dépôt complet, p_eff = 0,895 | Une place, un Annuler ou un panneau agissent sur le taux d'échec, pas sur p. L'addition surestime les gains quand p est haut. |
| Ses sources | Ce sont des liens de redirection d'un moteur de recherche. On ne peut pas les vérifier. | La forge de *Dead Cells* « à 500, 3 000 et 10 000 cellules » ne figure pas dans les pages que j'ai ouvertes. Elles donnent la gourde à 5, 50, 150 et 300 cellules [S10]. |

### 6.3 Où nous divergeons de choix

| | Gemini | Ce document |
|---|---|---|
| **Garde-fou de la base** | des paliers verrouillés par une victoire à A2, puis à A5 | la dotation, qui limite l'usage : la base plafonne à 70 % |
| **La patience** | un Klaxon permanent (+16 à +19 points en un rang) | pas de Klaxon ; le Sursis, en deux rangs (+8,7 puis +4,8) |
| **La taille du Dépôt** | 18 rangs (2 650 Jetons), puis 6 variantes et des cosmétiques | 11 rangs (4 710 km), puis le compteur kilométrique |
| **La durée** | arbre complet vers la 65ᵉ run, ~17 heures | Dépôt complet vers la 39ᵉ run, ~11 h 30 |
| **La base** | 48 % au départ, 2/3 vers la 10ᵉ run | 60 % au départ, 2/3 vers la 3ᵉ run |
| **Les effets** | des Δp additifs, choisis à la main | des mécanismes simulés (patience, place, sauvetages), réglés sur la cible du plan |
| **Les panneaux** | gardés tels quels | Travaux réduit, Patience courte à 3 points, deux petits panneaux à renforcer |

---

## 7. Les sources

### 7.1 Les pages ouvertes et lues

- [S1] Hades Wiki (Fextralife), *Mirror of the Night* : coût de chaque talent ; le Défi de la mort à 30, 500 et 1 000 Ténèbres ; un talent et son alternative ne s'utilisent pas ensemble. https://hades.wiki.fextralife.com/Mirror+of+the+Night
- [S2] Inverse, entretien sur le mode Dieu de *Hades* : 20 % de résistance au départ, +2 % par mort, 80 % au plus ; Greg Kasavin explique qu'on rend le héros plus solide plutôt que les ennemis plus faibles. https://inverse.com/gaming/hades-god-mode-interview
- [S3] Steam, succès mondiaux de *Hades* : 81,7 % des joueurs sortent du Tartare, 58,7 % de l'Élysée, 46,6 % réussissent une évasion, 23,3 % finissent l'histoire. https://steamcommunity.com/stats/1145360/achievements
- [S4] RPG Site, le Pacte de châtiment de *Hades* : chaque point de Chaleur redonne les récompenses ; monter de plusieurs points d'un coup fait perdre celles des points sautés. https://rpgsite.net/feature/10287-hades-pact-of-punishment-heat-modifiers-and-how-to-maximize-your-rewards
- [S5] Vampire Survivors Wiki, *PowerUps* : formule du prix ; frais additifs depuis la v0.7.2 ; remboursement ; désactivation au maximum. https://vampire.survivors.wiki/w/PowerUps
- [S6] Rogue Legacy Wiki (wiki.gg), *Manor* : chaque achat renchérit tous les autres de 10 pièces d'or. https://roguelegacy.wiki.gg/wiki/Manor
- [S7] Wikipédia (en), *Rogue Legacy* : l'or dépensé au manoir améliore les héritiers ; l'or non dépensé est payé à Charon. https://en.wikipedia.org/wiki/Rogue_Legacy
- [S8] Dead Cells Wiki (wiki.gg), *Boss Stem Cells* : cinq niveaux, chacun gagné en battant le boss final au niveau d'avant ; moins de soins, plus de cellules gagnées. https://deadcells.wiki.gg/wiki/Boss_Stem_Cells
- [S9] Dead Cells Wiki (wiki.gg), *Cells* : les cellules se perdent à la mort ; on les dépense chez le Collecteur. https://deadcells.wiki.gg/wiki/Cells
- [S10] Dead Cells Wiki (wiki.gg), *Runes and upgrades* : la gourde à 5, 50, 150 et 300 cellules. https://deadcells.wiki.gg/wiki/Runes_and_upgrades
- [S11] Slay the Spire Wiki (wiki.gg), *Ascension* : 20 niveaux cumulatifs, chacun ouvert par une victoire au niveau d'avant (par exemple, une place de potion de moins au niveau 11). https://slaythespire.wiki.gg/wiki/Ascension
- [S12] Simon Ludgate, *The F-Words of MMOs: Faucets*, Game Developer, 2011 : sources et puits ; c'est le temps du joueur qui limite les sources. https://gamedeveloper.com/design/the-f-words-of-mmos-faucets
- [S13] Unity, *Designing a balanced in-game economy* (partie 3) : sources et puits placés sur le temps de jeu ; une première expérience généreuse. Le guide vise la monétisation ; ses vies et ses minuteries ne s'appliquent pas ici. https://unity.com/how-to/design-balanced-in-game-economy-guide-part-3
- [S14] DEV Community, *How to design a game economy* : l'inflation naît quand les sources dépassent les puits ; les « progression gates » sont des puits durs ; la simulation repère les problèmes avant la sortie. https://dev.to/hiroshi_takamura_c851fe71/how-to-design-a-game-economy-sources-sinks-loops-and-balance-j05
- [S15] Bugnet, *How to design a roguelite meta progression* : la méta doit enrichir le défi, sans laisser gagner sans adresse. https://bugnet.io/blog/how-to-design-a-roguelite-meta-progression
- [S16] GameBrief, glossaire, *Meta-progression* : le calibrage est le problème central. https://www.gamebrief.net/glossary/meta-progression
- [S17] Siliconera, *How to increase Grasp in Hades 2* : le nombre de cartes d'Arcanes équipées dépend du niveau de Grasp. https://www.siliconera.com/how-to-increase-grasp-in-hades-2/

Le chiffre de [S3] rappelle une chose simple : dans un roguelite réputé accessible, moins d'un joueur sur deux réussit une première évasion. Une méta sans grind compte plus que sa longueur.

### 7.2 Les sources internes

- `plan.md` : §1, §3, §4.3, §5, §7 (réserve, kiosque, panneaux, cibles des étapes).
- `faisabilite.md` : §2 (une place de plus ou de moins, bande imposée), §3 (simulation de runs, coût des bots).
- `meta/gemini/m4_economie_courbe.md` : l'étude comparée au §6.

### 7.3 Les pages cherchées mais pas citées

Elles n'ont pas pu être ouvertes (refus, page absente ou texte tronqué) : les wikis Fandom de *Hades* et de *Slay the Spire*, la transcription de la vidéo *Roguelikes, Persistency and Progression* de Game Maker's Toolkit, un entretien de Supergiant chez Tom's Guide, un guide Maxroll sur les Arcanes de *Hades II*. Je n'en tire aucun chiffre.

---

## Annexe : la méthode des calculs

Les scripts Python étaient jetables, dans un dossier temporaire hors du dépôt. Voici de quoi les refaire.

1. **La formule fermée** du §2.1, vérifiée contre la queue binomiale et contre la récurrence du §2.2, à 10⁻¹² près, pour p de 0,70 à 0,90 et 0 à 4 défaites permises.
2. **Le modèle complet** est une propagation exacte des probabilités sur un état : niveau, défaites restantes, charges (Annuler, + Place, Dépanneuse, reprise), Dépanneuse active, reprise active, 2ᵉ essai ou non, Sursis disponible.
   - Une partie perdue est d'abord rattrapée par un Annuler (probabilité 0,15), puis par une + Place (0,40).
   - La Dépanneuse se pose après le premier bouchon d'un niveau, pour les essais suivants : l'échec est multiplié par 0,45.
   - Le ticket de reprise sert quand il ne reste plus de défaite permise : l'échec de cette partie est multiplié par 0,5.
   - Le Sursis annule la première défaite qui tombe à partir du niveau 7 (rang I) ou 4 (rang II). Commencé au niveau 1, il redonne exactement un klaxon : c'est la vérification.
   - La Sonde, la Bourse et le Choix élargi multiplient l'échec par 0,99, 0,98 et 0,99 [estimation].
3. **Les panneaux** : Travaux multiplie l'échec par 1,68 sur les niveaux touchés ; Embouteillage retire 0,054 aux niveaux 1, 2, 4, 5 et 7 ; Patience courte retire un klaxon ; Kiosque cher multiplie l'échec par 1,03 ; Correspondances retire 0,015 partout.
4. **La dotation** : pour chaque état du Dépôt et chacun des 32 jeux de panneaux, on cherche le sous-ensemble de rangs de poids au plus 2 + A qui maximise la réussite.
5. **Le front** : l'affluence la plus haute dont la meilleure réussite reste à 0,62 ou plus.
6. **Les trajectoires** : 4 000 joueurs, 80 runs chacun. À chaque run, on tire la victoire, ou le niveau de la défaite, selon la distribution exacte du modèle. On crédite les km, la prime de record, puis on achète dans l'ordre du §2.7 dès qu'on peut. On relève la médiane aux runs 1, 5, 10, 20, 40 et 80.
7. **Les durées** : espérance du nombre de parties gagnées et perdues, selon l'issue, multipliée par les temps du §2.9.
8. **Gemini** : ses formules refaites telles quelles (Δp additifs, Jetons à 2 par niveau, 3 par quartier, 8 à l'heure de pointe), pour vérifier son arithmétique avant de discuter ses entrées.

Limites :
- les essais sont supposés indépendants pour le bot ;
- les cartes et le kiosque sont repliés dans p ;
- les effets de Correspondances et de Kiosque cher sont estimés ;
- la règle d'une place vient de deux mesures de la v0.3.1, en Difficile et en Expert, sur des niveaux à 0,59 et 0,34, pas aux bandes de run.
