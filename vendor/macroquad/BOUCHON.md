# macroquad 0.4.16, copié pour Bouchon !

`macroquad` est la bibliothèque graphique du jeu (auteur : Fedor Logachev, licence MIT/Apache-2.0, dépôt
<https://github.com/not-fl3/macroquad>). Ce dossier est une copie de la version 0.4.16 publiée sur crates.io, sans
les exemples ni les tests (`js/` sert à `scripts/build_web.sh`). `[patch.crates-io]`, dans le `Cargo.toml` du jeu, la substitue à l'originale. Pour revenir à la
version publiée, retirer cette ligne et ce dossier.

## Correctif (décembre 2026) : l'atlas des lettres

Seul `src/text/atlas.rs` change (`fits_in_line` et son test).

Chaque lettre dessinée est gardée dans une image carrée, l'atlas, une fois par taille. Quand l'atlas est plein, il
double de côté. La 0.4.16 oubliait la marge de 2 pixels en vérifiant qu'une lettre tient dans la ligne : quand il
manquait un pixel, elle doublait l'atlas au lieu de passer à la ligne. Selon l'ordre des lettres, qui change à
chaque lancement, il passait ainsi à 8192 pixels de côté (256 Mo) en étant
presque vide : 2 parties sur 6 sur un écran de 1080 pixels de large (mesuré sur Mac).

Le jeu limite aussi le nombre de tailles gardées : `glyph_size`, dans `src/gfx.rs`.
