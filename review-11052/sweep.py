import sys, random, subprocess, math, json, collections
sys.path.insert(0, sys.argv[0].rsplit('/', 1)[0])
from oracle import *
seed, N, exe = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
kind = sys.argv[4] if len(sys.argv) > 4 else 'mix'
R = random.Random(seed)
import os
PLO, PHI = map(int, os.environ.get('PS', '1,9').split(','))
WMAX = float(os.environ.get('WSP', '3'))
def knots(p, ns, dom=(0.0, 1.0)):
    xs = []
    while len(set(xs)) < ns - 1:
        x = R.choice([R.random(), round(R.random(), 1), R.random()**4])
        if 0 < x < 1: xs.append(x)
    ks = []
    for x in sorted(set(xs)): ks += [x] * R.choice([1, 1, 1, min(2, p), p])
    lo, hi = dom
    m = lambda x: lo + (hi - lo) * x
    ks = sorted(m(x) for x in ks)
    return [lo] * (p + 1) + ks + [hi] * (p + 1)
def case(id):
    p, q = R.randint(PLO, PHI), R.randint(1, 4)
    dom = R.choice([(0.0, 1.0)] * 3 + [(-3.0, 5.5), (1000.0, 1001.0), (0.0, 1e-6), (0.0, 1e5)])
    domv = R.choice([(0.0, 1.0)] * 3 + [(-2.0, 1.0), (100.0, 107.0)])
    ku, kv = knots(p, R.randint(1, 6), dom), knots(q, R.randint(1, 3), domv)
    nu, nv = len(ku) - p - 1, len(kv) - q - 1
    size = R.choice([1.0] * 4 + [1e-6, 1e6, 1e-3]); far = R.choice([0.0] * 3 + [10.0, 1e4]) * size
    c = [far * R.uniform(-1, 1) for _ in range(3)]
    wild = R.choice([0.0, 0.1, 1.0])
    pts = [[tuple(c[k] + size * t for k, t in enumerate((i / max(nu - 1, 1) + wild * R.gauss(0, .3), j / max(nv - 1, 1) + wild * R.gauss(0, .3), .4 + .3 * math.sin(4 * i / nu + 2 * j / nv) + wild * R.gauss(0, .3)))) for j in range(nv)] for i in range(nu)]
    sp = R.choice([0.0, 0.3, 1.0, 1.0, WMAX])
    wu = [10 ** R.uniform(-sp, sp) for _ in range(nu)]
    if sp == WMAX and R.random() < .5: wu = [R.choice([10**-WMAX, 10**WMAX]) for _ in range(nu)]
    bu, bv = sorted(set(ku)), sorted(set(kv))
    def at(b, dom):
        r = R.random()
        if r < .35 and len(b) > 2:
            k = R.choice(b[1:-1]); return R.choice([k, k, math.nextafter(k, 9e9), math.nextafter(k, -9e9)])
        return dom[0] + (dom[1] - dom[0]) * R.random()
    a, b = sorted((at(bu, dom), at(bu, dom)))
    r = R.random()
    if r < .15: a = dom[0]
    if .1 < r < .25: b = dom[1]
    if r > .92: b = min(dom[1], a + (dom[1] - dom[0]) * 10 ** R.uniform(-14, -6))
    if a == b: a, b = dom
    lo = domv[0] if R.random() < .6 else at(bv, domv)
    hi = domv[1] if R.random() < .3 else at(bv, domv)
    lo, hi = min(lo, hi), max(lo, hi)
    if lo == hi: lo, hi = domv
    loop = lambda a, b, l, h: [(a, l, b, l), (b, l, b, h), (b, h, a, h), (a, h, a, l)]
    loops = [loop(a, b, lo, hi)]
    if R.random() < .2:
        f = lambda x, y, t: x + (y - x) * t
        s = loop(f(a, b, .3), f(a, b, .6), f(lo, hi, .25), f(lo, hi, .7))
        loops.append([(x[2], x[3], x[0], x[1]) for x in reversed(s)])
    width = R.choice([0.0] * 5 + [1e-9 * size])
    return dict(id=id, p=p, q=q, ku=ku, kv=kv, pts=pts, wu=wu, loops=loops, width=width, sp=sp, size=size, far=far)
import os
cs = [case(i) for i in range(N)]
if os.environ.get("ONLY"): cs = [c for c in cs if str(c["id"]) in os.environ["ONLY"].split(",")]
inp = []
for c in cs:
    for r in (0, 3):
        inp.append(line(f"{c['id']}:{r}", (c['p'], c['q']), c['ku'], c['kv'], c['pts'], c['wu'], c['loops'], c['width'], r, r))
out = subprocess.run([exe], input="\n".join(inp) + "\n", capture_output=True, text=True)
if out.returncode: print("EXIT", out.returncode, out.stderr[-500:])
res = dict(l.split(" ", 1) for l in out.stdout.splitlines())
st = collections.Counter(); hist = collections.Counter(); near = []; worst = collections.defaultdict(float)
for c in cs:
    pts = [[tuple(Q(x) for x in p) for p in r] for r in c['pts']]
    if c['width']:
        W = Q(c['width']); pts = [[tuple(x + W * R.choice([-1, 1]) * fmpq(999, 1000) for x in p) for p in r] for r in pts]
    try: T = Wall(c['p'], c['q'], c['ku'], c['kv'], pts, c['wu']).flux(c['loops'])
    except Exception as e: st['oracle-fail'] += 1; print("oracle", c['id'], repr(e)[:80]); continue
    for r in (0, 3):
        l = res.get(f"{c['id']}:{r}")
        if not l or l.startswith('err'): st[f'err{r}:' + (l or 'none')[:60].split(' ', 2)[-1]] += 1; continue
        f = l.split(); lo, hi = unbits(f[1]), unbits(f[2]); rem = float(f[3])
        al = 'along' if rem == 0 else 'rounds'; st[f'{al}{r}'] += 1; hist[(c['p'], c['sp'], al)] += r == 0
        if not (arb(Q(lo)) <= T and T <= arb(Q(hi))):
            st['MISS'] += 1; print("MISS", seed, c['id'], r, al, lo, hi, T.str(25), c['p'], c['q']); continue
        if al == 'along' and hi > lo:
            t = float(((T - arb(Q(lo))) / (arb(Q(hi)) - arb(Q(lo)))).mid())
            near.append(min(t, 1 - t))
            mag = max(abs(lo), abs(hi)); 
            if not c['width'] and c['far'] == 0 and mag: worst[c['p']] = max(worst[c['p']], (hi - lo) / mag)
near.sort()
print(json.dumps(dict(seed=seed, st=st, near=near[:3] + [near[len(near)//100] if near else None], med=near[len(near)//2] if near else None, hist={str(k): v for k, v in sorted(hist.items())} if '-h' in sys.argv else None, relw={k: '%.1e' % v for k, v in sorted(worst.items())})))
