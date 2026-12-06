import sys, collections
T = '/root/.local/share/cad-work/boxfinish-m4/tr22/'
tag = sys.argv[1]
FL = {1: 'hull', 2: 'select', 4: 'kink', 8: 'free', 16: 'opaque'}


def fl(n):
    return '+'.join(v for k, v in FL.items() if n & k) or 'plain'


n = 0
cls = collections.Counter()
byfl = collections.Counter()
bypred = collections.defaultdict(collections.Counter)
lin = collections.Counter()
for l in open(T + tag + '.tsv', errors='replace'):
    if not l.startswith('TZ4\t'):
        continue
    p = l.rstrip('\n').split('\t')
    n += 1
    if len(p) < 10:
        c = 'declines'
        cls[c] += 1
        bypred[p[2]][c] += 1
        byfl[(c, p[4][:40])] += 1
        continue
    w = float(p[3])
    f = int(p[4])
    lo, hi, cen, k, r = (float(x) for x in p[5:10])
    m = max(abs(lo), abs(hi))
    if m == 0:
        c = 'exactly [0,0]'
    elif m <= 1e-13:
        c = 'within 1e-13'
    elif m <= 1e-9:
        c = 'within 1e-9 (the band)'
    else:
        c = 'wider than the band'
    cls[c] += 1
    bypred[p[2]][c] += 1
    byfl[(c, fl(f))] += 1
    if m <= 1e-9:
        # how it cancelled: no coefficient and no remainder left, or a remainder
        if k == 0 and r == 0:
            lin['coefficients and remainder exactly 0'] += 1
        elif r <= 1e-13 * max(1.0, w):
            lin['remainder at rounding size (<= 1e-13)'] += 1
        else:
            lin['remainder larger (second order or a kink)'] += 1
print(tag, 'sampled tier-proved zeros over an undecided interval:', n)
for c, v in cls.most_common():
    print('  %-26s %8d %5.1f%%' % (c, v, 100 * v / n))
print('  in-band ones by how the form cancelled:', dict(lin))
print('  by path flags:')
for (c, f), v in sorted(byfl.items(), key=lambda kv: -kv[1])[:14]:
    print('    %-26s %-22s %8d %5.1f%%' % (c, f, v, 100 * v / n))
print('  predicates the reading leaves wider than the band:')
for pr, d in sorted(bypred.items(), key=lambda kv: -kv[1]['wider than the band'])[:10]:
    if d['wider than the band']:
        print('    %-36s left %7d of %7d' % (pr, d['wider than the band'], sum(d.values())))
