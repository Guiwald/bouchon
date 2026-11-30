import sys; sys.path.insert(0, ".")
import collections
from analyse import load, urn, mean_se
from sursislib import run_sursis
base_d = load('base.csv'); sw = load('sweep.csv')
def get(c, r):
    if abs(c-0.75) < 1e-9: return base_d[(0.75, r)]
    return sw[(c, r)]
runs = [r for r in range(400) if (0.65, r) in sw and (0.75, r) in base_d]
print("paired runs:", len(runs))
PIC = {2, 5, 7}  # levels 3, 6, 8 (0-based)
combos = {  # name: (weight, sursis_start or None, deps)
 'rien': (0, None, 0), 'Dep1': (1, None, 1), 'SI': (2, 6, 0), 'Dep1+2': (2, None, 2),
 'SI+Dep1': (3, 6, 1), 'SII': (4, 3, 0), 'SI+Dep2': (4, 6, 2), 'SII+Dep1': (5, 3, 1), 'SII+Dep2': (6, 3, 2)}
def levels(r, emb, low=0.65):
    rows_b = get(0.75, r); rows_l = get(low, r)
    B, S = [], []
    for i in range(8):
        rows = rows_l if (emb and i not in PIC) else rows_b
        B.append(urn(rows, i, 'base')); S.append(urn(rows, i, 'slot'))
    return B, S
panels = {'A0': (False, 2), 'Emb(2)': (True, 2), 'PC(2)': (False, 1), 'Emb+PC(4)': (True, 1)}
res = collections.defaultdict(list)
for r in runs:
    for pn, (emb, h) in panels.items():
        B, S = levels(r, emb)
        for cn, (w, st, dp) in combos.items():
            res[(pn, cn)].append(run_sursis(B, h, st if st is not None else 99, 1 if st is not None else 0, S, dp))
print("panel".ljust(11), " ".join(c.rjust(9) for c in combos))
for pn in panels:
    print(pn.ljust(11), " ".join(f"{100*mean_se(res[(pn,c)])[0]:9.1f}" for c in combos))
# best by charge
def best(pn, charge):
    cands = [(mean_se(res[(pn,c)])[0], c) for c,(w,_,_) in combos.items() if w <= charge]
    return max(cands)
print()
for pn, A in [('A0',0), ('Emb(2)',2), ('PC(2)',2), ('Emb+PC(4)',4)]:
    for base_charge in (2, 4):
        b = best(pn, base_charge + A)
        print(f"{pn:10s} charge {base_charge}+{A}={base_charge+A}: best {b[1]:9s} {100*b[0]:.1f}")
