# Journal des versions

Ce fichier raconte ce qui change d'une version à l'autre de *Bouchon !*, en commençant par ce qu'on voit en
jouant. La plus récente est en haut.

Chaque version sort en même temps :
- sur le web : https://guiwald.github.io/bouchon/ ;
- en APK Android signé : page [Releases](https://github.com/Guiwald/bouchon/releases).

Le chemin vers la 1.0 est décrit dans `docs/v1.0.md`.

## 1.2.3 — pas encore publiée : la victoire quittée trop tôt

- **Une victoire compte dès le dernier coup.** Quitter ou recommencer la partie avant l'écran « Bravo » la faisait
  perdre, et au défi du jour la réussite du premier coup aussi.
- **Un geste interrompu par le téléphone ne reste plus « appuyé »** : le volume ne change plus tout seul au toucher
  suivant, et l'aperçu d'un véhicule tenu s'efface.
- **Au premier lancement, le jeu est en anglais** si la langue de l'appareil n'est pas dans le jeu (il démarrait en
  français). Une langue choisie dans le jeu reste choisie.

## 1.2.2 — 26/12/2026 : l'image du jeu jointe sous Android

- **Sous Android, l'image du jeu se joint toute seule à l'avis**, comme sur le web : une case déjà cochée, à décocher
  si on ne veut pas l'envoyer. L'image ne quitte le téléphone que si on envoie l'avis.

## 1.2.1 — 26/12/2026 : l'avis pendant la partie

- **« Donner mon avis » pendant la partie** : une bulle dans la barre du haut, à gauche de Recommencer, jusque sur
  l'écran de fin. La partie attend, et reprend où elle en était. Pas de bulle dans le tutoriel.
- L'avis décrit la partie en cours : le niveau, les coups joués, les échecs et le code de la grille. Sur le web, l'image
  jointe montre enfin la grille, et plus seulement le menu.

## 1.2.0 — 26/12/2026 : le bouton « Donner mon avis »

- **Nouveau bouton « Donner mon avis »**, en bas du menu, dans les six langues : il ouvre une page où dire ce qu'on
  pense du jeu, à la voix ou par écrit. Sous Android elle s'ouvre par-dessus le jeu ; sur le web, dans un panneau.
  Pendant ce temps, la musique se tait.
- La page est en français, en castillan ou en anglais, selon la langue du jeu. Dans les autres langues, elle suit
  celle de l'appareil.
- La page reçoit de quoi comprendre l'avis : la version du jeu, l'appareil, la dernière partie, la progression et,
  sur le web, une image du jeu. Le jeu ne transmet rien tant qu'on ne touche pas ce bouton.

## 1.1.3 — 25/12/2026 : plantage corrigé, corrections de fond

- **Plantage corrigé** : après le tutoriel ou quelques victoires, le jeu pouvait se figer plusieurs secondes, puis
  s'arrêter. Les lettres des textes animés (« Bravo ! », « ×3 ») remplissaient la mémoire du téléphone.
- **Android** : au premier lancement, le jeu prend la langue du téléphone (il démarrait toujours en français). Une
  langue choisie dans le jeu reste choisie.
- **Android** : la progression est enfin gardée dans un profil professionnel ou chez un second utilisateur.
- Une sauvegarde abîmée n'est plus écrasée : elle est mise de côté (`.bak`) avant de repartir de zéro.
- **Mode infini** : rejouer un niveau déjà gagné ne rapporte plus que l'amélioration des étoiles, comme en
  campagne.
- **Web** : le jeu ouvert dans deux onglets ne perd plus la progression de l'un ou de l'autre.
- **Textes** : fautes corrigées dans les six langues. La boutique dit « Il te manque une étoile » quand il n'en
  manque qu'une. Un même mot désigne maintenant la même chose partout : le palier « Très corsé », le bouchon en
  anglais et en valencien, la file d'attente en castillan et en valencien.

## 1.1.2 — 24/12/2026 : les touches de volume du téléphone

- **Android** : les touches de volume du téléphone règlent enfin le son pendant le jeu. Avant, elles ne faisaient
  rien. Les curseurs de l'écran Volume du jeu ne changent pas : ils s'ajoutent au volume du téléphone.
- Rien ne change sur le web.

## 1.1.1 — 24/12/2026 : le jeu ne plante plus quand le téléphone passe en mode sombre

- **Android** : quand le mode sombre, la taille du texte ou un autre réglage du téléphone change pendant que le
  jeu tourne, le jeu plantait. Il redémarre maintenant tout seul, au menu. La progression est gardée ; seule la
  partie en cours est à recommencer (`docs/android.md`, « Dépannage »).
- Rien ne change sur le web.

## 1.1.0 — 11/12/2026 : le thème des menus

- **Les menus ont une nouvelle musique** : « Let's Start », un morceau acheté (licence GameDev Market), à la
  place du petit thème synthétisé. Il joue sur tous les menus (accueil, niveaux, boutique, défi du jour,
  langues) et commence au début du morceau au lancement. Il passe à la musique de jeu en fondu, comme avant,
  et suit le réglage Musique.
- **Des réglages de volume** : les boutons Son et Musique de l'accueil ouvrent un écran Volume, avec un curseur
  pour la musique et un pour les sons. On y coupe aussi l'un ou l'autre, comme avant. Les volumes sont
  enregistrés ; une ancienne sauvegarde prend les valeurs par défaut (musique à 80 %, sons à 100 %).
- **La musique s'entend mieux sur un téléphone** : le thème des menus est 11 dB plus fort, la musique des
  parties 5 dB plus forte (mêmes notes). Les bruitages ne changent pas (`docs/idees/musique.md`, §9).
- Crédit : « Let's Start », de Daniel Nunez (Game Menu Music Pack, GameDev Market).
- Le morceau n'est pas dans le dépôt, qui est public : la CI le prend dans un dépôt privé et l'embarque dans le
  jeu (`assets/sous_licence/LISEZMOI.md`). Sans lui, la CI échoue.
- Au démarrage, le décodage du morceau fige l'accueil un instant (0,2 s sur un Mac, 1 à 1,4 s sur l'émulateur
  Android). Décodé, il occupe 28 Mo de mémoire ; sur l'émulateur, le jeu prend 21,5 Mo de plus que la 1.0.0
  (`docs/idees/musique.md`, §8).

