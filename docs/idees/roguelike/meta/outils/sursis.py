import sys, collections, math
sys.path.insert(0, '.')
from analyse import load, urn, run_success, mean_se

d = load('base.csv')
keys = sorted(k for k in d if k[0] == 0.75)
print("runs:", len(keys))

def run_sursis(base, h, start, ns=1, slot=None, deps=0):
    """h defeats allowed via points; ns sursis tokens usable on defeats at level index >= start;
    deps dépanneuses: after a defeat on a level, if a dépanneuse remains, remaining tries of
    this level use the +1 place urn. State: (defeats used, sursis left, deps left)."""
    st = {(0, ns, deps): 1.0}
    for i, b in enumerate(base):
        new = collections.defaultdict(float)
        for (f0, s0, d0), pr in st.items():
            # simulate tries on level i: urn draws without replacement; when dépanneuse used, switch urn
            # we handle with recursion over (losses so far on level, using_slot, f, s, d, prob)
            stack = [(0, False, f0, s0, d0, pr, b.w, b.n)]
            while stack:
                k, using, f, s, dd, p, w, n = stack.pop()
                if n <= 0 or w <= 0:
                    # cannot win from this urn state (all losses) -> treat as certain loss path continues
                    pw = 0.0
                else:
                    pw = w / n
                if pw > 0:
                    new[(f, s, dd)] += p * pw
                pl = 1 - pw
                if pl <= 0:
                    continue
                # a loss occurs
                if s > 0 and i >= start:
                    s2, f2 = s - 1, f
                elif f < h:
                    s2, f2 = s, f + 1
                else:
                    continue  # run dies
                # next urn
                if using:
                    w2, n2 = w, n - 1
                    stack.append((k+1, True, f2, s2, dd, p*pl, w2, n2))
                elif dd > 0 and slot is not None:
                    su = slot[i]
                    stack.append((k+1, True, f2, s2, dd-1, p*pl, su.w, su.n))
                else:
                    stack.append((k+1, False, f2, s2, dd, p*pl, w, n-1))
        st = new
    return sum(st.values())

res = collections.defaultdict(list)
for k in keys:
    rows = d[k]
    base = [urn(rows, i, 'base') for i in range(8)]
    slot = [urn(rows, i, 'slot') for i in range(8)]
    b = run_success(base, 2)
    res['base3'].append(b)
    res['base4'].append(run_success(base, 3))
    res['check_sursis_none'].append(run_sursis(base, 2, 99, 0))
    res['sursis_full_from1'].append(run_sursis(base, 2, 0, 1))
    res['sursisI_7_8'].append(run_sursis(base, 2, 6, 1))
    res['sursisII_4_8'].append(run_sursis(base, 2, 3, 1))
    res['dep1'].append(run_sursis(base, 2, 99, 0, slot, 1))
    res['dep2'].append(run_sursis(base, 2, 99, 0, slot, 2))
    res['sI_dep1'].append(run_sursis(base, 2, 6, 1, slot, 1))
    res['sII_dep1'].append(run_sursis(base, 2, 3, 1, slot, 1))
    res['sII_dep2'].append(run_sursis(base, 2, 3, 1, slot, 2))
    res['4pts_dep1'].append(run_sursis(base, 3, 99, 0, slot, 1))
    res['4pts'].append(run_success(base,3))

base_m = mean_se(res['base3'])[0]
for name, xs in res.items():
    m, se = mean_se(xs)
    diffs = [x - y for x, y in zip(xs, res['base3'])]
    dm, dse = mean_se(diffs)
    print(f"{name:20s} {100*m:5.1f} %  gain {100*dm:+5.1f} ± {100*dse:.1f}")
