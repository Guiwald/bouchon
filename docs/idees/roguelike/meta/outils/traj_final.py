import sys, random, statistics, functools
sys.path.insert(0,".")
sys.argv=['x','1.09','0.02']
import exact as E
src=open('model2.py').read().split('# calibrate')[0]
src=src.replace("sursis8 = 1 if 'S8' in equip else 0", "sursis8 = 1 if ('S8' in equip or 'S78' in equip) else 0\n    s_from = 6 if 'S78' in equip else 7")
src=src.replace("if i == 7 and sursis8 > 0:", "if i >= s_from and sursis8 > 0:")
src=src.replace("fail_mult = [f*1.03 for f in fail_mult]","fail_mult = [f*1.09 for f in fail_mult]")
src=src.replace("ps = [p-0.015 for p in ps]","ps = [p-0.02 for p in ps]")
ns={}; exec(src, ns); sim_run=ns['sim_run']
P0=0.7023
USE={'S78':4,'Dep2':6}; BUY={'S78':3,'Dep2':5}
PRICE={'Dep':40,'Det':80,'FdR':120,'KdO':120,'Masc':160,'S8':200,'S78':280,'Dep2':320}
ORDER=['Dep','Det','FdR','KdO','Masc','S8','S78','Dep2']
PRIO=['S78','Dep2','Dep','S8','KdO','FdR','Masc','Det']
def eq_for(owned,a,c):
    eq=[x for x in PRIO if x in owned and USE.get(x,0)<=a]
    if 'S78' in eq and 'S8' in eq: eq.remove('S8')
    if 'Dep2' in eq and 'Dep' not in eq: eq.remove('Dep2')
    return tuple(eq[:2+min(2,len(c))])
@functools.lru_cache(None)
def best_at(owned,a,rho):
    best=(0.0,())
    for c in E.sets.get(a,[]):
        s=E.success(c,eq_for(owned,a,c),rho)
        if s>best[0]: best=(s,c)
    return best
KM=[5,5,5,10,10,10,15,15]
def traj(seed,rho,runs=80):
    rng=random.Random(seed); owned=(); km=0; record=-1; galon=-1; minutes=0; log={}
    for r in range(1,runs+1):
        row=[best_at(owned,a,rho)[0] for a in range(11)]
        a=max([x for x in range(11) if row[x]>=0.62], default=0)
        nxt=[x for x in ORDER if x not in owned]
        if nxt and BUY.get(nxt[0],-1)>galon and km>=0.6*PRICE[nxt[0]]:
            a=max(a,BUY[nxt[0]])
        s,c=best_at(owned,a,rho)
        win,cleared,gw,gl=sim_run(rng,P0,c,eq_for(owned,a,c),rho)
        gain=round((sum(KM[:cleared])+(25 if win else 0))*(1+0.1*a))
        if win and a>record:
            gain+=50*(a-max(record,0)); record=a
        if win: galon=max(galon,a)
        km+=gain; minutes+=gw*1.8+gl*1.3+max(gw-1,0)*0.25+1
        for x in ORDER:
            if x in owned: continue
            if BUY.get(x,-1)>galon or km<PRICE[x]: break
            km-=PRICE[x]; owned=owned+(x,)
        log[r]=(len(owned),a,s,km,minutes,win)
    return log
for rho,lab in ((None,'bot'),(0.6,'humain')):
    logs=[traj(sd,rho) for sd in range(400)]
    print(lab)
    for r in (1,5,10,20,40,80):
        med=lambda i: statistics.median(l[r][i] for l in logs)
        print(f"  run {r:2d}: pièces {med(0):.0f} A{med(1):.0f} réussite {100*med(2):.0f}% km en poche {med(3):.0f} heures {med(4)/60:.1f}")
    done=sorted(next((r for r in range(1,81) if l[r][0]==8),99) for l in logs)
    print("  complet: médiane", done[len(done)//2], "p10", done[len(done)//10], "p90", done[9*len(done)//10])
    for k in (2,4,6):
        t=sorted(next((r for r in range(1,81) if l[r][0]>=k),99) for l in logs)
        print(f"   {k} pièces après la run {t[len(t)//2]}")
    # average minutes per run won/lost
    wins=[l[r][5] for l in logs for r in range(1,81)]
    print("  part de runs gagnées sur 80:", round(100*sum(wins)/len(wins),1))
