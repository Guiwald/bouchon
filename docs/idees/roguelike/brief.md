# Étude : une direction « roguelike » pour *Bouchon !*

Ce brief est donné tel quel à chaque chercheur. Il décrit le jeu tel qu'il est (v0.3.1), ses contraintes, et la question posée. Ce n'est pas une commande de code : on prépare une **version future**.

## Le jeu aujourd'hui

*Bouchon !* est un puzzle original du genre « car jam + embarquement de foule ». Il est écrit en Rust (macroquad) et se joue sur Android et dans le navigateur. L'écran est en portrait, avec un dessin vectoriel « jouet » (formes arrondies, ombres douces) et des sons synthétisés. Le jeu ne reprend ni le nom ni les visuels d'un jeu existant.

### Règles

- **Parking.** Un parking en grille, jusqu'à 7×9 cases. Chaque véhicule porte une flèche fixe.
  - Toucher un véhicule le fait sortir dans le sens de sa flèche si la voie est libre jusqu'au bord. Sinon, il avance, cogne et revient, sans pénalité.
  - Il y a trois véhicules : la voiture (1 case, 4 places), la camionnette (2 cases, 6 places) et le bus (3 cases, 10 places).
- **Places d'attente.** Un véhicule sorti va sur une place d'attente libre. Il y en a 5 ouvertes et 2 cadenassées (4 ouvertes en Expert). Sans place libre, le coup est refusé.
- **Foule.**
  - Une foule colorée attend en file. La personne de tête monte dans le plus ancien véhicule garé de sa couleur.
  - Un véhicule plein part et libère sa place.
  - La file est entièrement visible : c'est un jeu à **information parfaite et déterministe**.
- **Défaite.** On perd dans trois cas :
  - toutes les places sont prises et personne ne peut monter ;
  - il ne reste aucun coup possible ;
  - un véhicule ne pourra plus jamais se remplir (« siège perdu »).

  La défaite est expliquée : la cause s'éclaire sur le plateau, et une frise montre jusqu'où la partie restait gagnable. « Reprendre là » y ramène.
- **Garages.** Une case fixe qui sort une voiture de plus chaque fois que sa sortie se libère. On voit la couleur de la suivante et le nombre restant.
- **Chapitre 2.** Deux mécaniques s'y ajoutent :
  - **Groupes de voyageurs.** Une couleur voyage par 2 ou 3. Un groupe monte d'un bloc dans un véhicule qui a assez de sièges libres.
  - **Barrières de couleur.** Une barrière coupe une voie jusqu'à ce que k véhicules de sa couleur soient partis pleins.
- **Bonus.** Il y en a trois :
  - *Annuler* le dernier coup ;
  - *+ Place* ouvre une place cadenassée ;
  - *Aimant* fait monter les passagers d'une couleur dans les véhicules déjà garés.

  Ils sont débloqués un à un au fil des victoires (après 3, 7 et 12 victoires) et présentés par une carte. Ensuite, chaque victoire en rapporte un (réserve de 5 au plus par bonus).
- **Étoiles.**
  - ★ : niveau gagné.
  - ★★ : sans + Place ni Aimant.
  - ★★★ : en plus, sans Annuler et sans jamais occuper plus de places que le « par ». Le par est le minimum calculé par le solveur.

  Les étoiles se dépensent dans une **boutique** : cosmétiques (motifs de voitures, thèmes de parking, chapeaux de la foule, effets de victoire) ou bonus (6 étoiles l'un). Le mode Expert s'ouvre à 45 étoiles.
- **Modes.**
  - Quatre difficultés (Facile, Normal, Difficile, Expert), chacune avec une campagne de 60 niveaux en deux chapitres, à la courbe en dents de scie : un pic tous les 5 niveaux, une respiration après.
  - Un **mode infini** procédural par difficulté : niveaux générés à la volée, de plus en plus durs, avec un record.
- **Confort.** Il comprend :
  - l'aperçu du trajet au doigt ;
  - un indice gradué après quelques échecs ;
  - des coups de klaxon en cascade quand plusieurs véhicules partent d'affilée ;
  - des vibrations ;
  - six langues.

### Technique

- **Générateur.** Les niveaux sont **générés** par construction à rebours avec un plan témoin. Ils sont ensuite **prouvés résolubles** par un solveur exact (recherche en profondeur avec mémoire des impasses), avec les seules places ouvertes et **sans bonus**.
  - Le générateur tourne à la volée : 63 ms au pire en mode infini, sur ordinateur.
  - Il accepte des paramètres : taille, nombre de couleurs, mélange de la file, garages, groupes, barrières, places ouvertes…
- **Mesure de la difficulté.** Des **joueurs simulés** (hasard, glouton, anticipateur à 2 coups) mesurent la difficulté. Chaque campagne vise une bande de taux de victoire de l'anticipateur : environ 0,85 en Normal, 0,60 en Difficile et 0,43 en Expert sur les niveaux ordinaires.
- **Contraintes du modèle.**
  - Toute mécanique nouvelle doit entrer dans le modèle du solveur : état compact (128 cases au plus, 120 véhicules, 8 places), coups déterministes.
  - Une règle qui change ce que le joueur peut faire (pouvoir, malus, place en plus) doit être jouée par le solveur, ou la garantie doit être redéfinie.
- **Sauvegarde.** Elle est locale (nanoserde, champs ajoutés avec des valeurs par défaut).
- **Modèle économique.** Il n'y en a pas : pas de monétisation, pas de pub, pas de compte. C'est un jeu personnel.

### Ce qu'en dit le joueur

Le joueur est le propriétaire du jeu, un adulte qui joue aux puzzles.

- La v0.1 était trop facile ; les versions suivantes ont durci Normal, Difficile, puis ajouté l'Expert.
- Il n'a **jamais utilisé un bonus** : il n'en a jamais eu besoin.
- Il veut que les étoiles servent à quelque chose (c'est fait : boutique, bonus, seuils).

## La question

Le joueur demande d'étudier une **direction « roguelike »** pour le gameplay d'une version future :

- Qu'est-ce que cela voudrait dire pour *ce* jeu ?
- Comment y aller ?
- Quel plan permettrait de le construire par étapes ?

Il ajoute : **« et si possible aussi, instructif »**. Cela se lit de deux façons. Couvre les deux.

1. **Le livrable doit être instructif.** Explique les principes du design roguelike (vocabulaire, pourquoi ça marche, exemples) pour que le lecteur apprenne en lisant, pas seulement qu'il reçoive une liste.
2. **Le jeu pourrait être instructif.** Une run pourrait-elle apprendre quelque chose au joueur ? Cela peut être :
   - un raisonnement transférable : planifier, gérer un tampon borné, ordonnancer, anticiper un goulot ;
   - une connaissance réelle : logistique, files d'attente, circulation ;
   - ou au moins le jeu lui-même, mieux qu'aujourd'hui.

   Ce n'est qu'un axe à explorer, sans en faire un jeu éducatif lourd.

## Ce qu'on attend de toi

**D'abord une recherche approfondie en ligne.** Sources possibles :

- les analyses de game design : articles, postmortems, conférences GDC, blogs de designers, Game Developer, Deconstructor of Fun, Naavik, Rock Paper Shotgun, vidéos de Game Maker's Toolkit ;
- l'histoire et les définitions du genre (roguelike, roguelite, l'« interprétation de Berlin ») ;
- et surtout les **puzzles et jeux déterministes qui ont adopté une structure de run**.

Cherche ce qui fait qu'une run est rejouable et profonde, et ce qui la rend frustrante ou creuse. Pour l'axe instructif, cherche aussi ce que disent la recherche et les designers sur l'apprentissage par le jeu (« serious games », transfert, boucles d'apprentissage).

