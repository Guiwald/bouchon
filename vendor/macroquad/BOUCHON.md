# macroquad 0.4.16, copié pour Bouchon !

`macroquad` est la bibliothèque graphique du jeu (auteur : Fedor Logachev, licence MIT/Apache-2.0, dépôt
<https://github.com/not-fl3/macroquad>). Ce dossier est une copie de la version 0.4.16 publiée sur crates.io, sans
les exemples ni les tests (`js/` sert à `scripts/build_web.sh`). `[patch.crates-io]`, dans le `Cargo.toml` du jeu, la substitue à l'originale. Pour revenir à la
version publiée, retirer cette ligne et ce dossier.

## Correctif (décembre 2026) : l'atlas des lettres

Dans `src/text/atlas.rs` (`fits_in_line` et son test).

Chaque lettre dessinée est gardée dans une image carrée, l'atlas, une fois par taille. Quand l'atlas est plein, il
double de côté. La 0.4.16 oubliait la marge de 2 pixels en vérifiant qu'une lettre tient dans la ligne : quand il
manquait un pixel, elle doublait l'atlas au lieu de passer à la ligne. Selon l'ordre des lettres, qui change à
chaque lancement, il passait ainsi à 8192 pixels de côté (256 Mo) en étant
presque vide : 2 parties sur 6 sur un écran de 1080 pixels de large (mesuré sur Mac).

Le jeu limite aussi le nombre de tailles gardées : `glyph_size`, dans `src/gfx.rs`.

## Correctif (décembre 2026) : le toucher annulé

Dans `src/lib.rs` (`touch_event`). Quand Android ou le navigateur reprend un geste (geste Retour, volet des
notifications), le toucher finit en `Cancelled`, pas en `Ended`. La 0.4.16 ne relâchait la souris simulée que pour
`Ended` : `is_mouse_button_down` restait vrai jusqu'au toucher suivant. L'aperçu d'un véhicule restait affiché, et à
l'écran Volume, toucher « Retour » bougeait le curseur au lieu de revenir.

Un toucher `Cancelled` retire maintenant le bouton de `mouse_down`, sans rien mettre dans `mouse_released` : ce serait un
toucher de plus. Le jeu abandonnait déjà le geste dans ce cas (`!input.down`, dans `src/play.rs`). Même correctif que
dans Notoca.
