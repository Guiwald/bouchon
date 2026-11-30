import sys, random, collections, statistics
sys.path.insert(0, sys.path[0])
from analyse import *

D = sys.argv[1]
L = range(LEVELS)


def U(rows, v, bot="look"):
    return [urn(rows, i, v, bot) for i in L]


def stat(runs, f):
    return mean_se([f(rows) for rows in runs])


def paired(runs, f, g):
    return mean_se([f(r) - g(r) for r in runs])


def oracle_idx(rows):
    """Niveau le plus dur d'après une mesure à part (40 parties) ; à égalité, le plus tardif."""
    vals = [(urn(rows, i, "sel").p(), -i) for i in L]
    return -min(vals)[1]


TAU = 0.65


def seen_idx(rows, tau=None):
    """Politique « à vue » : le joueur voit chaque niveau à son tour (mesure à part, 40 parties) et
    ouvre la place sur le premier qui lui semble dur (sous le seuil) ; sinon sur le dernier."""
    tau = TAU if tau is None else tau
    for i in L:
        if urn(rows, i, "sel").p() < tau:
            return i
    return LEVELS - 1


def replace(base, i, u):
    b = list(base)
    b[i] = u
    return b


def at_random_pos(rows, basev, altv, h, bot="look"):
    base = U(rows, basev, bot)
    alts = U(rows, altv, bot)
    return sum(run_success(replace(base, i, alts[i]), h) for i in L) / LEVELS


# Méta définies avant le calcul
def meta_moyenne(rows):
    # 4 points + 1 joker + place de secours une fois par run (ouverte à la première défaite)
    return run_reactive_slot(U(rows, "base"), U(rows, "slot"), 3 - 1 + 1 + 1)


def meta_pleine(rows):
    # 5 points + 2 jokers + place de secours sur tous les niveaux + une couleur de moins sur un niveau
    return at_random_pos(rows, "slot", "altslot", 5 - 1 + 2)


def section(t):
    print(f"\n## {t}\n")


def base_report(path, label):
    data = load(path)
    runs = [data[k] for k in sorted(data)]
    R = len(runs)
    section(f"{label} : {R} runs")
    variants = sorted({v for rows in runs for (_, v) in rows})
    # preuve
    bad = collections.Counter()
    stages = collections.Counter()
    pen = collections.Counter()
    tot = collections.Counter()
    gms = collections.defaultdict(list)
    for rows in runs:
        for (i, v), r in rows.items():
            tot[v] += 1
            if r["solvable"] != "1":
                bad[v] += 1
            stages[(v, r["stage"])] += 1
            if float(r["penalty"]) > 0:
                pen[v] += 1
            if v in ("base", "alt", "c1", "b1"):
                gms[v].append(float(r["gen_ms"]))
    print("preuve (solvable != 1) :", dict(bad), "sur", dict(tot))
    print("étapes :", dict(stages))
    print("pénalité > 0 :", {v: f"{100*pen[v]/tot[v]:.0f} %" for v in pen})
    for v, xs in gms.items():
        xs.sort()
        print(f"génération {v}: p50 {xs[len(xs)//2]:.1f} ms, p95 {xs[int(len(xs)*.95)]:.1f}, max {xs[-1]:.1f} (en parallèle sur 10 fils)")
    # par niveau
    print("\nniveau | n | couleurs dem./obt. | garages dem./obt. | véhicules | " + " | ".join(variants) + " | glouton base | glouton +1")
    for i in L:
        r0 = runs[0][(i, "base")]
        cols = statistics.mean(int(rows[(i, "base")]["colors_got"]) for rows in runs)
        gar = statistics.mean(int(rows[(i, "base")]["garages_got"]) for rows in runs)
        veh = statistics.mean(int(rows[(i, "base")]["vehicles"]) for rows in runs)
        ps = [statistics.mean(urn(rows, i, v).p() for rows in runs) for v in variants]
        gb = statistics.mean(urn(rows, i, "base", "greedy").p() for rows in runs)
        gs = statistics.mean(urn(rows, i, "slot", "greedy").p() for rows in runs)
        print(f"{i+1} | {r0['colors_req']} / {cols:.2f} | {r0['garages_req']} / {gar:.2f} | {veh:.1f} | " + " | ".join(f"{p:.3f}" for p in ps) + f" | {gb:.3f} | {gs:.3f}")
    allp = [urn(rows, i, "base").p() for rows in runs for i in L]
    print("base, tous niveaux : moyenne %.3f, médiane %.3f" % (statistics.mean(allp), statistics.median(allp)))
    for lo, hi in ((0.70, 0.80), (0.65, 0.85)):
        print(f"  part dans [{lo}, {hi}] : {100*sum(lo <= p <= hi for p in allp)/len(allp):.0f} %")
    print("  part < 0.6 : %.0f %%, > 0.9 : %.0f %%" % (100 * sum(p < 0.6 for p in allp) / len(allp), 100 * sum(p > 0.9 for p in allp) / len(allp)))
    for v in variants:
        if v in ("base", "sel"):
            continue
        m, se = paired(runs, lambda rows: sum(urn(rows, i, v).p() for i in L) / LEVELS, lambda rows: sum(urn(rows, i, "base").p() for i in L) / LEVELS)
        print(f"  Δp moyen {v} - base : {m:+.3f} ± {se:.3f}")
    return runs


