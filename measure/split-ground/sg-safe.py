"""embedwalk-splitground: per refusing ask, the first depth on its refusing pair of each candidate early-refusal ground, and the splits and seconds after it (pair, and whole ask)."""
import sys, collections, json, os
S = os.path.dirname(os.path.abspath(__file__))
exec(open(S + '/sg-summ.py').read().split("ref = {a: v")[0])
ref = {a: v for a, v in asks.items() if v['verdict'].startswith('Refused')}
pop = json.load(open(S + '/population.json')); dear = {t for _, t in pop['dear']}
G = {
  'Structural (either side)': lambda c: 'Structural' in c,
  'Structural (both sides)': lambda c: c.count('Structural') >= 2,
  'margin wholly in band': lambda c: 'wholly-in-band' in c,
  'plane cap/corner lean (13945/23945)': lambda c: '@13945' in c or '@23945' in c,
  'extent a rounding': lambda c: 'ext=rounding' in c,
  'margin decided zero': lambda c: 'decided-zero' in c,
}
T = collections.defaultdict(lambda: collections.Counter())
for a, v in ref.items():
    g = 'dear' if v['test'] in dear else 'floor'
    N, C = nodes[a], codes[a]
    hc = collections.Counter(N[n]['parent'] for n in N)
    rs = lambda n: C.get(N[n]['reason'], '') if N[n]['reason'] else ''
    T[(g, 'all')]['asks'] += 1
    T[(g, 'all')]['splits'] += sum(1 for n in N if hc[n]); T[(g, 'all')]['secs'] += sum(N[n]['secs'] for n in N)
    for name, p in G.items():
        mine = [n for n in N if N[n]['k'] == v['rk']]
        ds = [N[n]['depth'] for n in mine if hc[n] and rs(n).startswith('touch:') and p(rs(n))]
        if not ds: continue
        d = min(ds); t = T[(g, name)]
        t['asks'] += 1; t['min depth'] = min(t.get('min depth', 99), d); t['max depth'] = max(t['max depth'], d)
        t['pair splits after'] += sum(1 for n in mine if hc[n] and N[n]['depth'] > d)
        t['pair secs after'] += sum(N[n]['secs'] for n in mine if N[n]['depth'] > d)
        t['ask splits after'] += sum(1 for n in N if hc[n] and N[n]['depth'] > d)
        t['ask secs after'] += sum(N[n]['secs'] for n in N if N[n]['depth'] > d)
for k in sorted(T): print(k, {a: (round(b, 2) if isinstance(b, float) else b) for a, b in T[k].items()})
