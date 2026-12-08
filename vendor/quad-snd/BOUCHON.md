# quad-snd 0.2.8, copié pour Bouchon !

`quad-snd` est la bibliothèque audio de macroquad (auteur : Fedor Logachev, licence MIT/Apache-2.0, dépôt
<https://github.com/not-fl3/quad-snd>). Ce dossier en est une copie : la version 0.2.8 publiée sur crates.io,
commit `5043a949ce02bc2119cfb7fb804ebec75ff71447`. Seuls les exemples sont omis. `Cargo.toml` est celui du dépôt
d'origine (`Cargo.toml.orig` du paquet publié).

Le `Cargo.toml` de Bouchon ! la substitue à la version de crates.io par `[patch.crates-io]`. macroquad continue
de déclarer `quad-snd = "0.2"` : la version reste donc 0.2.8.

Pour revenir à la version publiée, il suffit de retirer la section `[patch.crates-io]` et ce dossier.

## Correctif Android (Bouchon ! 0.3.2)

Seuls `src/opensles_snd.rs` (le backend Android) et `src/mixer.rs` (une méthode ajoutée) changent. Le diff
complet est celui du commit qui suit la copie d'origine.

Défauts de la 0.2.8 :
- **Aucun résultat OpenSL ES n'est vérifié.** Si la sortie audio ne s'ouvre pas (`CreateAudioPlayer` refusé,
  par exemple sans AudioTrack disponible), le lecteur reste un pointeur nul et le thread audio le déréférence
  aussitôt : le jeu s'arrête au démarrage (SIGSEGV dans `libbouchon.so`).
- **Le thread audio panique quand l'`AudioContext` disparaît** (`rx1.recv().unwrap()` → `RecvError`), par
  exemple quand Android recrée l'activité (passage en mode nuit…). Avec `panic = "abort"`, tout le jeu
  s'arrête.
- `AudioContext::pause` et `resume` paniquent si le thread audio est mort.

Ce que fait le correctif :
- chaque appel est vérifié ; en cas d'échec, ce qui a été créé est détruit, un avertissement part dans le
  journal Android (étiquette `quad-snd`) et le thread continue **sans son** ;
- sans son, le thread vide la file du mixeur toutes les 500 ms (les sons chargés sont gardés, les lectures
  demandées sont oubliées) et retente d'ouvrir la sortie à chaque reprise de l'application ;
- quand l'`AudioContext` disparaît, le thread arrête et détruit le lecteur puis le moteur, et se termine ;
- `pause` et `resume` ignorent un thread audio arrêté.

Les autres plateformes (web, macOS, Linux, Windows) ne changent pas.

## Musique (Bouchon ! 0.4)

La musique de Bouchon ! est faite de boucles jouées en même temps, dont seul le volume change. Le mixeur
(`src/mixer.rs`, utilisé partout sauf sur le web) change donc un peu :
- **Horloge commune** : le mixeur compte les trames mélangées. Une boucle démarre à la position que lui donne
  cette horloge (modulo sa longueur). Deux boucles de même longueur restent calées, même si leurs lectures
  commencent dans des tampons différents. Un son joué une fois commence toujours au début.
- **Origine des boucles** (après la 1.0.0) : l'horloge des boucles part de la première boucle lancée alors
  qu'aucune ne joue (`loop_origin`). Cette boucle part donc de son début, et les suivantes se calent sur elle.
  Avant, l'horloge partait de l'ouverture de la sortie audio : le thème des menus, une boucle de 80 s, pouvait
  partir au milieu du morceau.
- **Rampes de volume** : `set_volume` ne saute plus. Le nouveau volume est atteint en une rampe linéaire sur le
  tampon suivant, sans claquement.
- **Voix muettes** : une voix à volume nul avance sans être mélangée.
- **Volume général** : `Mixer::set_master` le fait glisser vers sa cible en 2048 trames.
- **Sans sortie audio**, `discard_pending` garde désormais les boucles (et applique les changements de volume) :
  la musique reprend quand la sortie s'ouvre. Les sons joués une fois restent oubliés.

Dans `src/opensles_snd.rs` (Android), la pause et la reprise passent par ce volume général :
- **à la pause**, il descend à zéro ; le thread audio attend que les tampons en file et la rampe soient joués
  (six tampons, environ 140 ms), puis met le lecteur en pause ;
- **à la reprise**, le lecteur repart, puis le volume remonte.

Les tests de ces changements sont à la fin de `src/mixer.rs` : `cargo test -p quad-snd --release mixer`. Pour
qu'ils compilent sur macOS, `src/lib.rs` autorise `deref_nullptr` en test : les tests de disposition générés
par bindgen pour coreaudio le déclenchent.

Sur le web, quad-snd n'est pas utilisé pour le mélange : c'est le plugin JS de macroquad (`mq_js_bundle.js`).
`web/index.html` y ajoute un volume général, qui coupe le son en douceur et suspend le contexte audio quand
l'onglet est caché.