def run_table(runs):
    print("\npoints | défaites permises | anticipateur | glouton | anticipateur plug-in (biais)")
    for pts in range(1, 6):
        h = pts - 1
        m, se = stat(runs, lambda rows: run_success(U(rows, "base"), h))
        g, gse = stat(runs, lambda rows: run_success(U(rows, "base", "greedy"), h))
        pl, _ = stat(runs, lambda rows: run_success([urn(rows, i, "base", plug=True) for i in L], h))
        print(f"{pts} | {h} | {fmt(m, se)} | {fmt(g, gse)} | {fmt(pl)} ({100*(pl-m):+.1f})")
    # où meurt la run
    dl = [0.0] * LEVELS
    for rows in runs:
        for i, x in enumerate(death_level(U(rows, "base"), 2)):
            dl[i] += x / len(runs)
    print("mort au niveau i (3 points) :", " ".join(f"{100*x:.1f}" for x in dl), " total %.1f" % (100 * sum(dl)))


def mc_check(runs, k=200, sims=2000):
    rng = random.Random(12345)
    sub = runs[:k]
    for pts, jk in ((3, 0), (5, 0), (3, 2)):
        mc = statistics.mean(mc_run(U(rows, "base"), pts, jk, rng, sims) for rows in sub)
        ex = statistics.mean(run_tokens(U(rows, "base"), pts, jk) for rows in sub)
        print(f"MC {pts} pts + {jk} jokers sur {k} runs × {sims} : {100*mc:.1f} % ; calcul exact {100*ex:.1f} %")


def slot_table(runs):
    print("\npoints | sans | place sur tous | une fois : oracle (le plus dur) | une fois : à vue (seuil %.2f) | une fois : au dernier point | une fois : à la 1re défaite | une fois : dernier niveau" % TAU)
    out = {}
    for pts in (3, 4, 5):
        h = pts - 1
        f0 = lambda rows: run_success(U(rows, "base"), h)
        fa = lambda rows: run_success(U(rows, "slot"), h)
        fo = lambda rows: run_success(replace(U(rows, "base"), oracle_idx(rows), urn(rows, oracle_idx(rows), "slot")), h)
        fr = lambda rows: run_reactive_slot(U(rows, "base"), U(rows, "slot"), h)
        fl = lambda rows: run_success(replace(U(rows, "base"), 7, urn(rows, 7, "slot")), h)
        fp = lambda rows: run_lastpoint_slot(U(rows, "base"), U(rows, "slot"), h)
        fv = lambda rows: run_success(replace(U(rows, "base"), seen_idx(rows), urn(rows, seen_idx(rows), "slot")), h)
        b, bse = stat(runs, f0)
        cells = [fmt(b, bse)]
        for f in (fa, fo, fv, fp, fr, fl):
            m, se = stat(runs, f)
            d, dse = paired(runs, f, f0)
            cells.append(f"{fmt(m)} ({100*d:+.1f} ± {100*dse:.1f})")
        print(f"{pts} | " + " | ".join(cells))


