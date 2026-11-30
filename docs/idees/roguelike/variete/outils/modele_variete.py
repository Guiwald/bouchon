#!/usr/bin/env python3
"""Variété de la Tournée : le modèle du tirage (partie B).

Ce qui est MESURÉ, et lu dans le CSV d'etude_variete.rs : la réussite de l'anticipateur sur chaque niveau,
avec ou sans une place de plus, avec ou sans groupes ; les véhicules et les mécaniques livrés.
Ce qui est MODÉLISÉ, ici : les offres de reliques, les politiques de choix, les tickets des reliques
de style, les correspondances, et la valeur pour un humain des objets que les bots ne jouent pas.

Pour chaque catalogue et chaque politique, on simule des Tournées : un décor tiré (3 quartiers parmi 6,
dans l'ordre), les niveaux mesurés d'une run, 7 récompenses (2 reliques du sac et des tickets),
2 kiosques (une relique parmi deux). On en tire les mesures de variété du §2 de la proposition.

Les règles proposées, telles que le modèle les joue : une relique de ligne paie au plus 5 tickets par
niveau, une relique commune au plus 3 ; la correspondance (+2 tickets par départ qui fait payer deux
reliques, 6 au plus par niveau) ne joue qu'entre deux reliques de ligne ; le Deuxième souffle ne vaut
que pour un quartier.

Usage : python3 -I modele_variete.py variete.csv [tournées] [--garages-zone] [--corresp-toutes]
"""
import csv
import math
import random
import statistics as st
import sys
from collections import Counter, defaultdict

QS = ["ecoles", "vieille_ville", "zone", "gare", "marche", "stade"]
PATIENCE = 3
SAFE_TICKETS = 5          # l'option sûre d'une récompense : 5 tickets...
BONUS_POINTS = 2.0        # ... ou un bonus, qui vaut 2 points de réussite pour un humain [estimation]
TICKET_PER_POINT = 2.0    # politique « mixte » : un point de réussite de run vaut 2 tickets [estimation]
CASCADE_SHARE = 0.20      # part des départs faits en cascade [estimation]
GAIN_CAP = 5              # une relique de ligne paie au plus 5 tickets par niveau (règle proposée)
COMMON_CAP = 3            # une relique commune (de style) paie au plus 3 tickets par niveau (règle proposée)
CORRESP_LINES_ONLY = True # la correspondance ne joue qu'entre deux reliques de ligne (règle proposée)
ROTATION_SHARE = 0.30     # part des véhicules repartis au plus 2 coups après s'être garés [estimation]
PAR_HELD = 0.50           # part des niveaux tenus au par [estimation]


def load(path):
    rows = defaultdict(dict)
    with open(path) as f:
        for r in csv.DictReader(f):
            for k in r:
                if k not in ("q", "variant"):
                    r[k] = float(r[k])
            rows[(r["q"], int(r["run"]), int(r["level"]))][r["variant"]] = r
    return rows


def p(r):
    return r["look"] / r["n"]


def run_success(ps, points):
    dist = [0.0] * points
    dist[0] = 1.0
    for q in ps:
        new = [0.0] * points
        for f, m in enumerate(dist):
            if m:
                for j in range(points - f):
                    new[f + j] += m * (1 - q) ** j * q
        dist = new
    return sum(dist)


def run_success_joker(ps, points, window):
    """Une défaite pardonnée, seulement sur les niveaux de `window` (machine à états : défaites, joker)."""
    dist = {(0, 1): 1.0}
    for i, q in enumerate(ps):
        new = defaultdict(float)
        for (f, j), m in dist.items():
            # on rejoue le niveau jusqu'à le gagner, ou jusqu'à la dernière défaite
            state = {(f, j): m}
            while state:
                nxt = defaultdict(float)
                for (ff, jj), mm in state.items():
                    new[(ff, jj)] += mm * q
                    if jj and i in window:
                        nxt[(ff, 0)] += mm * (1 - q)
                    elif ff + 1 < points:
                        nxt[(ff + 1, jj)] += mm * (1 - q)
                state = {k: v for k, v in nxt.items() if v > 1e-12}
        dist = new
    return sum(dist.values())


# ---------------------------------------------------------------------------------------------
# Les reliques. kind : « gain » (tickets), « marge » (générale), « levee » (une mécanique),
# « outil » (un bonus ou une information, que les bots ne jouent pas).
# trig : part des départs qui la font payer, pour les correspondances (None : pas un départ).
# ---------------------------------------------------------------------------------------------

