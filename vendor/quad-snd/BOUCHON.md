# quad-snd 0.2.8, copié pour Bouchon !

`quad-snd` est la bibliothèque audio de macroquad (auteur : Fedor Logachev, licence MIT/Apache-2.0, dépôt
<https://github.com/not-fl3/quad-snd>). Ce dossier en est une copie : la version 0.2.8 publiée sur crates.io,
commit `5043a949ce02bc2119cfb7fb804ebec75ff71447`. Seuls les exemples sont omis. `Cargo.toml` est celui du dépôt
d'origine (`Cargo.toml.orig` du paquet publié).

Le `Cargo.toml` de Bouchon ! la substitue à la version de crates.io par `[patch.crates-io]`. macroquad continue
de déclarer `quad-snd = "0.2"` : la version reste donc 0.2.8.

Pour revenir à la version publiée, il suffit de retirer la section `[patch.crates-io]` et ce dossier.