def color_table(runs):
    print("\nvariante | un niveau au hasard | tous les niveaux   (3 points)")
    h = 2
    f0 = lambda rows: run_success(U(rows, "base"), h)
    for v, name in (("alt", "−1 couleur, bande +0,1"), ("c1", "−1 couleur, même bande"), ("b1", "bande +0,1 seule")):
        fr = lambda rows: at_random_pos(rows, "base", v, h)
        fa = lambda rows: run_success(U(rows, v), h)
        cells = []
        for f in (fr, fa):
            m, se = stat(runs, f)
            d, dse = paired(runs, f, f0)
            cells.append(f"{fmt(m)} ({100*d:+.1f} ± {100*dse:.1f})")
        print(f"{name} | " + " | ".join(cells))
    print("−1 couleur, bande +0,1, à une position fixe (3 points) :")
    for i in L:
        f = lambda rows: run_success(replace(U(rows, "base"), i, urn(rows, i, "alt")), h)
        d, dse = paired(runs, f, f0)
        dp, dpse = paired(runs, lambda rows: urn(rows, i, "alt").p(), lambda rows: urn(rows, i, "base").p())
        print(f"  niveau {i+1} : run {100*d:+.1f} ± {100*dse:.1f} ; p {dp:+.3f} ± {dpse:.3f}")


def joker_table(runs):
    print("\nconfiguration | réussite | écart à la ligne de référence")
    rows_def = [
        ("4 points", lambda rows: run_success(U(rows, "base"), 3), None),
        ("3 points + 1 joker", lambda rows: run_tokens(U(rows, "base"), 3, 1), 0),
        ("5 points", lambda rows: run_success(U(rows, "base"), 4), None),
        ("3 points + 2 jokers", lambda rows: run_tokens(U(rows, "base"), 3, 2), 2),
        ("3 points + 2 jokers, un par niveau au plus", lambda rows: run_tokens(U(rows, "base"), 3, 2, True), 2),
        ("5 points (machine à états)", lambda rows: run_tokens(U(rows, "base"), 5, 0), 2),
    ]
    for name, f, ref in rows_def:
        m, se = stat(runs, f)
        if ref is None:
            print(f"{name} | {fmt(m, se)} | réf.")
        else:
            d, dse = paired(runs, f, rows_def[ref][1])
            print(f"{name} | {fmt(m, se)} | {100*d:+.2f} ± {100*dse:.2f} vs {rows_def[ref][0]}")


