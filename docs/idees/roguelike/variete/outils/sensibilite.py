import sys, statistics as st
from collections import Counter
sys.path.insert(0, sys.argv[2])
import modele_variete as m
m.GARAGES_ZONE = True
rows = m.load(sys.argv[1])
runs = sorted({k[1] for k in rows})
def go(label):
    for cat in ("plan", "lignes, décor, une marge"):
        for pol in ("glouton", "mixte", "prudent"):
            res, off, tak = m.simulate(rows, runs, cat, pol, 1000)
            d = [m.jaccard_d(res[k]["held"], res[k+1]["held"]) for k in range(len(res)-1)]
            wb = Counter(); 
            for x in res: wb[x["build"]] += x["succ"]
            tot = sum(wb.values())
            print(f"| {label} | {cat} | {pol} | {st.mean(x['succ'] for x in res):.1%} | {st.mean(d):.2f} | {sum(v<0.25 for v in d)/len(d):.0%} | {max(wb.values())/tot:.0%} |")
print("| Réglage | Catalogue | Politique | réussite | D (main) | D < 0,25 | même ensemble de lignes |")
print("|---|---|---|---|---|---|---|")
for cs in (0.10, 0.30):
    m.CASCADE_SHARE = cs; go(f"cascades {cs:.2f}")
m.CASCADE_SHARE = 0.20
for k in list(m.R):
    if m.R[k]["human"] is not None: m.R[k]["human"] *= 2
go("outils ×2")
for k in list(m.R):
    if m.R[k]["human"] is not None: m.R[k]["human"] = 0.0
go("outils à 0")
