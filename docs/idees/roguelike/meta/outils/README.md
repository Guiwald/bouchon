# Scripts d'analyse de la méta (30/11/2026)

Ces scripts Python ont servi à calculer les chiffres de `../mesures.md`, `../economie.md` et `../proposition.md` : modèle binomial des runs, machine à états, front d'affluence, places du car.

- Ils lisent des CSV de parties jouées par les bots. Ces CSV faisaient 15 Mo et ne sont pas gardés.
- L'exemple Rust qui les produisait (`examples/_etude_meta.rs`) a été supprimé après la mesure. Sa méthode est décrite dans `../mesures.md`.
- L'étape 0 du plan (`../../plan.md`, §7) refait ces mesures sur la 1.0. C'est là qu'il faudra réécrire l'exemple, puis le garder.