def veh(b):
    return b["cars"] + b["vans"] + b["buses"] + b["garage_cars"]


R = {}


def relic(name, line, kind, tickets=None, trig=None, human=None, home=None):
    R[name] = dict(name=name, line=line, kind=kind, tickets=tickets, trig=trig, human=human, home=home)


# Style (communes)
relic("Covoiturage", "convoi", "gain", tickets=lambda b: CASCADE_SHARE * veh(b), trig=lambda b: CASCADE_SHARE)
relic("Sobriété", "sobre", "gain", tickets=lambda b: 2 * PAR_HELD)
relic("Rotation", "sobre", "gain", tickets=lambda b: ROTATION_SHARE * veh(b) / 3, trig=lambda b: ROTATION_SHARE)
# Marges générales (communes)
relic("Place de dépannage", "marge", "marge")
relic("Deuxième souffle", "marge", "marge")  # plan : une défaite pardonnée, une fois par run
relic("Annulation offerte", "marge", "marge", human=2.0)
# Lignes
relic("Gros porteurs", "ecoles", "gain", tickets=lambda b: b["buses"], trig=lambda b: b["buses"] / max(1, veh(b)),
      home="ecoles")
relic("Grue à bus", "ecoles", "outil", human=2.0, home="ecoles")
relic("Voyage en famille", "gare", "gain", tickets=lambda b: min(6, b["groups"]),
      trig=lambda b: min(1.0, b["groups"] / max(1, veh(b))), home="gare")
relic("Billets séparés", "gare", "levee", home="gare")  # une levée ; voir MARGE_LEVEE
relic("Ouvreur", "stade", "gain", tickets=lambda b: 4 * b["barriers"], trig=lambda b: b["barriers"] / max(1, veh(b)),
      home="stade")
relic("Supporters", "stade", "outil", human=1.5, home="stade")  # lever une barrière recharge 1 Annuler
relic("Navette du personnel", "zone", "gain", tickets=lambda b: b["garage_cars"],
      trig=lambda b: b["garage_cars"] / max(1, veh(b)), home="zone")
relic("Plan du gardien", "zone", "outil", human=1.0, home="zone")
relic("Jour de marché", "marche", "gain", tickets=lambda b: b["colors"] if b["colors"] >= 7 else 0,
      trig=lambda b: (b["colors"] / max(1, veh(b))) if b["colors"] >= 7 else 0, home="marche")
relic("Double aimant", "marche", "outil", human=2.0, home="marche")

CATALOGUES = {
    # Le plan aujourd'hui (§5.13, §5.14) : 4 reliques de gain, 3 de marge, une seule marge active.
    "plan": dict(relics=["Covoiturage", "Gros porteurs", "Sobriété", "Rotation",
                         "Place de dépannage", "Deuxième souffle", "Annulation offerte"],
                 decor_bag=False, corresp=False, one_margin_all=True),
    # La proposition, avec un sac unique pour toutes les runs.
    "lignes, sac unique": dict(relics=list(R), decor_bag=False, corresp=True, one_margin_all=False, souffle_quartier=True),
    # La proposition : le sac de la run suit son décor (reliques communes + celles de ses quartiers).
    "lignes, le sac suit le décor": dict(relics=list(R), decor_bag=True, corresp=True, one_margin_all=False, souffle_quartier=True),
    # La recommandation : la même, la levée comptée comme une marge (une seule à la fois).
    "lignes, décor, une marge": dict(relics=list(R), decor_bag=True, corresp=True, one_margin_all=False,
                                     souffle_quartier=True, levee_is_margin=True),
}
LINE_OF_PLAN = {"Gros porteurs": "convoi"}
PLAN_TICKETS = {"Gros porteurs": lambda b: 2 * b["buses"]}  # la règle du plan : 2 tickets par bus  # dans le plan, Gros porteurs est de l'école Convoi


GARAGES_ZONE = False  # --garages-zone : les garages réservés à la Zone d'activités (tickets seulement)


