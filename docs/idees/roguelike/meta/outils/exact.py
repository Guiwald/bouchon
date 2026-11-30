import itertools, functools, sys
P0 = 0.7023
PANELS = {'Emb':2, 'PC':3, 'Tra':3, 'KC':1, 'Cor':1}
KC_MULT = float(sys.argv[1]) if len(sys.argv)>1 else 1.09
COR_DP = float(sys.argv[2]) if len(sys.argv)>2 else 0.02
def level_params(panels):
    ps=[P0]*8; fm=[1.0]*8
    if 'Emb' in panels:
        for i in (0,1,3,4,6): ps[i]-=0.07
    if 'Cor' in panels: ps=[p-COR_DP for p in ps]
    if 'Tra' in panels:
        for i in (1,4,6): fm[i]*=1.68
    if 'KC' in panels: fm=[f*KC_MULT for f in fm]
    return tuple(min(1.0,(1-p)*f) for p,f in zip(ps,fm))  # failure probs
def success(panels, equip, rho=None):
    fails = level_params(panels)
    k = 2 - (1 if 'PC' in panels else 0)
    deps = ('Dep' in equip) + ('Dep2' in equip)
    s_on = 1 if ('S8' in equip or 'S78' in equip) else 0
    s_from = 6 if 'S78' in equip else 7
    fm = (0.98 if 'Masc' in equip else 1.0) * (0.99 if 'Det' in equip else 1.0)
    extras = [x for x in ('FdR','KdO') if x in equip]
    @functools.lru_cache(None)
    def f(i, r, a, t, pl, d, s, don, retry):
        if i == 8: return 1.0
        q = fails[i]*fm*(0.45 if don else 1.0)*(rho if (rho and retry) else 1.0)
        win = (1-q)*f(i+1, r, a, t, pl, d, s, False, False)
        # losing game: rescue chain
        tot = 0.0
        def after_rescue(a2, t2, pl2, prob_reach):
            return prob_reach
        # enumerate rescue outcomes
        outcomes = []  # (prob, saved, a, t, pl)
        pa = 1.0; a2, t2, pl2 = a, t, pl
        if a2 > 0:
            outcomes.append((pa*0.15, True, a2-1, t2, pl2)); pa *= 0.85; a2 -= 1
        if t2 > 0:
            outcomes.append((pa*0.15, True, a2, t2-1, pl2)); pa *= 0.85; t2 -= 1
        if pl2 > 0:
            outcomes.append((pa*0.40, True, a2, t2, pl2-1)); pa *= 0.60; pl2 -= 1
        outcomes.append((pa, False, a2, t2, pl2))
        for pr, saved, a3, t3, pl3 in outcomes:
            if saved:
                tot += pr*f(i+1, r, a3, t3, pl3, d, s, False, False)
            else:
                if s > 0 and i >= s_from: r2, s2 = r, s-1
                elif r > 0: r2, s2 = r-1, s
                else: continue
                d2, don2 = (d-1, True) if (d > 0 and not don) else (d, don)
                tot += pr*f(i, r2, a3, t3, pl3, d2, s2, don2, True)
        return win + q*tot
    res = 0.0
    n = len(extras)
    for mask in range(1<<n):
        pr = 1.0; extra = 0
        for j in range(n):
            if mask>>j & 1: pr *= 0.7; extra += 1
            else: pr *= 0.3
        res += pr * f(0, k, 2+extra, 1, 1, deps, s_on, False, False)
    return res
sets={}
for r in range(0,6):
    for c in itertools.combinations(PANELS,r):
        sets.setdefault(sum(PANELS[x] for x in c),[]).append(c)
USE={'S78':3,'Dep2':4}      # usage gate (affluence of the run)
BUY={'S78':2,'Dep2':3}      # purchase gate (galon)
PRIO=['S78','Dep2','Dep','S8','KdO','FdR','Masc','Det']
ORDER=['Dep','Det','FdR','KdO','Masc','S8','S78','Dep2']
def slots(a): return 2+(a>=3)+(a>=6)
def equip_for(owned,a):
    eq=[x for x in PRIO if x in owned and USE.get(x,0)<=a]
    if 'S78' in eq and 'S8' in eq: eq.remove('S8')
    if 'Dep2' in eq and 'Dep' not in eq: eq.remove('Dep2')
    return tuple(eq[:slots(a)])
@functools.lru_cache(None)
def best_at(owned,a,rho=None):
    best=(0.0,())
    for c in sets.get(a,[]):
        s=success(c,equip_for(owned,a),rho)
        if s>best[0]: best=(s,c)
    return best
if __name__=='__main__':
    b=success((),())
    print(f"base {100*b:.2f}; KC={KC_MULT} Cor={COR_DP}")
    for pn in PANELS: print(f"  {pn}: {100*(success((pn,),())-b):+.1f}")
    for e in ['Dep','S8','S78','FdR','KdO','Masc','Det']:
        print(f"  {e}: {100*(success((),(e,))-b):+.1f}", end='')
    print(f"  Dep+Dep2: {100*(success((),('Dep','Dep2'))-b):+.1f}  Dep+S8: {100*(success((),('Dep','S8'))-b):+.1f}  Dep+S78+Dep2: {100*(success((),('Dep','S78','Dep2'))-b):+.1f}")
    for rho,lab in ((None,'bot'),(0.6,'humain')):
        print(lab)
        for i in range(len(ORDER)+1):
            st=tuple(ORDER[:i]); row=[best_at(st,a,rho)[0] for a in range(11)]
            front=max([a for a in range(11) if row[a]>=0.62], default=0)
            bad=[a for a in range(10) if row[a+1] >= row[a]-0.01]
            print(f" {i} {'+'.join(st[-2:]) or 'rien':12s}"," ".join(f"{100*x:4.1f}" for x in row)," front A%d"%front, " marches plates/montantes:",bad)
