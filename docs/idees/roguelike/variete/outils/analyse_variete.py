#!/usr/bin/env python3
"""Variété de la Tournée : ce que les bots mesurent (partie A).

Lit le CSV écrit par etude_variete.rs et imprime :
  A1. ce que l'on voit dans chaque quartier (véhicules, mécaniques) ;
  A2. la difficulté de chaque quartier à bande égale ;
  A3. la réussite d'une run selon le décor tiré (3 quartiers parmi 6) ;
  A4. ce que vaut une place de plus, selon le quartier ;
  A5. ce que vaut la levée d'une mécanique (barrières, groupes), si elle garde la preuve,
      et si elle s'ajoute à une place de plus ;
  A6. ce que paient les reliques de ligne, selon le quartier (tickets comptés sur les niveaux livrés).

Usage : python3 -I analyse_variete.py variete.csv
"""
import csv
import itertools
import math
import statistics as st
import sys
from collections import defaultdict

QS = ["ecoles", "vieille_ville", "zone", "gare", "marche", "stade"]
NOMS = {"temoin": "Témoin (rampe)", "ecoles": "Écoles", "vieille_ville": "Vieille ville",
        "zone": "Zone d'activités", "gare": "Gare", "marche": "Marché", "stade": "Stade"}
PATIENCE = 3


def load(path):
    rows = defaultdict(dict)  # (q, run, level) -> variant -> row
    with open(path) as f:
        for r in csv.DictReader(f):
            for k in r:
                if k not in ("q", "variant"):
                    r[k] = float(r[k])
            rows[(r["q"], int(r["run"]), int(r["level"]))][r["variant"]] = r
    return rows


def p(r):
    return r["look"] / r["n"]


def run_success(ps, points=PATIENCE):
    """Réussite de run, essais indépendants : une défaite coûte un point et fait rejouer le niveau."""
    dist = [0.0] * points
    dist[0] = 1.0  # défaites déjà subies
    for q in ps:
        new = [0.0] * points
        for f, m in enumerate(dist):
            if m == 0:
                continue
            # perdre j fois puis gagner, sans atteindre `points` défaites
            for j in range(points - f):
                new[f + j] += m * (1 - q) ** j * q
        dist = new
    return sum(dist)


def run_success_joker(ps, points, window):
    """Une défaite pardonnée, seulement sur les niveaux de `window` (machine à états : défaites, joker)."""
    dist = {(0, 1): 1.0}
    for i, q in enumerate(ps):
        new = defaultdict(float)
        for key, m in dist.items():
            state = {key: m}
            while state:
                nxt = defaultdict(float)
                for (f, j), mm in state.items():
                    new[(f, j)] += mm * q
                    if j and i in window:
                        nxt[(f, 0)] += mm * (1 - q)
                    elif f + 1 < points:
                        nxt[(f + 1, j)] += mm * (1 - q)
                state = {k: v for k, v in nxt.items() if v > 1e-12}
        dist = new
    return sum(dist.values())


def mean_se(xs):
    if len(xs) < 2:
        return (xs[0] if xs else float("nan")), 0.0
    return st.mean(xs), st.stdev(xs) / math.sqrt(len(xs))


