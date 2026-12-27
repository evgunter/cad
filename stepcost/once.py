"""A hit charged once a scope: once.py <warm> <cold by question> [cold by operation]

By scope (a question, a named question, an operation; those that no other of
their kind holds): is the count the same warm and cold, and how far over the
cold count is it. `one number`: an entry holds its whole count, each entry that
its computation read counted once in it. `list`: it holds its own work and what
it read, and a read charges what the scope has not been charged yet."""
import sys, glob
import numpy as np
from collections import Counter
WAYS = ['raw', 'each hit', 'one number', 'list', 'one number', 'list', 'one number', 'list']
def rows(d):
    out = {}
    for f in glob.glob(d + '/*.tsv'):
        test = '?'
        for l in open(f, errors='replace'):
            p = l.rstrip('\n').split('\t')
            if p[0] == 'T': test = p[3]; continue
            if p[0] not in 'QUO' or len(p) < 35 or p[12] != '1' or not p[34].startswith('outer=1;'): continue
            out[(p[0], test, p[1], p[4])] = ([int(x) for x in p[26:34]], p[34][8:16] == 'inside=1', p[7], p[8])
    return out
W, C = rows(sys.argv[1]), rows(sys.argv[2]); CO = rows(sys.argv[3]) if len(sys.argv) > 3 else {}
q = lambda x: ' '.join(f'{v:.4g}' for v in (*np.quantile(x, (.5, .9, .99)), x.max())) if len(x) else '-'
for kind, say, at in (('Q', 'questions', 2), ('U', 'named questions', 4), ('O', 'operations', 6)):
    cold = CO if kind == 'O' and CO else C
    keys = [k for k in W if k[0] == kind and k in C and k in cold and k[1] != '?']
    lone = sum(k[0] == kind for k in W) - len(keys)
    ins = sum(W[k][1] for k in keys)
    big = [k for k in keys if not W[k][1] and cold[k][0][0] >= 40000]
    print(f'\n== {say}: {len(keys)} joined ({lone} not; {ins} asked inside an entry, left out); endings agree in {sum(W[k][2:] == C[k][2:] for k in keys)}; {len(big)} of 40,000 and more')
    if not big: continue
    w, c, r = (np.array([d[k][0] for k in big], float) for d in (W, C, cold))
    raw = r[:, 0]; far = np.maximum(w[:, 0], raw) / np.maximum(np.minimum(w[:, 0], raw), 1)
    print(f'  today, cold over warm p50 p90 p99 most: {q(raw / np.maximum(w[:, 0], 1))}; moved twice {np.mean(far > 2):.2%}, ten times {np.mean(far > 10):.2%}; sums warm {w[:,0].sum():.4g} cold {raw.sum():.4g}')
    for i in (1, at, at + 1):
        d = np.abs(w[:, i] - c[:, i]); o = c[:, i] / raw
        print(f'  {WAYS[i]:10s}: same warm and cold {np.sum(d == 0)} of {len(big)}, else by at most {np.max(d / np.maximum(c[:, i], 1)):.3g}; over cold p50 p90 p99 most: {q(o)}; least {o.min():.4g}; sum {c[:, i].sum() / raw.sum():.4g}')
        for j in np.argsort(-d / np.maximum(c[:, i], 1))[:4]:
            if d[j]: print(f'        moves {w[j, i]:,.0f} -> {c[j, i]:,.0f}  {big[j][3]} {big[j][1]}')
        for j in np.argsort(-o)[:2]:
            print(f'        dearest {o[j]:.4g}: {c[j, i]:,.0f} over {raw[j]:,.0f}  {big[j][3]} {big[j][1]}')
    for j, k in enumerate(big):
        if 'a_lofted_kiss_cut_across' in k[1] and raw[j] > 2e8: print('  kiss', k[3], 'warm', *(f'{WAYS[i]} {w[j, i]:,.0f}' for i in (0, 1, at, at + 1)), '| cold', *(f'{WAYS[i]} {v:,.0f}' for i, v in ((0, raw[j]), (1, c[j, 1]), (at, c[j, at]), (at + 1, c[j, at + 1]))))
