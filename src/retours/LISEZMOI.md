# Retours 1.1.0 — le bouton « Donner mon avis »

Ce dossier vient du module Retours (`~/Projets/retours/integration/retours/`, dépôt privé `Guiwald/retours`).
**Il se copie tel quel dans `src/retours/` et ne se modifie jamais ici** : pour le mettre à jour, on recopie le
dossier entier.

| Fichier | Rôle |
|---|---|
| `mod.rs` | l'avis, l'adresse de la page, `ouvrir(&avis)`, `ouvert()`, le commit figé à la compilation |
| `android.rs` | sous Android (macroquad), le panneau Chrome qui monte du bas |
| `retours_calque.js` | sur le web, le calque par-dessus le jeu ; la page du jeu le charge avant le `.wasm` |

Ce que le projet fait de son côté, chaque ligne marquée `module-retours` en commentaire pour se retrouver avec
`git grep -n module-retours` :
`mod retours;`, le bouton qui appelle `retours::ouvrir`, la pause sur `retours::ouvert()`, et sur le web la ligne
`<script src="retours_calque.js">` (avec la copie du fichier dans la version construite).

**Débrancher** : supprimer ce dossier, puis chaque ligne que liste `git grep -n module-retours`. Le reste du projet ne
dépend pas de lui.