## 1.0.0 — 02/12/2026 : la première version complète

La 0.9.0 validée par Guillaume sur son téléphone le 02/12/2026, sans autre changement : le code est celui de la
0.9.0, seul le numéro change.

- Deux points de la check-list d'essai (`docs/v1.0.md`, §4) n'ont pas été passés exprès : la fluidité sur une
  grosse grille d'Expert (point 6) et une demi-heure de jeu d'affilée (point 8). Ils se vérifieront en jouant ;
  un défaut trouvé là donnerait une 1.0.1.

## 0.9.0 — 01/12/2026 : la candidate de la 1.0

La 0.9 vérifie les critères de qualité de la 1.0 (`docs/v1.0.md`, §3). L'audit, avec ce qui a été trouvé et
corrigé, est dans `docs/v0.9_audit.md`.

- **Le bouton Retour d'Android** marche sur chaque écran.
  - Il ferme d'abord ce qui est ouvert : une carte, le texte de partage, l'avertissement du siège perdu, la
    Grue ou le mélange en attente.
  - Sinon, il revient à l'écran d'avant. Depuis le menu, l'appli passe en arrière-plan.
  - Sur ordinateur et dans le navigateur, Échap fait de même.
- **Sur le web**, le jeu démarre et se joue sans son quand le navigateur n'a pas Web Audio, ou le refuse. Avant,
  il restait sur un écran vert.
- **Les très anciennes sauvegardes** : une sauvegarde de la v0.2.0 retrouve ses trois bonus et reçoit ses étoiles
  pour ses victoires passées. Avant, ses bonus restaient sous cadenas.
- **En coulisses** :
  - une sauvegarde témoin par version publiée, de la v0.1.1 à la v0.7.0, chargée par un test ;
  - les niveaux du mode infini tels que le jeu les sert (1 à 100) sont prouvés et rejoués, comme les campagnes ;
  - ce journal des versions.

## 0.7.0 — 01/12/2026 : le défi du jour

- **Le défi du jour**, après 10 victoires : un niveau par jour, le même pour tout le monde, en Difficile.
  - 1 modificateur en semaine et 2 le week-end, chacun présenté comme un compromis (« Le banc, mais une place
    de moins »).
  - Les essais sont illimités. Un essai compte dès son premier coup.
  - La réussite au premier essai rapporte une étoile de plus. Seule l'amélioration paie.
  - Seuls Annuler et l'indice y sont permis.
- **Le calendrier** garde chaque jour depuis le n° 1 (01/12/2026), et chaque jour reste rejouable.
- **« Partager »** copie un texte qui ne dévoile rien du niveau : numéro, date, code du niveau, étoiles et
  essais.