class Tournee:
    def __init__(self, rows, run, decor, cat):
        self.rows, self.run, self.decor, self.cat = rows, run, decor, cat
        self.base = [rows[(self.q(i), run, i)]["base"] for i in range(8)]
        if GARAGES_ZONE:
            self.base = [b if self.q(i) == "zone" else dict(b, garage_cars=0.0) for i, b in enumerate(self.base)]

    def q(self, i):
        return self.decor[0 if i < 3 else 1 if i < 6 else 2]

    def level_p(self, i, held):
        v = self.rows[(self.q(i), self.run, i)]
        slot = "Place de dépannage" in held and held["Place de dépannage"] < i and \
            self.quarter(held["Place de dépannage"] + 1) == self.quarter(i)
        grp = "Billets séparés" in held and held["Billets séparés"] < i and "nogrp" in v and \
            self.quarter(held["Billets séparés"] + 1) == self.quarter(i)
        if slot and grp:
            return p(v["nogrp_slot"])
        if slot:
            return p(v["slot"])
        if grp:
            return p(v["nogrp"])
        return p(v["base"])

    @staticmethod
    def quarter(i):
        return 0 if i < 3 else 1 if i < 6 else 2

    def success(self, held):
        """held : relique -> niveau après lequel elle a été prise (-1 : au départ)."""
        ps = [self.level_p(i, held) for i in range(8)]
        if "Deuxième souffle" in held:
            if self.cat.get("souffle_quartier"):
                k = self.quarter(held["Deuxième souffle"] + 1)
                window = {i for i in range(8) if self.quarter(i) == k and i > held["Deuxième souffle"]}
                return run_success_joker(ps, PATIENCE, window)
            return run_success(ps, PATIENCE + 1)
        return run_success(ps, PATIENCE)

    def tickets(self, name, held, from_level):
        """Tickets attendus d'une relique sur les niveaux restants, correspondances comprises."""
        r = R[name]
        tick = r["tickets"]
        if not self.cat["corresp"] and name in PLAN_TICKETS:
            tick = PLAN_TICKETS[name]
        tot = 0.0
        for i in range(from_level, 8):
            b = self.base[i]
            if tick:
                if not self.cat["corresp"]:
                    tot += min(6, tick(b)) if name == "Covoiturage" else tick(b)
                else:
                    tot += min(COMMON_CAP if r["home"] is None else GAIN_CAP, tick(b))
            if self.cat["corresp"] and r["trig"] and (r["home"] or not CORRESP_LINES_ONLY):
                extra = 0.0
                for h in held:
                    t = R[h]["trig"]
                    if t and (R[h]["home"] or not CORRESP_LINES_ONLY):
                        extra += 2 * veh(b) * r["trig"](b) * t(b)
                tot += min(6.0, extra)
        return tot

    def human(self, name, from_level):
        r = R[name]
        if r["human"] is None:
            return 0.0
        if r["home"] is None:
            return r["human"]
        return r["human"] * sum(self.q(i) == r["home"] for i in range(from_level, 8)) / 3


def allowed(cat, name, held):
    r = R[name]
    if name in held:
        return False
    margins = ("marge", "levee") if cat.get("levee_is_margin") else ("marge",)
    if r["kind"] in margins and any(R[h]["kind"] in margins for h in held):
        return False  # une seule marge à la fois (la levée comprise, si levee_is_margin)
    if cat["one_margin_all"] and r["kind"] in ("marge", "levee") and any(R[h]["kind"] in ("marge", "levee") for h in held):
        return False
    return True


def value(t, name, held, i, policy, base_succ):
    """Valeur d'une relique proposée après le niveau i, pour une politique."""
    if policy == "hasard":
        return 0.0
    h2 = dict(held)
    h2[name] = i
    dsucc = (t.success(h2) - base_succ) * 100 + t.human(name, i + 1)
    tick = t.tickets(name, held, i + 1)
    if policy == "glouton":
        return tick
    if policy == "prudent":
        return dsucc + tick / 100
    if policy == "mixte":
        return tick + TICKET_PER_POINT * dsucc
    if policy == "ligne":
        same = sum(R[h]["line"] == R[name]["line"] for h in held)
        return tick + TICKET_PER_POINT * dsucc + 4 * same
    raise ValueError(policy)


def line_of(cat_name, name):
    if cat_name == "plan":
        return LINE_OF_PLAN.get(name, R[name]["line"])
    return R[name]["line"]


