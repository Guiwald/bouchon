import collections
def run_sursis(base, h, start, ns=1, slot=None, deps=0):
    """h defeats allowed via points; ns sursis tokens usable on defeats at level index >= start;
    deps dépanneuses: after a defeat on a level, if a dépanneuse remains, remaining tries of
    this level use the +1 place urn. State: (defeats used, sursis left, deps left)."""
    st = {(0, ns, deps): 1.0}
    for i, b in enumerate(base):
        new = collections.defaultdict(float)
        for (f0, s0, d0), pr in st.items():
            # simulate tries on level i: urn draws without replacement; when dépanneuse used, switch urn
            # we handle with recursion over (losses so far on level, using_slot, f, s, d, prob)
            stack = [(0, False, f0, s0, d0, pr, b.w, b.n)]
            while stack:
                k, using, f, s, dd, p, w, n = stack.pop()
                if n <= 0 or w <= 0:
                    # cannot win from this urn state (all losses) -> treat as certain loss path continues
                    pw = 0.0
                else:
                    pw = w / n
                if pw > 0:
                    new[(f, s, dd)] += p * pw
                pl = 1 - pw
                if pl <= 0:
                    continue
                # a loss occurs
                if s > 0 and i >= start:
                    s2, f2 = s - 1, f
                elif f < h:
                    s2, f2 = s, f + 1
                else:
                    continue  # run dies
                # next urn
                if using:
                    w2, n2 = w, n - 1
                    stack.append((k+1, True, f2, s2, dd, p*pl, w2, n2))
                elif dd > 0 and slot is not None:
                    su = slot[i]
                    stack.append((k+1, True, f2, s2, dd-1, p*pl, su.w, su.n))
                else:
                    stack.append((k+1, False, f2, s2, dd, p*pl, w, n-1))
        st = new
    return sum(st.values())

