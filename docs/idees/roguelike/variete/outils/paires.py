#!/usr/bin/env python3
"""Variété de la Tournée : sur quels niveaux deux reliques de ligne peuvent-elles payer ensemble ?

La liaison (+2 tickets quand un même départ fait payer deux reliques de ligne) ne peut jouer que sur un
niveau qui contient les deux mécaniques. On compte, sur les niveaux livrés (mesuré), la part des niveaux
de chaque quartier où les deux sont présentes, puis la part des niveaux d'une Tournée dont le décor
contient les deux quartiers (calcul, décors tirés au hasard).

Usage : python3 -I paires.py variete_gz.csv
"""
import csv
import itertools
import random
import sys
from collections import defaultdict

QS = ["ecoles", "vieille_ville", "zone", "gare", "marche", "stade"]
HOME = {"Gros porteurs": "ecoles", "Voyage en famille": "gare", "Ouvreur": "stade",
        "Navette du personnel": "zone", "Jour de marché": "marche"}
# Un même départ peut-il faire payer les deux ? Les mécaniques présentes sur un niveau ne suffisent pas.
SAME = {
    frozenset(("Gros porteurs", "Navette du personnel")): "non : un bus n'est jamais une voiture de garage",
    frozenset(("Voyage en famille", "Ouvreur")): "non : jamais sur le même niveau",
    frozenset(("Navette du personnel", "Jour de marché")): "non : jamais sur le même niveau",
    frozenset(("Ouvreur", "Jour de marché")): "oui, si la barrière se lève au premier départ de sa couleur (k = 1)",
}
PRESENT = {
    "Gros porteurs": lambda b: b["buses"] > 0,
    "Voyage en famille": lambda b: b["groups"] >= 2,
    "Ouvreur": lambda b: b["barriers"] > 0,
    "Navette du personnel": lambda b: b["garages"] > 0,
    "Jour de marché": lambda b: b["colors"] >= 7,
}


def main(path):
    base = defaultdict(dict)
    with open(path) as f:
        for r in csv.DictReader(f):
            if r["variant"] != "base":
                continue
            for k in ("buses", "groups", "barriers", "garages", "colors"):
                r[k] = float(r[k])
            base[(r["q"], int(r["run"]))][int(r["level"])] = r
    runs = sorted({k[1] for k in base})
    rng = random.Random(5)
    print("| Paire | niveaux où les deux mécaniques sont là (Tournées tirées au hasard) | dans quels quartiers | un même départ peut-il payer les deux ? |")
    print("|---|---|---|---|")
    for a, b in itertools.combinations(PRESENT, 2):
        hits = total = 0
        where = defaultdict(int)
        for _ in range(4000):
            decor = rng.sample(QS, 3)
            run = rng.choice(runs)
            for i in range(8):
                q = decor[0 if i < 3 else 1 if i < 6 else 2]
                lv = base[(q, run)][i]
                total += 1
                if PRESENT[a](lv) and PRESENT[b](lv):
                    hits += 1
                    where[q] += 1
        qs = ", ".join(f"{q} {n / hits:.0%}" for q, n in sorted(where.items(), key=lambda kv: -kv[1])) if hits else "–"
        same = SAME.get(frozenset((a, b)), "oui")
        print(f"| {a} + {b} | {hits / total:.1%} | {qs} | {same} |")


if __name__ == "__main__":
    main(sys.argv[1])
