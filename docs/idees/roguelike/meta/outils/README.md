# Scripts d'analyse de la méta (30/11/2026)

Ces scripts Python ont servi à calculer les chiffres de `../mesures.md`, `../economie.md` et `../proposition.md` : modèle binomial des runs, machine à états, front d'affluence, places du car.

- Ils lisent des CSV de parties jouées par les bots. Ces CSV faisaient 15 Mo et ne sont pas gardés.
- L'exemple Rust qui les produisait est gardé ici : `etude_meta.rs`, retrouvé le 30/11/2026 dans le journal de la session. Il a tourné sur la v0.3.2. Sa méthode est décrite dans `../mesures.md`.
  - Pour le relancer, le copier dans `examples/_etude_meta.rs`, puis : `cargo run --release --example _etude_meta -- <sortie.csv> <runs> <décalage n> <centre de bande> <extra 0|1> [premier run]`.
  - Il peut ne plus compiler si le générateur ou le solveur ont changé depuis.
- L'étape 0 du plan (`../../plan.md`, §7) refait ces mesures sur la 1.0, à partir de cet exemple.