def main(path):
    rows = load(path)
    runs = sorted({k[1] for k in rows})
    qs_all = ["temoin"] + QS
    R = len(runs)
    print(f"{R} runs, {len(rows)} niveaux de base, {sum(len(v) for v in rows.values())} mesures\n")

    # A1 : ce qu'on voit
    print("## A1. Ce qu'on voit, par quartier (moyenne sur les 8 niveaux de base)")
    cols = ["cells", "colors", "cars", "vans", "buses", "bus_share", "garages", "garage_cars", "groups",
            "barriers", "par", "mean_slots"]
    if any("bench" in v["base"] for v in rows.values()):
        cols.append("bench")  # part des niveaux à banc (v0.5 et après)
    print("| Quartier | " + " | ".join(cols) + " | secours |")
    feats = {}
    for q in qs_all:
        acc = defaultdict(list)
        sec = 0
        for r in runs:
            for i in range(8):
                b = rows[(q, r, i)]["base"]
                veh = b["cars"] + b["vans"] + b["buses"]
                acc["cells"].append(b["w"] * b["h"])
                acc["bus_share"].append(b["buses"] / veh if veh else 0)
                for c in cols:
                    if c not in ("cells", "bus_share"):
                        acc[c].append(b[c])
                sec += b["stage"] >= 3
        feats[q] = {c: st.mean(acc[c]) for c in cols}
        print(f"| {NOMS[q]} | " + " | ".join(f"{feats[q][c]:.2f}" for c in cols) + f" | {sec} |")

    # A1 bis : distance visible entre deux quartiers (L1 normalisée sur quelques traits)
    keys = ["colors", "cars", "buses", "garage_cars", "groups", "barriers", "cells"]
    span = {k: max(feats[q][k] for q in qs_all) - min(feats[q][k] for q in qs_all) or 1 for k in keys}
    print("\nDistance visible au témoin (L1 normalisée, 0 à 1) :")
    for q in QS:
        d = st.mean(abs(feats[q][k] - feats["temoin"][k]) / span[k] for k in keys)
        print(f"  {NOMS[q]} : {d:.2f}")
    # Échelle commune aux deux jeux de quartiers (plan et purs) : des écarts de référence fixes,
    # pour comparer les deux fichiers sur la même règle.
    fixed = {"colors": 3, "cars": 16, "buses": 6, "garage_cars": 8, "groups": 12, "barriers": 1, "cells": 15}
    pair = [st.mean(min(1.0, abs(feats[a][k] - feats[b][k]) / fixed[k]) for k in keys)
            for a, b in itertools.combinations(QS, 2)]
    print(f"Distance visible moyenne entre deux quartiers (échelle fixe) : {st.mean(pair):.2f} "
          f"(min {min(pair):.2f}, max {max(pair):.2f})")

    # A2 : difficulté à bande égale
    print("\n## A2. Difficulté par quartier, bande 0,70–0,80")
    print("| Quartier | anticipateur moyen | p10 – p90 par niveau | dans la bande ± 0,05 | réussite de run (8 niveaux du quartier, 3 points) |")
    base_run = {}
    for q in qs_all:
        pv, inb, rs = [], 0, []
        for r in runs:
            ps = [p(rows[(q, r, i)]["base"]) for i in range(8)]
            pv += ps
            inb += sum(0.65 <= x <= 0.85 for x in ps)
            rs.append(run_success(ps))
        m, se = mean_se(rs)
        base_run[q] = m
        sv = sorted(pv)
        p10, p90 = sv[len(sv) // 10], sv[(9 * len(sv)) // 10]
        print(f"| {NOMS[q]} | {st.mean(pv):.3f} | {p10:.2f} – {p90:.2f} | {inb / len(pv):.0%} | {m:.1%} ± {se:.1%} |")

    # A3 : le décor tiré (3 quartiers parmi 6, ordonnés : 120 décors)
    print("\n## A3. Réussite de run selon le décor (3 quartiers parmi 6 ; niveaux 1–3, 4–6, 7–8)")
    decor = {}
    for combo in itertools.permutations(QS, 3):
        rs = []
        for r in runs:
            ps = [p(rows[(combo[0 if i < 3 else 1 if i < 6 else 2], r, i)]["base"]) for i in range(8)]
            rs.append(run_success(ps))
        decor[combo] = st.mean(rs)
    vals = sorted(decor.values())
    print(f"  120 décors : moyenne {st.mean(vals):.1%}, min {vals[0]:.1%}, max {vals[-1]:.1%}, "
          f"écart type entre décors {st.pstdev(vals):.1%}")
    worst = min(decor, key=decor.get)
    best = max(decor, key=decor.get)
    print(f"  le plus dur : {worst} {decor[worst]:.1%} ; le plus doux : {best} {decor[best]:.1%}")

    if not any("slot" in v for v in rows.values()):
        print("\n(Niveaux de base seuls : A4 et A5 sautés.)")
        a6_a7(rows, runs, qs_all)
        return

    # A4 : une place de plus, par quartier
    print("\n## A4. Une place de plus (même niveau, 6 ouvertes)")
    print("| Quartier | gain par niveau | sur tous les niveaux (run) | Place de dépannage sur le quartier du milieu (run) |")
    for q in qs_all:
        dl, full, mid = [], [], []
        for r in runs:
            b = [p(rows[(q, r, i)]["base"]) for i in range(8)]
            s = [p(rows[(q, r, i)]["slot"]) for i in range(8)]
            dl += [s[i] - b[i] for i in range(8)]
            full.append(run_success(s) - run_success(b))
            mm = [s[i] if 3 <= i <= 5 else b[i] for i in range(8)]
            mid.append(run_success(mm) - run_success(b))
        print(f"| {NOMS[q]} | +{st.mean(dl):.3f} | +{st.mean(full) * 100:.1f} pts | +{st.mean(mid) * 100:.1f} pts |")

    # A5 : levées
    print("\n## A5. Lever une mécanique après la génération")
    for lev, label in (("nobar", "sans barrières"), ("nogrp", "groupes séparés"), ("split3", "groupes de 3 en 2 + 1")):
        if not any(lev in v for v in rows.values()):
            continue
        print(f"\n### {label}")
        print("| Quartier | niveaux concernés | prouvés gagnables | perdus | inconnus | gain par niveau | "
              "+1 place seule | les deux | interaction |")
        tot = defaultdict(int)
        for q in qs_all:
            n = ok = lost = unk = 0
            d_lev, d_slot, d_both = [], [], []
            for r in runs:
                for i in range(8):
                    v = rows[(q, r, i)]
                    if lev not in v:
                        continue
                    n += 1
                    s = v[lev]["solvable"]
                    ok += s == 1
                    lost += s == 0
                    unk += s == -1
                    b = p(v["base"])
                    d_lev.append(p(v[lev]) - b)
                    d_slot.append(p(v["slot"]) - b)
                    d_both.append(p(v[lev + "_slot"]) - b)
            if n == 0:
                continue
            tot["n"] += n
            tot["ok"] += ok
            tot["lost"] += lost
            tot["unk"] += unk
            inter = st.mean(d_both) - st.mean(d_lev) - st.mean(d_slot)
            print(f"| {NOMS[q]} | {n} | {ok} | {lost} | {unk} | {st.mean(d_lev):+.3f} | {st.mean(d_slot):+.3f} | "
                  f"{st.mean(d_both):+.3f} | {inter:+.3f} |")
        print(f"Total : {tot['n']} niveaux, {tot['ok']} prouvés gagnables, {tot['lost']} perdus, {tot['unk']} inconnus.")

    # A5 bis : la levée sur un quartier entier, à la run
    print("\n### La levée sur tout un quartier, à la run (quartier du milieu, niveaux 4–6)")
    pairs = [(q, lev) for q, lev in (("stade", "nobar"), ("gare", "nogrp"), ("gare", "split3"), ("temoin", "nobar"),
                                     ("temoin", "nogrp")) if any(lev in v for v in rows.values())]
    for q, lev in pairs:
        g_lev, g_slot, g_both = [], [], []
        for r in runs:
            b = [p(rows[(q, r, i)]["base"]) for i in range(8)]

            def var(name):
                out = list(b)
                for i in (3, 4, 5):
                    v = rows[(q, r, i)]
                    if name in v:
                        out[i] = p(v[name])
                    elif name.endswith("_slot"):
                        out[i] = p(v["slot"])
                return out
            rb = run_success(b)
            g_lev.append(run_success(var(lev)) - rb)
            g_slot.append(run_success(var("slot")) - rb)
            g_both.append(run_success(var(lev + "_slot")) - rb)
        print(f"  {NOMS[q]}, {lev} : levée {st.mean(g_lev) * 100:+.1f} pts ; place {st.mean(g_slot) * 100:+.1f} ; "
              f"les deux {st.mean(g_both) * 100:+.1f} ; somme {(st.mean(g_lev) + st.mean(g_slot)) * 100:+.1f}")

    a6_a7(rows, runs, qs_all)


def a6_a7(rows, runs, qs_all):
    # A7 : le Deuxième souffle, pour toute la run ou pour un quartier
    print("\n## A7. Deuxième souffle (une défaite pardonnée), décors tirés au hasard")
    import random
    rng = random.Random(3)
    gains = defaultdict(list)
    for r in runs:
        for _ in range(5):
            combo = rng.sample(QS, 3)
            ps = [p(rows[(combo[0 if i < 3 else 1 if i < 6 else 2], r, i)]["base"]) for i in range(8)]
            b = run_success(ps)
            gains["toute la run"].append(run_success(ps, PATIENCE + 1) - b)
            for k, w in (("1er quartier", {0, 1, 2}), ("2e quartier", {3, 4, 5}), ("3e quartier", {6, 7})):
                gains[k].append(run_success_joker(ps, PATIENCE, w) - b)
    for k, v in gains.items():
        m, se = mean_se(v)
        print(f"  {k} : +{m * 100:.1f} pts ± {se * 100:.1f}")

    # A6 : ce que paient les reliques de ligne (tickets par niveau, comptés sur les niveaux livrés)
    print("\n## A6. Tickets par niveau des reliques de ligne, selon le quartier")
    rel = {
        "Gros porteurs (2 par bus)": lambda b: 2 * b["buses"],
        "Ouvreur (2 par barrière levée)": lambda b: 2 * b["barriers"],
        "Voyage en famille (1 par groupe, 6 au plus)": lambda b: min(6, b["groups"]),
        "Navette du personnel (1 par voiture de garage)": lambda b: b["garage_cars"],
        "Jour de marché (1 par couleur, niveaux à 7 couleurs)": lambda b: b["colors"] if b["colors"] >= 7 else 0,
        "Gros porteurs (1 par bus)": lambda b: b["buses"],
        "Ouvreur (3 par barrière levée)": lambda b: 3 * b["barriers"],
        "Navette v2 (3 par garage vidé)": lambda b: 3 * b["garages"],
        "Voyage v2 (1 par groupe, avant la condition)": lambda b: b["groups"],
        "Ouvreur v2 (4 par barrière)": lambda b: 4 * b["barriers"],
        "Gros porteurs v2 (2 par bus)": lambda b: 2 * b["buses"],
    }
    print("| Relique | " + " | ".join(NOMS[q] for q in qs_all) + " | meilleur / témoin | meilleur / moyenne des autres quartiers |")
    for name, f in rel.items():
        vals = {q: st.mean(f(rows[(q, r, i)]["base"]) for r in runs for i in range(8)) for q in qs_all}
        bestq = max(QS, key=lambda q: vals[q])
        ratio = vals[bestq] / vals["temoin"] if vals["temoin"] else float("inf")
        others = st.mean(vals[q] for q in QS if q != bestq)
        r2 = vals[bestq] / others if others else float("inf")
        print(f"| {name} | " + " | ".join(f"{vals[q]:.1f}" for q in qs_all) + f" | {NOMS[bestq]} ×{ratio:.1f} | ×{r2:.1f} |")
    print("\nPlafonnées à 5 tickets par niveau (la règle proposée) :")
    for name, f in rel.items():
        vals = {q: st.mean(min(5, f(rows[(q, r, i)]["base"])) for r in runs for i in range(8)) for q in qs_all}
        bestq = max(QS, key=lambda q: vals[q])
        others = st.mean(vals[q] for q in QS if q != bestq)
        r2 = vals[bestq] / others if others else float("inf")
        print(f"  {name} : {NOMS[bestq]} {vals[bestq]:.1f}, autres quartiers {others:.1f} en moyenne, ×{r2:.1f}")


if __name__ == "__main__":
    main(sys.argv[1])
