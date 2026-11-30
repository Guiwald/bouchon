import sys; sys.path.insert(0, ".")
import collections
from analyse import load, urn, run_success, mean_se
from sursislib import run_sursis
d = load('sweep.csv')
centers = sorted(set(k[0] for k in d))
for c in centers:
    keys = [k for k in d if k[0]==c]
    acc = collections.defaultdict(list)
    for k in keys:
        rows = d[k]
        base = [urn(rows,i,'base') for i in range(8)]
        slot = [urn(rows,i,'slot') for i in range(8)]
        acc['base'].append(run_success(base,2))
        acc['SI'].append(run_sursis(base,2,6,1))
        acc['Dep1'].append(run_sursis(base,2,99,0,slot,1))
        acc['SI+Dep1'].append(run_sursis(base,2,6,1,slot,1))
        acc['SII+Dep2'].append(run_sursis(base,2,3,1,slot,2))
        acc['4pts'].append(run_success(base,3))
    print(f"c={c:.2f} n={len(keys)} " + "  ".join(f"{n}={100*mean_se(v)[0]:.1f}" for n,v in acc.items()))
