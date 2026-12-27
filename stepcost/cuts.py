"""One body cut into faces several ways: cuts.py <dir>  (the count is interval
operations and two a margin; in brackets with nothing held before, by the list)"""
import sys, glob
T = {}
for f in glob.glob(sys.argv[1] + '/*.tsv'):
    for l in open(f):
        p = l.rstrip('\n').split('\t')
        if p[0] in 'DO' and len(p) > 34 and (p[4].startswith('cut:') or p[4] == 'mass_properties'):
            a = dict(x.split('=', 1) for x in p[34].split(';') if x); g = lambda k: int(a.get(k, 0))
            r = (int(p[26]), int(p[33]), g('read'), g('readb'), g('refine'), g('refineb'), g('n'))
            if p[0] == 'O': last = r
            else: T[p[4]] = r if p[4].endswith('finish') else (last[0], last[1], *r[2:])
print('| body | cut in | question | in all | first reading | refining | questions |\n|---|---|---|---|---|---|---|')
for k in sorted(T, key=lambda k: (k.split(':')[1], k.split(':')[3], int(k.split(':')[2]))):
    _, b, n, w = k.split(':'); r = T[k]
    print(f'| {b} | {n} | {w} | {r[0]:,} ({r[1]:,}) | {r[2]:,} ({r[3]:,}) | {r[4]:,} ({r[5]:,}) | {r[6]} |')
