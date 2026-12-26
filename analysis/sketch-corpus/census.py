"""Kinds and sizes over a whole extracted file: python3 census.py IN.jsonl  (no ordering, no filter)"""
import collections, json, statistics as st, sys
N = 0; pres = collections.Counter(); tot = collections.Counter(); epres = collections.Counter(); etot = collections.Counter()
ne = []; nc = []; side = collections.Counter(); shared = []; tool = collections.Counter(); wh = collections.Counter()
SH = {'EQUAL', 'MIDPOINT', 'MIRROR', 'OFFSET', 'CIRCULAR_PATTERN', 'LINEAR_PATTERN', 'Equal', 'Symmetric'}
shp = collections.Counter(); shn = collections.Counter()
for line in open(sys.argv[1]):
    s = json.loads(line); N += 1
    e = collections.Counter({'BTMSketch': 0}); e = collections.Counter(x['t'] + ('' if x['t'] != 'Circle' or x.get('a') is None else ' arc') for x in s['e'])
    c = collections.Counter(x['t'] + (' (driven)' if 'driven' in x['p'] else '') for x in s['c'])
    etot.update(e); epres.update(e.keys()); tot.update(c); pres.update(c.keys())
    ne.append(len(s['e'])); nc.append(len(s['c']))
    if ne[-1] >= 5:
        shared.append(sum(v for k, v in c.items() if k in SH)); shn['n'] += 1
        for k in SH & set(c): shp[k] += 1
    t = {x['id']: x['t'] for x in s['e']}
    for x in s['c']:
        p = x['p']
        if x['t'] == 'DISTANCE' and 'driven' not in p:
            line_ = [v for k, v in p.items() if isinstance(v, str) and t.get(v) == 'Line']
            k = 'two lines' if len(line_) == 2 else 'line and other' if line_ else 'no local line'
            side[k, 'side stated' if any(h.startswith('halfSpace') for h in p) else
                 'alignment stated' if 'alignment' in p else 'nothing'] += 1
        if x['t'] in ('TANGENT', 'ANGLE'):
            side[x['t'], ' '.join(sorted(k for k in p if k in ('clockwise', 'aligned', 'flipped') or k.startswith('half'))) or 'nothing'] += 1
        if p.get('sketchToolType'): tool[p['sketchToolType']] += 1
q = lambda v: 'median %d, 75%% %d, 90%% %d, 99%% %d, max %d' % (st.median(v), *[sorted(v)[int(len(v) * f)] for f in (.75, .9, .99)], max(v))
print(N, 'sketches; entities', q(ne), '; relations', q(nc))
print('entities (total, share of sketches):', *['%s %d %.1f%%' % (k, v, 100 * epres[k] / N) for k, v in etot.most_common()], sep='\n  ')
T = sum(tot.values())
print('relations (share of all, share of sketches):', *['%s %.1f%% %.1f%%' % (k, 100 * v / T, 100 * pres[k] / N) for k, v in tot.most_common(34)], sep='\n  ')
sp = {'Spline', 'InterpolatedSpline', 'Ellipse', 'Conic', 'BSplineCurve', 'ArcOfEllipse'}
print('any relation left by a tool: %.1f%% of relations' % (100 * sum(tool.values()) / T), tool.most_common(9))
print('equate without a value, sketches of 5+ entities:', shn['n'], 'any %.1f%%' % (100 * sum(x > 0 for x in shared) / len(shared)), q(shared), {k: '%.1f%%' % (100 * v / shn['n']) for k, v in shp.items()})
print(*side.items(), sep='\n')
c2 = sum(1 for line in open(sys.argv[1]) if sp & {x['t'] for x in json.loads(line)['e']}); print('spline, ellipse or conic: %.1f%%' % (100 * c2 / N))
