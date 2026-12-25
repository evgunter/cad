"""Sweep of single level chords: OuterRule::along against the exact oracle."""
import sys, random, subprocess, math, json, collections, time
S = sys.argv[0].rsplit('/', 1)[0]; sys.path.insert(0, S)
src = open(S + '/sweep.py').read().split("cs = [case")[0]
argv = sys.argv; exec(src)
import signal
class Late(Exception): pass
def late(*a): raise Late
signal.signal(signal.SIGALRM, late)
T0 = time.time(); secs = float(sys.argv[4]) if len(sys.argv) > 4 else 50
pmax = int(sys.argv[5]) if len(sys.argv) > 5 else 9
st = collections.Counter(); hist = collections.Counter(); near = []; relw = collections.defaultdict(list); n = 0; tms = collections.defaultdict(list)
P = subprocess.Popen([exe], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
while time.time() - T0 < secs and n < N:
    c = case(n); n += 1
    if False and any(k in (math.nextafter(d,9e99),math.nextafter(d,-9e99)) for d in (c['ku'][0],c['ku'][-1]) for k in c['ku']): continue
    ch = [x for l in c['loops'] for x in l if x[0] != x[2]]
    P.stdin.write(line(n, (c['p'], c['q']), c['ku'], c['kv'], c['pts'], c['wu'], [ch], c['width'], 0, 99) + "\n"); P.stdin.flush()
    f = P.stdout.readline().split()
    if not f: print("DIED", seed, n); break
    if f[2] == '18446744073709551615': st['refused chart'] += 1; continue
    tms[c['p']].append(float(f[1]))
    pts = [[tuple(Q(x) for x in p) for p in r] for r in c['pts']]
    if c['width']:
        W = Q(c['width']); pts = [[tuple(x + W * R.choice([-1, 1]) * fmpq(999, 1000) for x in p) for p in r] for r in pts]
    wall = Wall(c['p'], c['q'], c['ku'], c['kv'], pts, c['wu'])
    for x, r in zip(ch, f[3:]):
        key = (c['p'], c['sp'])
        if r == '-': hist[key + ('no',)] += 1; st['left'] += 1; continue
        lo, hi = map(unbits, r.split(':'))
        if x[1] == wall.kv[0] or Q(x[1]) == wall.kv[0]: st['lowest'] += 1; assert lo == hi == 0; continue
        hist[key + ('yes',)] += 1; st['read'] += 1
        try: T = wall.along(min(x[0], x[2]), max(x[0], x[2]), x[1])
        except AssertionError: st['undecided'] += 1; continue
        if not T.is_finite(): st['undecided'] += 1; continue
        if not (arb(Q(lo)) <= T and T <= arb(Q(hi))):
            st['MISS'] += 1; print("MISS", seed, n, x, lo, hi, T.str(25), c['p'], c['q'], c['sp'], c['size'], c['far']); continue
        if hi > lo:
            t = float(((T - arb(Q(lo))) / (arb(Q(hi)) - arb(Q(lo)))).mid()); near.append(min(t, 1 - t))
            if not c['width'] and c['far'] == 0: relw[c['p']].append((hi - lo) / max(abs(lo), abs(hi)))
near.sort()
if not near: near=[0.5]
q = lambda v, t: sorted(v)[min(len(v) - 1, int(t * len(v)))]
print(json.dumps(dict(seed=seed, cases=n, st=st, nearest=near[:2], p1=q(near, .01), med=q(near, .5), relw={k: ['%.0e' % q(v, t) for t in (.5, 1)] for k, v in sorted(relw.items())}, ms={k: [round(q(v, t), 1) for t in (.5, 1)] for k, v in sorted(tms.items())}, hist={str(k): v for k, v in sorted(hist.items())})))
