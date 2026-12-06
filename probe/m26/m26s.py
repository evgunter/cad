import re, collections, sys, math
T = '/root/.local/share/cad-work/boxfinish-m4/tr22/'
tag = sys.argv[1]
pops = sys.argv[2:] or ['all=.']


def spans(s):
    return tuple((float(a), float(b)) for a, b in re.findall(r'=\[([^,\]]+),([^\]]+)\]', s))


rows = []
for l in open(T + tag + '.m20', errors='replace'):
    if not l.startswith('SPLIT\t'):
        continue
    p = l.rstrip('\n').split('\t')
    c = [int(x) for x in re.findall(r'\d+', p[6])]
    rows.append(dict(ctx=p[1], box=spans(p[2]), cert=p[3] == 'true', sym=int(p[4]), num=int(p[5]), c=c,
                     evals=int(p[7].split('=')[1])))
drive = lambda c: c.rsplit('|', 1)[0]
roots = {}
for r in rows:
    if r['ctx'].endswith('|z') or not r['box']:
        continue
    w = max(h - l for l, h in r['box'])
    if w > roots.get(drive(r['ctx']), (0,))[0]:
        roots[drive(r['ctx'])] = (w, r['box'])


def bucket(r):
    rt = roots.get(drive(r['ctx']))
    if not rt or not r['box']:
        return -1
    q = max(((h - l) / (rh - rl) if rh > rl else 0) for (l, h), (rl, rh) in zip(r['box'], rt[1]))
    return round(-math.log2(q)) if q > 0 else -1


def show(name, rs):
    if not rs:
        print('%-26s leaves 0' % name)
        return
    c = [sum(r['c'][i] for r in rs) for i in range(8)]
    sym = sum(r['sym'] for r in rs)
    num = sum(r['num'] for r in rs)
    iv = c[0] + c[1] + c[7] + c[2] + c[3]
    pc = lambda x: 100 * x / iv if iv else 0
    print('%-26s leaves %6d (cert %d, retried %d) reads sym+num %9d | interval asks %9d: nonzero %9d %5.1f%% | in band, not [0,0] %8d %5.2f%% | exact [0,0] %8d %5.2f%% | undecided %8d %5.2f%% | invalid %7d %5.2f%% || tier answered %9d: over in-band/exact zero %9d, over undecided %8d, over invalid %6d'
          % (name, len(rs), sum(r['cert'] for r in rs), sum(r['evals'] > 1 for r in rs), sym + num, iv, c[0], pc(c[0]), c[1], pc(c[1]), c[7], pc(c[7]), c[2], pc(c[2]), c[3], pc(c[3]), sym, c[4], c[5], c[6]))


for spec in pops:
    name, rx = spec.split('=', 1)
    rx = re.compile(rx)
    rs = [r for r in rows if rx.search(r['ctx'])]
    lv = [r for r in rs if not r['ctx'].endswith('|z')]
    print('==', name, 'drives', len({drive(r['ctx']) for r in lv}))
    show('all leaves', lv)
    show('certified leaves', [r for r in lv if r['cert']])
    show('not certified', [r for r in lv if not r['cert']])
    by = collections.defaultdict(list)
    for r in lv:
        b = bucket(r)
        by[b if b < 5 else (5 if b < 11 else (11 if b < 19 else 19))].append(r)
    for k in sorted(by):
        show('halvings %d%s' % (k, '+' if k >= 5 else ''), by[k])
    show('zero width', [r for r in rs if r['ctx'].endswith('|z')])
