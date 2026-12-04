"""Build key2.json: every rated defect of the 11 units, who raised it (model) and each reviewer's own label."""
import json, sys
S = sys.argv[1]; P = sys.argv[2]   # P: the v1 pilot dir (its key.json covers the three v1 units)
MAP = {'u6972': ('Opus', 'Fable'), 'box-region': ('Fable', 'Opus'), 'anchored-conic': ('Fable', 'Opus'),
       'u7394': ('Fable', 'Opus'), 'u7488': ('Opus', 'Fable'), 'u7492': ('Opus', 'Fable'), 'u7686': ('Opus', 'Fable'),
       'u7712': ('Opus', 'Fable'), 'u7723': ('Opus', 'Fable'), 'u7850': ('Fable', 'Opus'), 'certdec': ('Fable', 'Opus')}
LAB = {'MAJOR', 'MINOR', 'NOTE', 'STYLE', 'UNLABELLED', None}
v1 = json.load(open(f'{P}/key.json'))
out = {}
for u, (ma, mb) in MAP.items():
    if u in v1:
        rows = [dict(row=r['row'], raised_by=r['src'], label_A=r['label_A'], label_B=r['label_B']) for r in v1[u]
                if not (u == 'u6972' and r['row'] == '1')]
    else:
        rows = [dict(row=str(r['row']), raised_by=r['raised_by'], label_A=r['label_A'], label_B=r['label_B'])
                for r in json.load(open(f'{S}/{u}/key_items.json')) if not r.get('group_only')]
    nj = {str(i['row']) for i in json.load(open(f'{S}/{u}/neutral.json'))['items']}
    for r in rows:
        for k in ('label_A', 'label_B'):
            if r[k] in ('null', 'None', ''): r[k] = None
            assert r[k] in LAB, (u, r)
        assert r['raised_by'] in ('A', 'B', 'both'), (u, r)
        assert r['row'] in nj, (u, r['row'])
        m = {'A': ma, 'B': mb}
        r['src'] = {'A': f'{ma} only', 'B': f'{mb} only', 'both': 'both'}[r['raised_by']]
        r['label_fable'] = r['label_A'] if ma == 'Fable' else r['label_B']
        r['label_opus'] = r['label_A'] if ma == 'Opus' else r['label_B']
    out[u] = rows
json.dump(dict(map={u: dict(A=a, B=b) for u, (a, b) in MAP.items()}, units=out), open(f'{S}/key2.json', 'w'), indent=1)
import collections
tot = collections.Counter()
for u, rs in out.items():
    c = collections.Counter(r['src'] for r in rs); tot += c
    print(f'{u:15s} {len(rs):3d}', dict(c))
print('total', sum(tot.values()), dict(tot))
