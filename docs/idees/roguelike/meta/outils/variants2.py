import sys, functools
sys.path.insert(0,".")
sys.argv=['x','1.09','0.02']
import exact as E
src_success = E.success
def success(panels, equip, rho=None):
    # S48: sursis from level 4 (index 3); reuse E.success by mapping
    if 'S48' in equip:
        eq = tuple(x for x in equip if x not in ('S48','S78','S8')) + ('S78',)
        old = E.success.__code__
    return E.success(panels, equip, rho)
# patch: generalize sursis start
import types
code = open('exact.py').read()
code = code.replace("s_on = 1 if ('S8' in equip or 'S78' in equip) else 0", "s_on = 1 if ('S8' in equip or 'S78' in equip or 'S48' in equip) else 0")
code = code.replace("s_from = 6 if 'S78' in equip else 7", "s_from = 3 if 'S48' in equip else (6 if 'S78' in equip else 7)")
code = code.split("if __name__=='__main__':")[0]
ns={}; exec(code, ns)
def run(name, slotfn, USE, ORDER):
    PRIO=['S48','S78','Dep2','Dep','S8','KdO','FdR','Masc','Det']
    @functools.lru_cache(None)
    def best_at(owned,a,rho=None):
        best=(0.0,())
        for c in ns['sets'].get(a,[]):
            eq=[x for x in PRIO if x in owned and USE.get(x,0)<=a]
            if 'S48' in eq:
                eq=[x for x in eq if x not in ('S78','S8')]
            elif 'S78' in eq and 'S8' in eq: eq.remove('S8')
            if 'Dep2' in eq and 'Dep' not in eq: eq.remove('Dep2')
            eq=tuple(eq[:slotfn(a,c)])
            s=ns['success'](c,eq,rho)
            if s>best[0]: best=(s,c)
        return best
    print("==",name)
    for rho,lab in ((None,'bot'),(0.6,'hum')):
        for i in range(len(ORDER)+1):
            st=tuple(ORDER[:i]); row=[best_at(st,a,rho)[0] for a in range(11)]
            front=max([a for a in range(11) if row[a]>=0.62], default=0)
            bad=[(a,round(100*(row[a+1]-row[a]),1)) for a in range(10) if row[a+1] >= row[a]-0.015]
            if i in (0,5,6,7,8,9):
                print(f" {lab} {i} {'+'.join(st[-1:]) or 'rien':5s}"," ".join(f"{100*x:4.1f}" for x in row)," front A%d"%front," plates/montantes:",bad)
    return best_at
ORDER=['Dep','Det','FdR','KdO','Masc','S8','S78','Dep2','S48']
run("C+S48: 2+1/panneau(max2), S78 A4, Dep2 A6, S48 A8", lambda a,c: 2+min(2,len(c)), {'S78':4,'Dep2':6,'S48':8}, ORDER)
run("C+S48: 2+1/panneau(max2), S78 A4, Dep2 A5, S48 A7", lambda a,c: 2+min(2,len(c)), {'S78':4,'Dep2':5,'S48':7}, ORDER)
run("C+S48: 2+1/panneau(max2), S78 A3, Dep2 A5, S48 A7", lambda a,c: 2+min(2,len(c)), {'S78':3,'Dep2':5,'S48':7}, ORDER)
