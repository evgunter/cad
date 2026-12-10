"""embedwalk-splitground: refusing asks' splits by reason group, with each split's relation to its parent's reason."""
import sys, collections, os
S = os.path.dirname(os.path.abspath(__file__))
exec(open(S + '/sg-summ.py').read().split("ref = {a: v")[0])
ref = {a: v for a, v in asks.items() if v['verdict'].startswith('Refused')}
def grp(c):
    if c is None: return None
    h = c.split('#')[0]
    if h.startswith('distance:'): return 'distance, ' + h.split(':')[1] + ', ' + h.split(':')[2]
    r = h.split(':', 2)[2]
    if 'ext=rounding' in r: return 'touching, extent a rounding (' + r.split(':')[0] + ')'
    if r.startswith('both-presented'): return 'touching, both presented, ' + r.split(':')[1]
    if r.startswith('unpresented'):
        st = r.split(':', 2)[2].split('|')[:2]
        tags = sorted(s.split(':', 1)[1].split('@')[0] for s in st)
        return 'touching, ' + ('both Local' if tags == ['Local', 'Local'] else 'Local + ' + [t for t in tags if t != 'Local'][0] if 'Local' in tags else '+'.join(tags))
    return 'touching, ' + r.split(':')[0]
cnt = collections.Counter(); rel = collections.defaultdict(collections.Counter); secs = collections.Counter()
for a, v in ref.items():
    N, C = nodes[a], codes[a]
    hc = collections.Counter(N[n]['parent'] for n in N)
    rs = lambda n: C.get(N[n]['reason']) if N[n]['reason'] else None
    for n in N:
        if not hc[n]: continue
        c = rs(n); g = grp(c); cnt[g] += 1; secs[g] += N[n]['secs']
        p = N[n]['parent']
        if not (p and hc[p]): rel[g]['root'] += 1
        elif rs(p) == c: rel[g]['exact repeat'] += 1
        elif grp(rs(p)) == g: rel[g]['same group, other site'] += 1
        else: rel[g]['changed'] += 1
tot = sum(cnt.values())
for g, n in cnt.most_common():
    print(f"| {g} | {n:,} ({100*n/tot:.1f}%) | {secs[g]:.0f} | " + '; '.join(f'{k} {v:,}' for k, v in rel[g].most_common()) + ' |')
print('total', tot, f'{sum(secs.values()):.0f}s')
