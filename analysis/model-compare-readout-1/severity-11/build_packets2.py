"""Opaque ids, two unit groups, four raters per group, each with its own shuffle."""
import json, random, sys, os
S = sys.argv[1]
GROUPS = {'g1': ['u6972', 'box-region', 'anchored-conic', 'u7394', 'u7488', 'u7850'],
          'g2': ['u7492', 'u7686', 'u7712', 'u7723', 'certdec']}
key = json.load(open(f'{S}/key2.json'))['units']
rng = random.Random(20261204)
names = [f'PR-{c}' for c in 'ABCDEFGHJKL']; rng.shuffle(names)
pool = list(range(1000, 10000)); rng.shuffle(pool)
master, uname = {}, {}
units = {}
for g, us in GROUPS.items():
    for u in us:
        uname[u] = names.pop()
        nj = json.load(open(f'{S}/{u}/neutral.json'))
        keep = {r['row'] for r in key[u]}
        items = []
        for it in nj['items']:
            row = str(it['row'])
            if row not in keep: continue
            oid = f'F{pool.pop()}'
            master[oid] = dict(unit=u, row=row)
            items.append({k: it[k] for k in ('title', 'where', 'what', 'evidence', 'consequence')} | {'id': oid})
        assert len(items) == len(keep), u
        units[u] = dict(context=nj['context'], items=items)
json.dump(dict(master=master, unit_names=uname, groups=GROUPS), open(f'{S}/master_key2.json', 'w'), indent=1)
for g, us in GROUPS.items():
    for k in range(4):
        r = random.Random(f'{g}-{k}')
        order = list(us); r.shuffle(order)
        pk = {}
        for u in order:
            its = [dict(id=i['id'], **{x: i[x] for x in ('title', 'where', 'what', 'evidence', 'consequence')}) for i in units[u]['items']]
            r.shuffle(its)
            pk[uname[u]] = dict(context=units[u]['context'], findings=its)
        d = f'{S}/{g}-rater{k}'; os.makedirs(d, exist_ok=True)
        json.dump(pk, open(f'{d}/packet.json', 'w'), indent=1)
    print(g, {uname[u]: len(units[u]['items']) for u in us}, os.path.getsize(f'{S}/{g}-rater0/packet.json'))