- Le défi suit la date locale du téléphone ou de l'ordinateur.

## 0.6.0 — 01/12/2026 : Grue, Mélanger et l'indice du siège perdu

- **Deux nouveaux bonus**, sur une barre qui passe à cinq boutons :
  - **Grue**, après 18 victoires : on touche le bouton, puis un véhicule, même bloqué. La grue le soulève et
    le pose sur une place libre. Elle ne prend pas une voiture encore dans son garage.
  - **Mélanger**, après 25 victoires : échange les couleurs des véhicules du parking de même taille, pour
    que les couleurs attendues en premier soient faciles à sortir. Le mélange est montré d'abord, un second
    toucher le valide. Le nombre de sièges de chaque couleur ne change pas.
  - Comme + Place et l'Aimant, ils limitent le niveau à ★. Une charge n'est prise qu'au moment où le bonus
    agit.
- **L'indice du siège perdu**, dans les niveaux à groupes. L'ampoule, en haut de l'écran, le fait prendre
  pour la partie. Un coup qui ferait perdre un siège fait alors trembler le véhicule, avec une bulle
  « 1 siège perdu ». Un second toucher le joue quand même. Le niveau ne rapporte plus que ★★ au plus.
- **Le bouton de secours**, après une défaite, ne propose plus qu'un bonus qui sauve vraiment la partie.
- Les cartes de présentation et les textes sont dans les six langues. La boutique vend les cinq bonus.
- **Sauvegardes** : un joueur qui a déjà assez de victoires trouve la Grue et Mélanger débloqués, avec les
  2 exemplaires offerts.

## 0.5.0 — 30/11/2026 : le banc et le chapitre 3

- **Le banc** : un banc d'une place, à côté de la tête de file.
  - Toucher la personne de tête l'y assoit, et la file avance.
  - Elle monte la première dès qu'un véhicule garé de sa couleur a un siège libre.
  - Un groupe ne s'assoit pas.
- **Le chapitre 3** (niveaux 61 à 80), dans les quatre difficultés.
  - Il s'ouvre au niveau 60 fini, ou avec 30 étoiles dans le chapitre 2.
  - Le niveau 61 présente le banc. Dans chacun des suivants, le banc fait gagner au moins une place.
- **En mode infini**, le banc arrive au niveau 31 (36 en Facile, 11 en Expert), un niveau sur trois.
- L'écran des niveaux a une page par chapitre. Les niveaux 1 à 60 ne changent pas, et la progression est
  gardée.

## 0.4.2 — 30/11/2026 : les vibrations Android

- Les vibrations se sentent même quand le retour tactile du téléphone est coupé : depuis Android 13, le jeu
  les déclare comme celles d'un jeu.
- Les impulsions sont un peu plus longues.

## 0.4.1 — 30/11/2026 : le tutoriel à part

- **Le tutoriel** sort des campagnes : trois écrans joués au premier lancement. On peut les passer (⏭) et
  les relancer par le bouton « ? » du menu. Qui a déjà joué ne le revoit pas.
- **Les niveaux 1 à 3** de chaque campagne sont maintenant propres à chaque difficulté : la grille du niveau
  4, en plus petit. La progression est gardée.
- **La musique** : si rien ne part pendant 5 secondes, les accords avancent seuls. Les menus ont leur propre
  thème, plus calme.

## 0.4.0 — 30/11/2026 : la musique et l'alerte de danger

- **La musique** : une petite boucle synthétisée par le code, en sol majeur, à 100 battements par minute.
  - Chaque véhicule qui part plein fait avancer les accords et sonne une clochette.
  - Elle a son réglage, à côté de Son. Une sauvegarde plus ancienne le prend sur Son.
- **L'alerte de danger** : quand il ne reste qu'une place libre, le cadre des places pulse en orange, un
  panneau « ! » s'allume, et la musique passe en mineur avec un tic-tac.
- Sur le web, le son se coupe quand l'onglet est caché.

## 0.3.2 — 29/11/2026 : un démarrage sûr sur Android

- Le jeu démarre et se joue sans son quand la sortie audio du téléphone ne s'ouvre pas. Avant, il se
  fermait au démarrage. Il retente d'ouvrir le son à chaque reprise.
- Il démarre aussi quand le processeur graphique ne propose pas l'anticrénelage (MSAA), par exemple sur
  certains émulateurs.

## 0.3.1 — 29/11/2026 : Rejouer