**Ensuite, propose 15 à 25 idées concrètes**, intégrables à *ce* jeu, dans ces familles :

1. **La structure d'une run** : longueur, carte ou suite de niveaux, routes, embranchements, boss, fin.
2. **La progression dans la run** : choix entre niveaux (draft de reliques, de règles, de véhicules), économie de run, boutique de run, synergies.
3. **L'échec et le risque** : ce qui se passe quand on perd un niveau (fin de run, points de vie, patience, pénalité), le risque choisi contre la récompense, le rôle d'Annuler et des bonus.
4. **La variété** : modificateurs de niveau, malédictions, événements, défis, graine partagée, défi du jour.
5. **La méta-progression** : ce qui reste d'une run à l'autre, les déblocages, les paliers de difficulté choisis par le joueur, et la coexistence avec la campagne, les étoiles et la boutique existantes.
6. **L'axe instructif** (voir plus haut).

Pour chaque idée, donne :

- un nom court et une description en 2 à 4 phrases ;
- **pourquoi c'est intéressant**, avec la source ou le principe de design qui le soutient (lien si tu en as un) ;
- comment elle s'insère dans les règles actuelles, et son effet sur le solveur et le générateur (simple, moyen ou difficile à modéliser ; garantie de résolubilité conservée ou redéfinie) ;
- un coût d'implémentation estimé (S, M, L) ;
- un risque (lisibilité, frustration, injustice, hasard, durée de session sur mobile).

**Enfin, propose une direction d'ensemble** : un ou deux **concepts de run** complets, qui assemblent tes meilleures idées. Décris ce qu'on fait, minute par minute, dans une run de 15 à 25 minutes sur téléphone.

**Les tensions à traiter explicitement :**

- **Le hasard.** Le puzzle est déterministe et à information parfaite. Où mettre la variance d'une run : entre les niveaux (choix, routes, tirages) ou dans les niveaux (file cachée, tirages en cours de partie) ? Que perd-on dans chaque cas ?
- **La garantie de résolubilité.** Aujourd'hui, chaque niveau est prouvé gagnable sans bonus. Avec des reliques et des malédictions, que garantit-on ? Par exemple : « gagnable avec ce que tu as en poche », ou « gagnable sans rien, les reliques donnent seulement de la marge ».
- **La difficulté.** Le joueur trouve le jeu trop facile et ne se sert pas des bonus. Est-ce que des ressources rares, qui comptent pour toute la run, changent cela ?
- **La coexistence.** Le mode infini est la base naturelle. Il faut aussi prévoir comment la run cohabite avec la campagne, les étoiles, la boutique et la sauvegarde.

## Règles

- **Originalité.** S'inspirer de principes et de mécaniques génériques, oui. Ne recréer ni la carte, ni les cartes, ni les reliques, ni les noms, ni le look d'un jeu précis. Cite les jeux comme exemples de principes, pas comme modèles à copier.
- **Rien qui repose sur la monétisation**, la publicité, les vies limitées par le temps ou l'attente forcée.
- **La profondeur plutôt que la complication.** Le jeu se joue en portrait sur un téléphone, souvent par sessions courtes.
- **Ce qui est déjà prévu pour plus tard**, à reprendre ou à intégrer si c'est utile :
  - **le banc** : une place où asseoir la personne de tête, ce qui fait de la file un choix ;
  - **le défi du jour** : graine tirée de la date ;
  - **la série « Service de 5 »** : cinq niveaux avec une réserve de bonus fixe ;
  - **les niveaux à outils** : niveaux qu'on ne gagne pas sans un bonus précis ;
  - **la marche arrière** : renvoyer au parking un véhicule garé vide.

Écris en **français**, en Markdown, sans préambule. Mets les sources en liens.
