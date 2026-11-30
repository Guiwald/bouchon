"""Analyse des comptes écrits par examples/_etude_meta.rs.

Pour chaque niveau et variante : W victoires sur N parties de l'anticipateur. La probabilité qu'un
joueur échoue exactement f fois puis gagne est estimée par tirage sans remise dans l'urne des N
parties (estimateur sans biais de (1-p)^f p). Les niveaux sont indépendants : le produit reste
sans biais. La réussite de run est calculée exactement, run par run, puis moyennée.
"""
import csv, sys, math, random, collections

LEVELS = 8


def load(path):
    d = collections.defaultdict(dict)  # (center, run) -> {(level, variant): row}
    for r in csv.DictReader(open(path)):
        key = (float(r["center"]), int(r["run"]))
        d[key][(int(r["level"]), r["variant"])] = r
    return d


class Urn:
    __slots__ = ("w", "n")

    def __init__(self, w, n):
        self.w, self.n = w, n

    def p(self):
        return self.w / self.n

    def q(self, fmax):
        """q[f] = P(exactement f défaites puis une victoire), f = 0..fmax (sans remise)."""
        w, n = self.w, self.n
        l = n - w
        out = []
        lose = 1.0
        for f in range(fmax + 1):
            if f >= n:
                out.append(0.0)
                continue
            out.append(lose * w / (n - f))
            lose *= max(l - f, 0) / (n - f)
        return out


class Plug(Urn):
    """Estimateur « plug-in » (avec remise), pour mesurer le biais."""

    def q(self, fmax):
        p = self.w / self.n
        return [(1 - p) ** f * p for f in range(fmax + 1)]


def urn(rows, level, variant, bot="look", plug=False):
    r = rows[(level, variant)]
    cls = Plug if plug else Urn
    return cls(int(r[bot]), int(r["n"]))


def run_success(urns, h):
    """Réussite de run avec h défaites permises (points = h + 1)."""
    dist = [1.0] + [0.0] * h
    for u in urns:
        q = u.q(h)
        nd = [0.0] * (h + 1)
        for f0, pr in enumerate(dist):
            if pr == 0.0:
                continue
            for f in range(h + 1 - f0):
                nd[f0 + f] += pr * q[f]
        dist = nd
    return sum(dist)


def death_level(urns, h):
    """P(la run meurt au niveau i)."""
    dist = [1.0] + [0.0] * h
    out = []
    for u in urns:
        q = u.q(h)
        nd = [0.0] * (h + 1)
        for f0, pr in enumerate(dist):
            for f in range(h + 1 - f0):
                nd[f0 + f] += pr * q[f]
        out.append(sum(dist) - sum(nd))
        dist = nd
    return out


def run_tokens(urns, points, jokers, cap_per_level=False):
    """Machine à états à part : (points, jokers). Une défaite prend un joker s'il en reste (au plus
    un par niveau si cap_per_level), sinon un point ; à 0 point, la run est perdue."""
    states = {(points, jokers): 1.0}
    fmax = points + jokers
    for u in urns:
        q = u.q(fmax)
        new = collections.defaultdict(float)
        for (pt, jk), pr in states.items():
            alive = 0.0
            cur_pt, cur_jk, used = pt, jk, 0
            for f in range(fmax + 1):
                # f défaites déjà subies sur ce niveau, état (cur_pt, cur_jk) vivant
                new[(cur_pt, cur_jk)] += pr * q[f]
                alive += q[f]
                # défaite suivante
                if cur_jk > 0 and (not cap_per_level or used == 0):
                    cur_jk -= 1
                    used += 1
                else:
                    cur_pt -= 1
                if cur_pt == 0:
                    break
        states = new
    return sum(states.values())


def run_reactive_slot(base, slot, h):
    """Place de secours une fois par run, ouverte à la première défaite : les essais suivants de ce
    niveau se jouent avec une place de plus."""
    # état : (défaites, place utilisée)
    st = {(0, 0): 1.0}
    for b, s in zip(base, slot):
        qb, qs = b.q(h), s.q(h)
        p1 = b.w / b.n  # premier essai, une seule boule
        new = collections.defaultdict(float)
        for (f0, used), pr in st.items():
            if used:
                for f in range(h + 1 - f0):
                    new[(f0 + f, 1)] += pr * qb[f]
            else:
                new[(f0, 0)] += pr * p1
                if f0 + 1 <= h:
                    for g in range(h - f0):
                        new[(f0 + 1 + g, 1)] += pr * (1 - p1) * qs[g]
        st = new
    return sum(st.values())


def run_reactive_slot_tokens(base, slot, points, jokers):
    """Comme run_reactive_slot, avec jokers (défaites permises = points - 1 + jokers)."""
    return run_reactive_slot(base, slot, points - 1 + jokers)


def mc_run(urns, points, jokers, rng, sims):
    """Simulation directe : chaque essai tire une partie (sans remise) dans l'urne du niveau."""
    ok = 0
    for _ in range(sims):
        pt, jk = points, jokers
        alive = True
        for u in urns:
            w, n = u.w, u.n
            l = n - w
            while True:
                # tirage sans remise
                if rng.random() < w / (w + l):
                    break
                l -= 1
                if jk > 0:
                    jk -= 1
                else:
                    pt -= 1
                if pt == 0:
                    alive = False
                    break
            if not alive:
                break
        ok += alive
    return ok / sims


def mean_se(xs):
    n = len(xs)
    m = sum(xs) / n
    v = sum((x - m) ** 2 for x in xs) / (n - 1) if n > 1 else 0.0
    return m, math.sqrt(v / n)


def fmt(m, se=None, pct=True):
    if pct:
        s = f"{100*m:.1f} %"
        if se is not None:
            s += f" ± {100*se:.1f}"
        return s
    return f"{m:.3f}" + (f" ± {se:.3f}" if se is not None else "")


def run_lastpoint_slot(base, slot, h):
    """Place de secours une fois par run, ouverte quand il ne reste qu'un point : les essais
    restants de ce niveau se jouent avec une place de plus."""
    st = {(0, 0): 1.0}
    for b, s in zip(base, slot):
        qb, qs = b.q(h), s.q(h)
        new = collections.defaultdict(float)
        for (f0, used), pr in st.items():
            if used:
                for f in range(h + 1 - f0):
                    new[(f0 + f, 1)] += pr * qb[f]
                continue
            k = h - f0  # défaites encore permises avant le dernier point
            # victoire avant d'arriver au dernier point
            for j in range(k):
                new[(f0 + j, 0)] += pr * qb[j]
            # k défaites d'affilée avec l'urne de base, puis la place s'ouvre
            lose = 1.0
            w, n = b.w, b.n
            for t in range(k):
                lose *= max(n - w - t, 0) / (n - t)
            if k == 0:
                lose = 1.0
            new[(h, 1)] += pr * lose * qs[0]
        st = new
    return sum(st.values())
