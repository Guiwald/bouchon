import sys; sys.path.insert(0, ".")
import collections
from analyse import load, urn, mean_se, run_success
from sursislib import run_sursis
base_d = load('base.csv'); sw = load('sweep.csv')
def get(c, r):
    return base_d[(0.75, r)] if abs(c-0.75)<1e-9 else sw[(c, r)]
PIC = {2,5,7}
def levels(r, emb):
    rb, rl = get(0.75, r), get(0.65, r)
    B=[];S=[]
    for i in range(8):
        rows = rl if (emb and i not in PIC) else rb
        B.append(urn(rows,i,'base')); S.append(urn(rows,i,'slot'))
    return B,S
combos = {'rien':(None,0),'Dep1':(None,1),'S8':(7,0),'S6-8':(5,0),'S78':(6,0),'Dep1+S8':(7,1),'Dep1+Dep2':(None,2),'Dep1+Dep2+S8':(7,2),'Dep1+S78':(6,1)}
# 1000 runs base only
acc=collections.defaultdict(list)
for r in range(1000):
    rows=base_d[(0.75,r)]
    B=[urn(rows,i,'base') for i in range(8)]; S=[urn(rows,i,'slot') for i in range(8)]
    for n,(st,dp) in combos.items():
        acc[n].append(run_sursis(B,2,st if st is not None else 99,1 if st is not None else 0,S,dp))
b=acc['rien']
print("1000 runs, base 0.70-0.80:")
for n,v in acc.items():
    d=[x-y for x,y in zip(v,b)]; m,se=mean_se(d)
    print(f"  {n:14s} {100*mean_se(v)[0]:5.1f}%  gain {100*m:+5.1f} ± {100*se:.1f}")
runs=[r for r in range(400) if (0.65,r) in sw]
panels={'A0':(False,2),'Emb':(True,2),'PC':(False,1),'Emb+PC':(True,1)}
res=collections.defaultdict(list)
for r in runs:
    for pn,(emb,h) in panels.items():
        B,S=levels(r,emb)
        for n,(st,dp) in combos.items():
            res[(pn,n)].append(run_sursis(B,h,st if st is not None else 99,1 if st is not None else 0,S,dp))
print("400 paired runs:")
print(" ".ljust(15)+"".join(p.rjust(9) for p in panels))
for n in combos:
    print(n.ljust(15)+"".join(f"{100*mean_se(res[(p,n)])[0]:9.1f}" for p in panels))