def cumul_table(runs):
    print("\npile | réussite | gain sur la ligne précédente")
    stacks = [
        ("base : 3 points", lambda rows: run_success(U(rows, "base"), 2)),
        ("+1 point (4)", lambda rows: run_success(U(rows, "base"), 3)),
        ("+1 joker (≡ 5 points)", lambda rows: run_success(U(rows, "base"), 4)),
        ("+ place de secours une fois (1re défaite) = MÉTA MOYENNE", meta_moyenne),
        ("+1 point (5) +1 joker (2)", lambda rows: run_reactive_slot(U(rows, "base"), U(rows, "slot"), 6)),
        ("place de secours sur tous les niveaux", lambda rows: run_success(U(rows, "slot"), 6)),
        ("+ une couleur de moins sur un niveau = MÉTA PLEINE", meta_pleine),
    ]
    prev = None
    for name, f in stacks:
        m, se = stat(runs, f)
        if prev is None:
            print(f"{name} | {fmt(m, se)} | –")
        else:
            d, dse = paired(runs, f, prev)
            print(f"{name} | {fmt(m, se)} | {100*d:+.1f} ± {100*dse:.1f}")
        prev = f
    # valeur marginale de chaque amélioration retirée de la méta pleine
    print("\nméta pleine moins une amélioration | réussite | perte")
    full = meta_pleine
    minus = [
        ("sans le 5e point (4 points + 2 jokers)", lambda rows: at_random_pos(rows, "slot", "altslot", 5)),
        ("sans les 2 jokers", lambda rows: at_random_pos(rows, "slot", "altslot", 4)),
        ("place une fois (1re défaite) au lieu de tous", lambda rows: sum(run_reactive_slot(replace(U(rows, "base"), i, urn(rows, i, "alt")), replace(U(rows, "slot"), i, urn(rows, i, "altslot")), 6) for i in L) / LEVELS),
        ("sans place de secours", lambda rows: at_random_pos(rows, "base", "alt", 6)),
        ("sans la couleur de moins", lambda rows: run_success(U(rows, "slot"), 6)),
    ]
    for name, f in minus:
        m, se = stat(runs, f)
        d, dse = paired(runs, full, f)
        print(f"{name} | {fmt(m, se)} | {100*d:.1f} ± {100*dse:.1f}")
    print("\nchaque amélioration seule, sur la base (3 points) :")
    f0 = lambda rows: run_success(U(rows, "base"), 2)
    alone = [
        ("+1 point", lambda rows: run_success(U(rows, "base"), 3)),
        ("+2 points", lambda rows: run_success(U(rows, "base"), 4)),
        ("1 joker", lambda rows: run_tokens(U(rows, "base"), 3, 1)),
        ("2 jokers", lambda rows: run_tokens(U(rows, "base"), 3, 2)),
        ("place une fois (1re défaite)", lambda rows: run_reactive_slot(U(rows, "base"), U(rows, "slot"), 2)),
        ("place une fois (oracle)", lambda rows: run_success(replace(U(rows, "base"), oracle_idx(rows), urn(rows, oracle_idx(rows), "slot")), 2)),
        ("place sur tous les niveaux", lambda rows: run_success(U(rows, "slot"), 2)),
        ("une couleur de moins (bande +0,1), un niveau", lambda rows: at_random_pos(rows, "base", "alt", 2)),
    ]
    for name, f in alone:
        m, se = stat(runs, f)
        d, dse = paired(runs, f, f0)
        print(f"{name} | {fmt(m)} | {100*d:+.1f} ± {100*dse:.1f}")
    print("\nméta moyenne et pleine, glouton :")
    for name, f in (
        ("base", lambda rows: run_success(U(rows, "base", "greedy"), 2)),
        ("5 points", lambda rows: run_success(U(rows, "base", "greedy"), 4)),
        ("méta moyenne", lambda rows: run_reactive_slot(U(rows, "base", "greedy"), U(rows, "slot", "greedy"), 4)),
        ("méta pleine", lambda rows: at_random_pos(rows, "slot", "altslot", 6, "greedy")),
    ):
        m, se = stat(runs, f)
        print(f"glouton {name} | {fmt(m, se)}")


