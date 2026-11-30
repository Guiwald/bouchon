import sys, random, itertools, statistics
sys.path.insert(0,'.')
exec(open('model2.py').read().split('# calibrate')[0])
P0 = 0.7023
N = 12000
base = success(P0,(),(),N)
print(f"base nue+réserve {100*base:.1f}")
for pn in PANELS:
    print(f"  panneau {pn} ({PANELS[pn]} pts): {100*(success(P0,(pn,),(),N)-base):+.1f}")
for e in ['Dep','S8','Dep2','FdR','KdO','Masc','Det']:
    eq = ('Dep','Dep2') if e=='Dep2' else (e,)
    print(f"  pièce {e}: {100*(success(P0,(),eq,N)-base):+.1f}")
# best panel set for each affluence A
sets = {}
for r in range(0,6):
    for c in itertools.combinations(PANELS, r):
        a = sum(PANELS[x] for x in c)
        sets.setdefault(a, []).append(c)
ORDER = ['Dep','Det','FdR','KdO','Masc','S8','Dep2']  # purchase order
GATE = {'S8':2, 'Dep2':4}
VALUE_ORDER = ['Dep','S8','Dep2','KdO','FdR','Masc','Det']  # equip priority (bot)
def slots(a): return 2 + (a>=3) + (a>=6)
def equip_for(owned, a):
    eq = [x for x in VALUE_ORDER if x in owned]
    if 'Dep2' in eq and 'Dep' not in eq: eq.remove('Dep2')
    return tuple(eq[:slots(a)])
cache = {}
def best_at(owned, a, rho=None):
    key=(tuple(sorted(owned)),a,rho)
    if key in cache: return cache[key]
    best=(0,None)
    for c in sets.get(a,[]):
        s=success(P0,c,equip_for(owned,a),6000,seed=hash(c)%1000,rho=rho)
        if s>best[0]: best=(s,c)
    cache[key]=best; return best
states = [ORDER[:i] for i in range(len(ORDER)+1)]
print("\nÉtat (pièces) : réussite bot par affluence (meilleur jeu de panneaux)")
front_tab = {}
for st in states:
    row=[]; front=0
    for a in range(0,11):
        s,c = best_at(st,a)
        row.append(s)
        if s>=0.62: front=a
    front_tab[len(st)] = front
    print(f"{len(st)} {'+'.join(st) or 'rien':32s}", " ".join(f"{100*x:4.0f}" for x in row), " front A", front)
