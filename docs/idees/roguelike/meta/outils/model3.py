import sys, random, itertools
sys.path.insert(0,'.')
src = open('model2.py').read().split('# calibrate')[0]
# extend sim_run: S78 (sursis on levels 7-8), PlaceR (+1 + Place charge)
src = src.replace("sursis8 = 1 if 'S8' in equip else 0", "sursis8 = 1 if ('S8' in equip or 'S78' in equip) else 0\n    s_from = 6 if 'S78' in equip else 7")
src = src.replace("if i == 7 and sursis8 > 0:", "if i >= s_from and sursis8 > 0:")
src = src.replace("place = 1 if reserve else 0", "place = (1 if reserve else 0) + (1 if 'PlaceR' in equip else 0)")
exec(src)
P0=0.7023
sets={}
for r in range(0,6):
    for c in itertools.combinations(PANELS,r):
        sets.setdefault(sum(PANELS[x] for x in c),[]).append(c)
GATE={'S78':3,'Dep2':4,'PlaceR':6}
PRIO=['PlaceR','S78','Dep2','Dep','S8','KdO','FdR','Masc','Det']
def slots(a): return 2+(a>=3)+(a>=6)
def equip_for(owned,a):
    eq=[x for x in PRIO if x in owned and GATE.get(x,0)<=a]
    if 'S78' in eq and 'S8' in eq: eq.remove('S8')
    if 'Dep2' in eq and 'Dep' not in eq: eq.remove('Dep2')
    return tuple(eq[:slots(a)])
cache={}
def best_at(owned,a,rho=None,n=6000):
    key=(tuple(sorted(owned)),a,rho)
    if key in cache: return cache[key]
    best=(0,None)
    for c in sets.get(a,[]):
        s=success(P0,c,equip_for(owned,a),n,seed=(hash(c)+a)%9973,rho=rho)
        if s>best[0]: best=(s,c)
    cache[key]=best; return best
ORDER=['Dep','Det','FdR','KdO','Masc','S8','S78','Dep2','PlaceR']
if __name__=='__main__':
    for e in ['S78','PlaceR']:
        print(e, round(100*(success(P0,(),(e,),12000)-success(P0,(),(),12000)),1))
    for i in range(len(ORDER)+1):
        st=ORDER[:i]; row=[]; front=0
        for a in range(0,11):
            s,c=best_at(st,a); row.append(s)
            if s>=0.62: front=a
        print(f"{i} {'+'.join(st[-2:]) or 'rien':14s}"," ".join(f"{100*x:4.0f}" for x in row)," front",front)
    # human rho
    st=ORDER
    print("humain, tout:", " ".join(f"{100*best_at(st,a,0.6)[0]:4.0f}" for a in range(11)))
    print("humain, rien:", " ".join(f"{100*best_at([],a,0.6)[0]:4.0f}" for a in range(11)))
