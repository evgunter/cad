"""history.py's table with the questions under no other told rightly: a question
under a stage of another question is under it. history_fix.py <warm> <cold> <charged warm> <charged cold>"""
import sys, os, glob
import numpy as np
def rows(d, least):
    out = {}; every = 0
    for f in glob.glob(d + '/*.tsv'):
        test, up, keep = '?', {}, []
        for l in open(f, errors='replace'):
            p = l.rstrip('\n').split('\t')
            if p[0] == 'T': test = p[3]
            elif p[0] in 'QD' and len(p) > 22:
                up[p[1]] = (p[0], p[2])
                if p[0] == 'Q' and p[12] == '1': keep.append((p[1], p[2], p[4], int(p[7]), p[8], int(p[16]) + 2 * int(p[13]), int(p[19]) + int(p[20])))
        if test == '?': continue
        for s, par, n, spent, end, c, memo in keep:
            missing = False
            while par in up and up[par][0] != 'Q': par = up[par][1]
            if par == '0': out[(test, s, n)] = (c, memo, spent, end)
            elif par not in up: every += 1
    return out, every
R = [rows(d, 0) for d in sys.argv[1:5]]
lost = [r[1] for r in R]; R = [r[0] for r in R]
keys = [k for k in R[0] if all(k in r for r in R)]
print(len(R[0]), 'under no other in the first run,', len(keys), 'in all;', lost, 'left out, their holder not in the log')
print('steps and endings agree in', sum(len({r[k][2:] for r in R}) == 1 for k in keys))
big = [k for k in keys if R[1][k][0] >= 40000]
for title, g in (('all', big), ('memo readers', [k for k in big if R[1][k][1]])):
    c = np.array([[r[k][0] for r in R] for k in g], float)
    far = np.maximum(c[:, 0], c[:, 1]) / np.maximum(np.minimum(c[:, 0], c[:, 1]), 1); up = c[:, 3] / c[:, 1]
    q = lambda x: ' '.join(f'{v:.4g}' for v in (*np.quantile(x, (.5, .9, .99)), x.max()))
    print(f'{title}: n {len(g)}; cold over warm p50 p90 p99 most {q(c[:,1] / np.maximum(c[:,0], 1))}; moved twice {np.mean(far > 2):.2%} ten times {np.mean(far > 10):.2%}; charged differs in {np.sum(c[:,2] != c[:,3])}; charged over cold {q(up)}, sums {c.sum(0)}')
    i = np.argsort(-far)[:3]
    for j in i: print('   ', c[j], g[j])
