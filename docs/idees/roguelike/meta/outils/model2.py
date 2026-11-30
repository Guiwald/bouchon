import random, itertools, statistics, math
# --- Model of the revised Dépôt (simple, on the model of economie.md) ---
PANELS = {'Emb':2, 'PC':3, 'Tra':3, 'KC':1, 'Cor':1}
def level_params(p0, panels):
    ps = [p0]*8
    fail_mult = [1.0]*8
    if 'Emb' in panels:
        for i in (0,1,3,4,6): ps[i] -= 0.07
    if 'Cor' in panels:
        ps = [p-0.015 for p in ps]
    if 'Tra' in panels:
        for i in (1,4,6): fail_mult[i] *= 1.68
    if 'KC' in panels:
        fail_mult = [f*1.03 for f in fail_mult]
    return [1-min(1,(1-p)*f) for p,f in zip(ps,fail_mult)]

def sim_run(rng, p0, panels, equip, rho=None, reserve=True):
    ps = level_params(p0, panels)
    k = 2 - (1 if 'PC' in panels else 0)   # defeats allowed
    ann = 2 + (1 if reserve else 0)*0  # 2 Annuler
    ann = 2 if reserve else 0
    tire = 1 if reserve else 0          # bonus tiré, rescue 0.15
    place = 1 if reserve else 0
    deps = (1 if 'Dep' in equip else 0) + (1 if 'Dep2' in equip else 0)
    sursis8 = 1 if 'S8' in equip else 0
    extra = 0.0
    if 'FdR' in equip: extra += 0.7     # expected Annuler recharges [estimation]
    if 'KdO' in equip: extra += 0.7
    ann += int(extra) + (1 if rng.random() < extra-int(extra) else 0)
    fm = 1.0
    if 'Masc' in equip: fm *= 0.98
    if 'Det' in equip: fm *= 0.99
    defeats = 0; cleared = 0; games_won = 0; games_lost = 0
    for i in range(8):
        tries = 0; dep_on = False
        while True:
            p = ps[i]
            f = (1-p)*fm
            if dep_on: f *= 0.45
            if rho is not None and tries > 0: f *= rho
            if rng.random() >= f:
                games_won += 1; break
            # losing game: rescues
            saved = False
            if ann > 0:
                ann -= 1
                if rng.random() < 0.15: saved = True
            if not saved and tire > 0:
                tire -= 1
                if rng.random() < 0.15: saved = True
            if not saved and place > 0:
                place -= 1
                if rng.random() < 0.40: saved = True
            if saved:
                games_won += 1; break
            games_lost += 1; tries += 1
            if i == 7 and sursis8 > 0:
                sursis8 -= 1
            elif defeats < k:
                defeats += 1
            else:
                return False, cleared, games_won, games_lost
            if deps > 0 and not dep_on:
                deps -= 1; dep_on = True
        cleared += 1
    return True, 8, games_won, games_lost

def success(p0, panels, equip, n=20000, seed=1, rho=None):
    rng = random.Random(seed)
    return sum(sim_run(rng, p0, panels, equip, rho)[0] for _ in range(n))/n

# calibrate p0 so nue + reserve = 60%
lo, hi = 0.6, 0.85
for _ in range(18):
    mid = (lo+hi)/2
    if success(mid, (), (), n=20000) < 0.60: lo = mid
    else: hi = mid
p0 = (lo+hi)/2
print("p0 =", round(p0,4), "nue+réserve =", success(p0,(),()), "sans réserve:",
      sum(sim_run(random.Random(2),p0,(),(),reserve=False)[0] for _ in range(20000))/20000)