- Un bouton « Rejouer » sur la carte de victoire, pour viser la 3e étoile.

## 0.3.0 — 29/11/2026 : groupes, barrières et chapitre 2

- **Le chapitre 2** (niveaux 41 à 60), dans les quatre difficultés. Il s'ouvre au niveau 40 fini, ou avec
  60 étoiles dans le chapitre 1.
- **Les groupes de voyageurs** : une couleur voyage par 2 ou 3, et le groupe monte d'un bloc. Un siège qui ne
  peut plus se remplir fait perdre.
- **Les barrières de couleur** : une barrière coupe une voie jusqu'à ce qu'assez de véhicules de sa couleur
  soient partis pleins. Le chiffre affiché dit combien.
- **La défaite expliquée** : la cause s'éclaire sur le plateau, une frise montre jusqu'où la partie restait
  gagnable, et « Reprendre là » y ramène.
- **Le confort** :
  - maintenir un véhicule montre son trajet, et le coup part au relâchement ;
  - un appui long sur la file fait repérer une couleur ;
  - le coup de pouce est gradué ;
  - les départs en cascade font monter le klaxon ;
  - le réglage « Rapide » accélère les animations.
- **Les vibrations**, sur Android et dans Chrome sur Android, avec leur réglage.
- Le mode infini reçoit aussi les groupes et les barrières.
- Le dernier article de chaque rayon de la boutique s'obtient par une prouesse.
- Les étoiles : Annuler ne coûte plus que la 3e, et une réserve de bonus pleine rapporte une étoile.

## 0.2.3 — 29/11/2026 : les étoiles et la boutique

- **Les étoiles**, par niveau :
  - ★ : niveau gagné ;
  - ★★ : sans bonus ;
  - ★★★ : en plus, sans dépasser le « par » (la barre dorée au-dessus des places).
  - Seule l'amélioration d'un niveau rapporte.
- **La boutique** : motifs de voitures, thèmes de parking, chapeaux de la foule, effets de victoire. Elle
  vend aussi les bonus, à 6 étoiles.
- **Expert** s'ouvre maintenant à 45 étoiles gagnées. Les anciennes sauvegardes reçoivent des étoiles pour
  leurs victoires passées.

## 0.2.2 — 29/11/2026 : le mode Expert

- **Expert**, une 4e difficulté : 4 places ouvertes et 3 cadenassées, 7 couleurs, un gros pic tous les 10
  niveaux. Il a une campagne de 40 niveaux et un mode infini.

## 0.2.1 — 29/11/2026 : les bonus au fil des victoires

- Un nouveau joueur n'a plus de bonus au départ. Annuler arrive après 3 victoires, + Place après 7, l'Aimant
  après 12, chacun avec 2 exemplaires offerts.
- Ensuite, chaque victoire rapporte le bonus le moins fourni, jusqu'à 5.
- Une carte présente chaque bonus. Ceux qui restent à gagner montrent un cadenas et la progression.

## 0.2.0 — 29/11/2026 : des niveaux plus durs

- **Normal et Difficile** sont bien plus durs : la nouvelle campagne Normale est plus dure que l'ancienne
  Difficile. Facile ne change pas.
- La progression de ces deux campagnes repart de zéro, puisque leurs niveaux ont changé.
- L'écran des niveaux tient sur une page. Le mode infini démarre plus loin en Normal et en Difficile.

## 0.1.1 — 29/11/2026 : l'APK signé

- Le premier APK signé avec la clé définitive : les versions suivantes s'installent par-dessus.
- La 0.1.0 était signée avec une clé de test : il faut la désinstaller avant d'installer la 0.1.1.

## 0.1.0 — 29/11/2026 : la première version jouable

- **Le jeu** :
  - toucher un véhicule le fait sortir s'il a la voie libre ;
  - il se gare sur une place d'attente, et les passagers de sa couleur montent ;
  - toutes les places prises, et personne ne peut monter : c'est le bouchon.
- Voitures, camionnettes, bus et garages ; trois bonus : Annuler, + Place et Aimant.
- Trois difficultés (Facile, Normal, Difficile), chacune avec une campagne de 40 niveaux et un mode infini.
  Chaque niveau est prouvé résoluble par un solveur.
- Six langues : français, anglais, italien, castillan, valencien et irlandais.
- Une forme par couleur aide à distinguer les couleurs. On peut la désactiver.
- Une version web, installable comme une appli, et un APK Android. Les sons sont synthétisés par le code.
