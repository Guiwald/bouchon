# Musique sous licence : jamais dans ce dépôt

Ce dossier reçoit, **au moment de la construction seulement**, le thème des menus de *Bouchon !* :

| Fichier | Morceau | Source |
|---|---|---|
| `lets_start.ogg` | « Let's Start » (Daniel Nunez), boucle de 80,4 s | dépôt privé `Guiwald/assets-jeux`, `bouchon/musique/lets_start.ogg` |

**Licence GameDev Market** : usage commercial permis, empaqueté dans le jeu (binaire ou bundle web). Le fichier
brut ne doit **jamais** être publié, donc jamais commité ici : ce dépôt est public. `.gitignore` ignore tout ce
dossier, sauf ce LISEZMOI.

## Comment il arrive ici

- **En CI** (`.github/workflows/android.yml` et `web.yml`) : le dépôt privé est récupéré avec une clé de
  déploiement en lecture seule (secret `ASSETS_JEUX_KEY`), puis le fichier est copié ici. La CI pose
  `BOUCHON_MUSIQUE_EXIGEE=1` : sans le fichier, la construction échoue, et aucune version ne sort sans musique.
  La moitié privée de la clé n'existe que dans ce secret : sa copie locale a été effacée le 09/12/2026, une
  fois posée. Pour la refaire (secret perdu, clé révoquée), on crée une **nouvelle** paire
  (`ssh-keygen -t ed25519`), on pose la moitié publique comme clé de déploiement en lecture seule sur
  `Guiwald/assets-jeux` et la moitié privée dans le secret `ASSETS_JEUX_KEY` de `Guiwald/bouchon`, on retire
  l'ancienne clé de déploiement, puis on efface la copie locale. Inutile de chercher l'ancienne clé.
- **En local** : le copier à la main depuis un clone du dépôt privé, par exemple
  `cp ~/Code/assets-jeux/bouchon/musique/lets_start.ogg assets/sous_licence/`.
- **Sans le fichier**, tout se construit quand même : `build.rs` affiche un avertissement et le jeu garde le
  thème des menus synthétisé (`LOOP_MENU` de `src/music.rs`).

`build.rs` vérifie le fichier : un flux Ogg Vorbis seul. Le fichier d'origine porte aussi une image (Theora) que
le décodeur du jeu refuse en plantant ; `outils/musique_menus/preparer.sh` la retire, sans réencoder le son.

Le gain qui le ramène au volume du thème synthétisé (-6,8 dB, mesuré par `preparer.sh`) est dans le code :
`LETS_START_GAIN_DB`, dans `src/sfx.rs`, avec le gain en plus pour un haut-parleur de téléphone
(`LETS_START_TELEPHONE_DB`). Aucun gain n'est cuit dans le fichier. Le reste : `docs/idees/musique.md`.