def sweep(paths):
    by_c = collections.defaultdict(list)
    for p in paths:
        data = load(p)
        for (c, r), rows in data.items():
            if c == 0.75 and r >= 400:
                continue
            by_c[c].append(rows)
    cs = sorted(by_c)
    print("\ncentre | bande | runs | p moyen | p médian | part p<0,6 | p +1 place | p −1 couleur bande +0,1 | preuve | glouton p | glouton run 3 pts")
    for c in cs:
        runs = by_c[c]
        ps = [urn(rows, i, "base").p() for rows in runs for i in L]
        pslot = statistics.mean(urn(rows, i, "slot").p() for rows in runs for i in L)
        palt = statistics.mean(urn(rows, i, "alt").p() for rows in runs for i in L)
        bad = sum(r["solvable"] != "1" or r["stage"] == "3" for rows in runs for r in rows.values())
        gp = statistics.mean(urn(rows, i, "base", "greedy").p() for rows in runs for i in L)
        g = stat(runs, lambda rows: run_success(U(rows, "base", "greedy"), 2))
        print(f"{c:.2f} | {max(c-0.05,0):.2f}–{min(c+0.05,1):.2f} | {len(runs)} | {statistics.mean(ps):.3f} | {statistics.median(ps):.3f} | {100*sum(p<0.6 for p in ps)/len(ps):.0f} % | {pslot:.3f} | {palt:.3f} | {bad} | {gp:.3f} | {fmt(*g)}")
    cols = [
        ("3 pts", lambda rows: run_success(U(rows, "base"), 2)),
        ("4 pts", lambda rows: run_success(U(rows, "base"), 3)),
        ("5 pts", lambda rows: run_success(U(rows, "base"), 4)),
        ("7 pts (5 + 2 jokers)", lambda rows: run_success(U(rows, "base"), 6)),
        ("3 pts + place au dernier point", lambda rows: run_lastpoint_slot(U(rows, "base"), U(rows, "slot"), 2)),
        ("3 pts + place partout", lambda rows: run_success(U(rows, "slot"), 2)),
        ("méta moyenne", meta_moyenne),
        ("méta pleine", meta_pleine),
    ]
    print("\ncentre | " + " | ".join(n for n, _ in cols))
    res = []
    for c in cs:
        runs = by_c[c]
        pm = statistics.mean(urn(rows, i, "base").p() for rows in runs for i in L)
        vals = [stat(runs, f) for _, f in cols]
        res.append((c, pm, [v[0] for v in vals]))
        print(f"{c:.2f} | " + " | ".join(fmt(*v) for v in vals))
    print("\ncible | " + " | ".join(n for n, _ in cols) + "   (centre de bande ; p moyen obtenu)")
    for t in (1 / 3, 1 / 2, 2 / 3, 4 / 5):
        cells = []
        for k in range(len(cols)):
            found = None
            for a, b in zip(res, res[1:]):
                ya, yb = a[2][k], b[2][k]
                if (ya - t) * (yb - t) <= 0 and ya != yb:
                    x = (t - ya) / (yb - ya)
                    found = (a[0] + x * (b[0] - a[0]), a[1] + x * (b[1] - a[1]))
                    break
            if found is None:
                ys = [r[2][k] for r in res]
                cells.append(f"hors grille ({100*min(ys):.0f}–{100*max(ys):.0f} %)")
            else:
                cells.append(f"{found[0]:.2f} ; {found[1]:.2f}")
        print(f"{100*t:.0f} % | " + " | ".join(cells))


def map_check(path_map, base_runs):
    data = load(path_map)
    runs = [data[k] for k in sorted(data)]
    R = len(runs)
    ref = base_runs[:R]
    print(f"\ndécalage 6+5i ({R} runs) contre 7+5i (mêmes graines, {R} premiers runs)")
    for name, rr in (("6+5i", runs), ("7+5i", ref)):
        p = statistics.mean(urn(rows, i, "base").p() for rows in rr for i in L)
        ps = statistics.mean(urn(rows, i, "slot").p() for rows in rr for i in L)
        b = stat(rr, lambda rows: run_success(U(rows, "base"), 2))
        s = stat(rr, lambda rows: run_success(U(rows, "slot"), 2))
        cols = statistics.mean(int(rows[(i, "base")]["colors_got"]) for rows in rr for i in L)
        veh = statistics.mean(int(rows[(i, "base")]["vehicles"]) for rows in rr for i in L)
        print(f"{name} | couleurs {cols:.2f} | véhicules {veh:.1f} | p {p:.3f} | p +1 place {ps:.3f} | run 3 pts {fmt(*b)} | run +1 place partout {fmt(*s)}")


if __name__ == "__main__":
    what = sys.argv[2:]
    if "base" in what:
        runs = base_report(f"{D}/base.csv", "Base, bande 0,70–0,80, n = 7 + 5i")
        run_table(runs)
        mc_check(runs)
        slot_table(runs)
        color_table(runs)
        joker_table(runs)
        cumul_table(runs)
        if "map" in what:
            map_check(f"{D}/map6.csv", runs)
    if "sweep" in what:
        sweep([f"{D}/base.csv", f"{D}/sweep.csv"])
