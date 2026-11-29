# Brainstorming : idées de game design pour *Bouchon !*

Ce brief est donné tel quel à chaque chercheur. Il décrit le jeu, ses contraintes et ce qu'on attend.

## Le jeu

*Bouchon !* est un puzzle original du genre « car jam + embarquement de foule », en Rust (macroquad),
jouable sur Android et dans le navigateur. Portrait, dessin vectoriel « jouet » (formes arrondies,
ombres douces), aucun visuel ni nom repris d'un jeu existant.

Règles actuelles :

- Un parking en grille (jusqu'à 7×9 cases). Chaque véhicule porte une flèche fixe. Toucher un
  véhicule le fait sortir dans le sens de sa flèche si le chemin est libre jusqu'au bord ; sinon il
  avance, cogne et revient.
- Un véhicule sorti rejoint une **place d'attente** libre : 5 ouvertes, 2 cadenassées. Sans place
  libre, le coup est refusé.
- Une **foule** en file attend en haut. La personne de tête monte dans le plus ancien véhicule garé de
  sa couleur. Un véhicule plein part et libère sa place.
- On perd quand toutes les places sont prises et qu'aucun véhicule garé n'a la couleur de tête.
- Véhicules : voiture (1 case, 4 places), camionnette (2 cases, 6), bus (3 cases, 10).
- **Garages** : une case fixe qui sort une voiture de plus chaque fois que sa sortie se libère (on
  voit la couleur de la suivante et le nombre restant).
- **Bonus** : Annuler (dernier coup), + Place (ouvre une place cadenassée), Aimant (fait monter les
  personnes d'une couleur). Ils sont aujourd'hui donnés d'un coup au départ (3/2/2), +1 par victoire.
- Formes sur les voitures et les personnes pour les daltoniens ; 6 langues.
- Trois difficultés (Facile, Normal, Difficile), chacune avec une campagne de 40 niveaux et un mode
  infini. Courbe en dents de scie : un pic tous les 5 niveaux, une respiration après.

Technique :

- Les niveaux sont **générés** (construction à rebours + plan témoin), puis **prouvés résolubles** par
  un solveur exact (recherche en profondeur avec mémoire des impasses) et mesurés par des joueurs
  simulés (hasard, glouton, anticipateur à 2 coups). Toute nouvelle mécanique doit pouvoir entrer
  dans ce modèle : état compact (128 cases au plus, 120 véhicules, 8 places), coups déterministes.
- Pas de monétisation, pas de pub, pas de compte : c'est un jeu personnel.

## Retours du joueur (le propriétaire du jeu, adulte, joueur de puzzles)

- La v0.1 était trop facile : il a fini la campagne Difficile sans difficulté, et n'a **jamais utilisé
  un seul bonus**. La v0.2 durcit nettement Normal et Difficile.
- Il veut que les bonus arrivent **progressivement**, gagnés au fil des victoires, chacun **présenté**
  (ce qu'il fait) quand il apparaît.
- Il veut ensuite : de **nouvelles mécaniques**, des **finitions** (juice, confort) et un **mode
  Expert** encore plus dur.

## Ce qu'on attend de toi

Fais d'abord une **recherche approfondie en ligne** : analyses de game design (articles, postmortems,
conférences GDC, blogs de designers de puzzles, Deconstructor of Fun, Game Developer, Naavik, avis de
joueurs du genre et de genres voisins : Rush Hour, Sokoban, tri de couleurs, match-3, puzzles de
parking, de trains, de flux). Cherche ce qui rend ces jeux profonds et durables, pas seulement
addictifs.

Puis propose **15 à 25 idées concrètes**, intégrables à *ce* jeu, dans ces familles :

1. **Mécaniques nouvelles** (sur le parking, la file, les places ou les véhicules) qui créent de
   vraies décisions, pas seulement de la difficulté.
2. **Progression et bonus** : comment introduire et doser les bonus pour qu'un bon joueur ait envie de
   les utiliser ; méta-progression sans monétisation.
3. **Mode Expert** et défis pour joueurs forts (contraintes, objectifs secondaires, étoiles, défis du
   jour…).
4. **Finitions** : juice, lisibilité, confort, retours visuels et sonores.

Pour chaque idée, donne :

- un nom court et une description en 2 à 4 phrases ;
- **pourquoi c'est intéressant**, avec la source ou le principe de design qui le soutient (lien si
  tu en as un) ;
- comment elle s'insère dans les règles actuelles, et son effet sur le solveur et le générateur
  (simple, moyen, difficile à modéliser) ;
- un coût d'implémentation estimé (S, M, L) ;
- un risque (lisibilité, frustration, injustice, hasard).

Règles :

- **Originalité** : pas de recréation d'un jeu existant (son nom, ses personnages, ses visuels, ses
  niveaux). S'inspirer de principes et de mécaniques génériques, oui ; copier un titre, non.
- Pas d'idées qui reposent sur la monétisation, la publicité, les vies limitées ou l'attente forcée.
- Privilégie la profondeur (décisions intéressantes) à la complication.
- Écris en français.
