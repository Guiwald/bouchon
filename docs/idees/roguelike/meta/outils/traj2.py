import sys, random, statistics
sys.path.insert(0,'.')
from model3 import *
PRICE={'Dep':40,'Det':80,'FdR':120,'KdO':120,'Masc':160,'S8':200,'S78':280,'Dep2':320,'PlaceR':360}
print("total", sum(PRICE.values()))
KM=[5,5,5,10,10,10,15,15]
def front_choice(owned, rho):
    best_a=0
    for a in range(0,11):
        s,c=best_at(owned,a,rho)
        if s>=0.62: best_a=a
    return best_a
def traj(seed, rho, runs=80):
    rng=random.Random(seed)
    owned=[]; km=0; total=0; record=-1; galon=-1; minutes=0; log={}
    for r in range(1,runs+1):
        a=front_choice(owned,rho)
        nxt=[x for x in ORDER if x not in owned]
        if nxt and GATE.get(nxt[0],0)>galon and km>=PRICE[nxt[0]]*0.6:
            a=max(a,GATE.get(nxt[0],0))   # il tente le galon qui ouvre la pièce suivante
        s,c=best_at(owned,a,rho)
        c = c or ()
        win,cleared,gw,gl = sim_run(rng,P0,c,equip_for(owned,a),rho)
        gain=sum(KM[:cleared])+(25 if win else 0)
        gain=round(gain*(1+0.1*a))
        if win and a>record:
            gain+=50*(a-max(record,0)) if record>=0 else 50*a
            record=a
        if win: galon=max(galon,a)
        km+=gain; total+=gain
        minutes += gw*1.8 + gl*1.3 + max(gw-1,0)*0.25 + 1
        # buy
        for x in ORDER:
            if x in owned: continue
            if GATE.get(x,0) > galon: break
            if km>=PRICE[x]:
                km-=PRICE[x]; owned.append(x)
            else: break
        log[r]=(len(owned),a,s,km,total,minutes, r if len(owned)==len(ORDER) else None)
    return log
for rho,label in ((None,'bot'),(0.6,'humain')):
    logs=[traj(sd,rho) for sd in range(300)]
    print(label)
    for r in (1,5,10,20,40,80):
        med=lambda i: statistics.median(l[r][i] for l in logs)
        print(f"  run {r:2d}: pièces {med(0):.0f}  A{med(1):.0f}  réussite {100*med(2):.0f}%  km en poche {med(3):.0f}  total {med(4):.0f}  heures {med(5)/60:.1f}")
    done=[next((r for r in range(1,81) if l[r][0]==len(ORDER)),None) for l in logs]
    dn=[d for d in done if d]
    print("  Dépôt complet: médiane run", statistics.median(dn) if dn else None, "n", len(dn), "p10-p90", sorted(dn)[len(dn)//10] if dn else None, sorted(dn)[9*len(dn)//10] if dn else None)
    # first purchases timing
    for k in (1,3,6):
        t=[next((r for r in range(1,81) if l[r][0]>=k),None) for l in logs]
        print(f"   {k} pièces après la run (médiane):", statistics.median([x for x in t if x]))
