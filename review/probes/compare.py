"""compare.py TRUTH RATES : every enclosure against the truth of each member."""
import sys, struct, collections, math
from mpmath import mp, mpf
mp.dps = 36
h = lambda s: struct.unpack('>d', bytes.fromhex(s))[0]
import os
stated = {l.split()[1]: l.split()[3] for l in open(sys.argv[1].replace('.truth', '.txt')) if l.startswith('case')}  # a loop that states no vertices closes no vector area
truth = collections.defaultdict(list)
for l in open(sys.argv[1]):
    p = l.split(); truth[p[0]].append([mpf(x) for x in p[4:]])
n = miss = whole = errs = 0; kinds = collections.Counter(); rows = []; widths = collections.defaultdict(list); fails = collections.Counter(); wl = collections.Counter()
names = ['one'] * 9 + ['shift', 'scale', 'turn', 'ratio', 'own', 'all', 'some']
for l in open(sys.argv[2]):
    p = l.split(); c, k = p[0], int(p[1])
    if p[2] != 'ok': errs += 1; fails[p[3][:40]] += 1; continue
    v = [h(x) for x in p[3:]]; T = truth[c]; S = (len(T[0]) - 2) // 2
    for j, (lo, hi) in enumerate(zip(v[::2], v[1::2])):
        if j < 2 and k or stated[c] == '0' and j % 2: continue
        what = ['area', 'flux', 'area rate', 'flux rate'][j]
        ts = [t[j] if j < 2 else t[2 + (j - 2) * S + k] for t in T]
        if any(x != x for x in ts): kinds['nan truth'] += 1; continue
        n += 1
        if lo == -math.inf or hi == math.inf or lo != lo: whole += 1; wl[c] += 1; continue
        d = max(max(lo - t, t - hi) for t in ts)
        size = float(abs(T[0][0])) if j % 2 == 0 else float(abs(T[0][0])) ** 1.5
        if d > 1e-19 * max(1, abs(ts[0]), size): miss += 1; kinds[what + ' ' + names[k] if j > 1 else what] += 1; rows.append((float(d), float(d / (hi - lo)) if hi > lo else 0, c, k, what, mp.nstr(ts[0], 17), lo, hi))
        size = float(abs(T[0][0])) if j % 2 == 0 else float(abs(T[0][0])) ** 1.5
        if j > 1: widths[what].append(float((hi - lo) / size))
print(sys.argv[2], 'enclosures', n, 'missed', miss, 'whole line', whole, 'on', len(wl), 'faces; refused', errs, dict(fails), dict(kinds))
for r in sorted(rows, reverse=True)[:int(sys.argv[3]) if len(sys.argv) > 3 else 12]: print('  by %.2e (%.2g of its width) %s seed %d %s truth %s [%r, %r]' % r)
for w, x in widths.items():
    x.sort(); print('  width', w, 'median %.1e worst tenth %.1e most %.1e' % (x[len(x) // 2], x[9 * len(x) // 10], x[-1]))
if whole: print('  whole line, by face:', [(c, m) for c, m in wl.most_common(8)])
