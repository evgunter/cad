"""Pairs two runs of review_arc: head, base. Round by round widths, time, work, end; apart."""
import sys, collections
def rd(fs):
    o = {}
    for f in fs.split(','):
        for l in open(f):
            if l.startswith('RUN'):
                a = l.split('|'); t = a[0].split()
                o[t[1], t[2], t[3], t[4], t[5], t[6]] = dict(end=t[7], rounds=int(t[9]), spent=int(t[11]), ms=float(t[13]), r=[tuple(map(float, x.split(':'))) for x in a[1].split()])
    return o
h, b = rd(sys.argv[1]), rd(sys.argv[2]); long = len(sys.argv) > 3; S = collections.defaultdict(list)
for k in h:
    if k not in b: print('only head', k); continue
    x, y = h[k], b[k]
    if (x['end'] == 'ERR') != (y['end'] == 'ERR'): print('ONE ERRS', k, x['end'], y['end'])
    if not x['r'] or not y['r']: continue
    lo, hi = max(max(r[0] for r in x['r']), max(r[0] for r in y['r'])), min(min(r[1] for r in x['r']), min(r[1] for r in y['r']))
    if lo > hi: print('APART', k, lo - hi)
    wx, wy = min(r[1] - r[0] for r in x['r']), min(r[1] - r[0] for r in y['r'])
    S[k[1]].append((wx / wy if wy else 1, x['ms'] / y['ms'], k, wx, wy, x, y))
for w, s in S.items():
    q = sorted(t[0] for t in s); m = sorted(t[1] for t in s)
    print('%-14s %3d best width head/base %.1e %.1e %.1e | time %.2f %.2f %.2f' % (w, len(s), q[0], q[len(q)//2], q[-1], m[0], m[len(m)//2], m[-1]))
    for t in sorted(s, reverse=True)[:3 if not long else 99]:
        if t[0] > 1.05 or long: print('     ', t[2][0], *t[2][2:], 'width %.1e base %.1e' % (t[3], t[4]), t[5]['end'], t[5]['rounds'], 'base', t[6]['end'], t[6]['rounds'], 'ms %.0f base %.0f' % (t[5]['ms'], t[6]['ms']), 'spent', t[5]['spent'], t[6]['spent'])
