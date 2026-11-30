import sys, itertools, functools
sys.path.insert(0,".")
sys.argv=['x','1.09','0.02']
import exact as E
def run_variant(name, slotfn, USE, BUY):
    @functools.lru_cache(None)
    def best_at(owned,a,rho=None):
        best=(0.0,())
        for c in E.sets.get(a,[]):
            eq=[x for x in E.PRIO if x in owned and USE.get(x,0)<=a]
            if 'S78' in eq and 'S8' in eq: eq.remove('S8')
            if 'Dep2' in eq and 'Dep' not in eq: eq.remove('Dep2')
            eq=tuple(eq[:slotfn(a,c)])
            s=E.success(c,eq,rho)
            if s>best[0]: best=(s,c)
        return best
    print("==",name)
    for rho,lab in ((None,'bot'),(0.6,'hum')):
        for i in (0,6,7,8):
            st=tuple(E.ORDER[:i]); row=[best_at(st,a,rho)[0] for a in range(11)]
            front=max([a for a in range(11) if row[a]>=0.62], default=0)
            bad=[(a,round(100*(row[a+1]-row[a]),1)) for a in range(10) if row[a+1] >= row[a]-0.015]
            print(f" {lab} {i} "," ".join(f"{100*x:4.1f}" for x in row)," front A%d"%front," plates/montantes:",bad)
    return best_at
run_variant("A: 2 +A3 +A6, USE S78 A3 Dep2 A4", lambda a,c: 2+(a>=3)+(a>=6), {'S78':3,'Dep2':4},{})
run_variant("B: 2 + 1 par panneau (max 2), USE S78 A3 Dep2 A4", lambda a,c: 2+min(2,len(c)), {'S78':3,'Dep2':4},{})
run_variant("C: 2 + 1 par panneau (max 2), USE S78 A4 Dep2 A6", lambda a,c: 2+min(2,len(c)), {'S78':4,'Dep2':6},{})
run_variant("D: 2 +A2 +A5, USE S78 A4 Dep2 A7", lambda a,c: 2+(a>=2)+(a>=5), {'S78':4,'Dep2':7},{})
