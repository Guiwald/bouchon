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
