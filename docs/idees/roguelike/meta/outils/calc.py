from math import comb, sqrt
from functools import lru_cache

def run_uniform(p, N=8, k=2):
    return sum(comb(N-1+j, j) * p**N * (1-p)**j for j in range(k+1))

def run_tail(p, N=8, k=2):
    n = N+k
    return sum(comb(n, m) * p**m * (1-p)**(n-m) for m in range(N, n+1))

def solve_p(target, N=8, k=2):
    lo, hi = 0.0, 1.0
    for _ in range(80):
        mid = (lo+hi)/2
        if run_uniform(mid, N, k) < target: lo = mid
        else: hi = mid
    return (lo+hi)/2

print("== Table plan §4.3 (8 niveaux) ==")
for p in [0.70,0.74,0.75,0.759,0.77,0.80,0.84,0.85,0.90,0.95]:
    print(p, [round(100*run_uniform(p,8,k),1) for k in range(0,5)], "tail check", round(100*run_tail(p,8,2),3))
print("p for 1/2, 2/3, 4/5 (k=2):", [round(solve_p(t),3) for t in (0.5,2/3,0.8)])
print("p for 60% (k=2):", round(solve_p(0.60),3))

# Heterogeneous DP: f(i,r)
def run_het(ps, k, sursis_from=None, sursis_n=0, rho=None):
    # state: level i, defeats remaining r, sursis remaining s, second-try flag t
    N = len(ps)
    @lru_cache(None)
    def f(i, r, s, t):
        if i == N: return 1.0
        p = ps[i]
        if rho is not None and t:
            p = 1 - (1-p)*rho
        win = p * f(i+1, r, s, False)
        # loss
        if sursis_from is not None and s>0 and i+1 >= sursis_from:
            lose = (1-p) * f(i, r, s-1, True)
        elif r > 0:
            lose = (1-p) * f(i, r-1, s, True)
        else:
            lose = 0.0
        return win + lose
    return f(0, k, sursis_n, False)

print("\n== Mesures §2.1: niveaux moyens mesurés ==")
meas = [0.893,0.775,0.746,0.779,0.706,0.729,0.704,0.742]
for k in range(0,5):
    print("points", k+1, "het-level-means", round(100*run_het(meas,k),1), "uniform 0.759", round(100*run_uniform(0.759,8,k),1))

print("\n== Valeur d'un klaxon et du Sursis (uniforme) ==")
for base_p in [solve_p(0.496), solve_p(0.60), solve_p(2/3)]:
    ps=[base_p]*8
    b = run_het(ps,2)
    print(f"p={base_p:.3f} base={100*b:.1f}  +1 klaxon={100*run_het(ps,3):.1f} (+{100*(run_het(ps,3)-b):.1f})",
          f" SursisI(7-8)={100*run_het(ps,2,7,1):.1f} (+{100*(run_het(ps,2,7,1)-b):.1f})",
          f" SursisII(4-8)={100*run_het(ps,2,4,1):.1f} (+{100*(run_het(ps,2,4,1)-b):.1f})",
          f" Sursis(1-8)={100*run_het(ps,2,1,1):.1f}")

print("\n== Joueur humain rho=0.6 au 2e essai ==")
for base_p in [solve_p(0.496), solve_p(0.60), solve_p(2/3)]:
    ps=[base_p]*8
    print(f"p={base_p:.3f} bot={100*run_het(ps,2):.1f} humain={100*run_het(ps,2,rho=0.6):.1f}  humain+klaxon={100*run_het(ps,3,rho=0.6):.1f}")

print("\n== Écart type d'une proportion de victoires sur n runs ==")
for pr in (0.5, 2/3):
    print(pr, [ (n, round(100*sqrt(pr*(1-pr)/n),1)) for n in (5,10,20,30,50)])

# Distance: where does a lost run stop? (uniform p, k=2)
def loss_level_dist(p, N=8, k=2):
    # probability the run ends (3rd defeat) at level i (1-based), i.e. levels cleared = i-1
    @lru_cache(None)
    def g(i, r):
        # returns dict level->prob of dying there
        if i == N: return {}
        out = {}
        # win
        for lv, pr in g(i+1, r).items(): out[lv] = out.get(lv,0)+p*pr
        if r>0:
            for lv, pr in g(i, r-1).items(): out[lv] = out.get(lv,0)+(1-p)*pr
        else:
            out[i+1] = out.get(i+1,0)+(1-p)
        return out
    return g(0,k)

for target in (0.496, 0.60):
    p = solve_p(target)
    d = loss_level_dist(p)
    tot = sum(d.values())
    mean_cleared = sum((lv-1)*pr for lv,pr in d.items())/tot
    km = {1:0}
    # economie km: 5,10,15 per level by quarter (3,3,2)
    per = [5,5,5,10,10,10,15,15]
    kmloss = sum(sum(per[:lv-1])*pr for lv,pr in d.items())/tot
    print(f"target {target}: p={p:.3f} P(loss)={tot:.3f} levels cleared in a loss={mean_cleared:.2f} km per loss={kmloss:.1f}",
          {lv: round(100*pr,1) for lv,pr in sorted(d.items())})