def simulate(rows, runs, cat_name, policy, T, seed=1):
    cat = CATALOGUES[cat_name]
    rng = random.Random(seed)
    out = []
    offered = Counter()
    taken = Counter()
    for k in range(T):
        decor = rng.sample(QS, 3)
        run = runs[rng.randrange(len(runs))]
        t = Tournee(rows, run, decor, cat)
        pool = [n for n in cat["relics"] if not cat["decor_bag"] or R[n]["home"] in (None, *decor)]
        bag = []
        held = {}

        def draw(n):
            nonlocal bag
            res = []
            tries = 0
            while len(res) < n and tries < 4 * len(pool):
                tries += 1
                if not bag:
                    bag = [x for x in pool if x not in held]
                    rng.shuffle(bag)
                    if not bag:
                        break
                x = bag.pop()
                if x not in res and allowed(cat, x, held):
                    res.append(x)
            return res

        for i in range(7):
            base_succ = t.success(held)
            for kiosk in ([False, True] if i in (2, 5) else [False]):
                offer = draw(2)
                if not offer:
                    continue
                for x in offer:
                    offered[x] += 1
                vals = {x: value(t, x, held, i, policy, base_succ) for x in offer}
                if policy == "hasard":
                    choice = rng.choice(offer + ([] if kiosk else ["tickets"]))
                else:
                    best = max(offer, key=lambda x: vals[x])
                    floor = 0.0 if kiosk else (SAFE_TICKETS if policy in ("glouton", "mixte", "ligne") else BONUS_POINTS)
                    choice = best if vals[best] > floor else "tickets"
                if choice != "tickets":
                    held[choice] = i
                    taken[choice] += 1
                    base_succ = t.success(held)
        succ = t.success(held)
        lines = Counter(line_of(cat_name, h) for h in held if R[h]["kind"] != "marge")
        order = sorted(held, key=held.get)
        if lines:
            top = max(lines.values())
            main = next(line_of(cat_name, h) for h in order if R[h]["kind"] != "marge" and lines[line_of(cat_name, h)] == top)
        else:
            main = "aucune"
        build = frozenset(lines)
        out.append(dict(held=set(held), decor=set(decor), succ=succ, main=main, build=build, n=len(held)))
    return out, offered, taken


def jaccard_d(a, b):
    if not a and not b:
        return 0.0
    return 1 - len(a & b) / len(a | b)


def report(rows, T):
    runs = sorted({k[1] for k in rows})
    print(f"Modèle : {T} Tournées par catalogue et par politique, niveaux tirés parmi {len(runs)} runs mesurées.\n")
    print("| Catalogue | Politique | réussite | reliques tenues | D (main) | D < 0,25 | build dominant (runs gagnées) | "
          "même ensemble de lignes | lignes effectives | relique la plus prise quand proposée |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for cat_name in CATALOGUES:
        for policy in ("glouton", "prudent", "mixte", "ligne", "hasard"):
            res, offered, taken = simulate(rows, runs, cat_name, policy, T)
            d = [jaccard_d(res[k]["held"], res[k + 1]["held"]) for k in range(len(res) - 1)]
            w = Counter()
            wb = Counter()
            for x in res:
                w[x["main"]] += x["succ"]
                wb[x["build"]] += x["succ"]
            tot = sum(w.values())
            share = {k: v / tot for k, v in w.items()}
            dom = max(share, key=share.get)
            neff = 1 / sum(v * v for v in share.values())
            bshare = max(wb.values()) / tot
            rate = {x: taken[x] / offered[x] for x in offered if offered[x] >= 30}
            top = max(rate, key=rate.get)
            print(f"| {cat_name} | {policy} | {st.mean(x['succ'] for x in res):.1%} | "
                  f"{st.mean(x['n'] for x in res):.1f} | {st.mean(d):.2f} | {sum(v < 0.25 for v in d) / len(d):.0%} | "
                  f"{dom} {share[dom]:.0%} | {bshare:.0%} | {neff:.1f} | {top} {rate[top]:.0%} |")
    dd = []
    rng = random.Random(7)
    prev = set(rng.sample(QS, 3))
    for _ in range(T):
        cur = set(rng.sample(QS, 3))
        dd.append(jaccard_d(prev, cur))
        prev = cur
    print(f"\nD (décor), 3 quartiers parmi 6 : {st.mean(dd):.2f} ; même décor deux fois de suite : "
          f"{sum(v == 0 for v in dd) / len(dd):.1%} (calcul exact : 1/20 = 5,0 %).")


if __name__ == "__main__":
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if "--corresp-toutes" in sys.argv:
        CORRESP_LINES_ONLY = False
        print("Correspondance entre toutes les reliques qui paient au départ.")
    if "--garages-zone" in sys.argv:
        GARAGES_ZONE = True
        print("Garages réservés à la Zone d'activités : les tickets des voitures de garage ne comptent qu'en Zone.")
    rows = load(args[0])
    report(rows, int(args[1]) if len(args) > 1 else 2000)
