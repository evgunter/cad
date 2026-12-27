"""How far a count moves with what was asked before, and whether charging a
memo's hits holds it still.

history.py <warm> <cold> <charged warm> <charged cold> [least count]
Four runs of one build over the same tests, joined by test, place and name.
The count: interval operations and margins, a margin as `M` of them.
"""
import sys
from collections import defaultdict
import numpy as np
from read import load, wq

M = 2.0  # a margin takes about 50 ns, an interval operation 25
def count(l): return l['ival'] + M * l['decide']
def rows(d):
    out = {}
    import glob, os
    for f in glob.glob(os.path.join(d, '*.tsv')):
        by = {}
        for q in load(None, [f], kinds='Q')[0]:
            by[q.seq] = q
            q.outer = q.parent not in by  # parents close after children: settled below
        qs = by.values()
        for q in qs:
            q.outer = by.get(q.parent) is None
        for q in qs:
            # A test's own threads have no name to be joined by.
            if q.w == 1 and q.test: out[(q.test.split(' ')[-1], q.seq, q.name)] = q
    return out

runs = [rows(d) for d in sys.argv[1:5]]
least = float(sys.argv[5]) if len(sys.argv) > 5 else 40_000
keys = [k for k in runs[0] if all(k in r for r in runs[1:])]
print(len(runs[0]), 'questions in the first run,', len(keys), 'in all four')
same = [k for k in keys if len({r[k].spent for r in runs}) == 1 and len({r[k].end for r in runs}) == 1]
print('today\'s steps and the ending agree in', len(same))
big = [k for k in same if runs[1][k].outer and count(runs[1][k].leaf) >= least]
C = {k: [count(r[k].leaf) for r in runs] for k in big}
def say(what, x):
    a, b, c = np.quantile(x, (.5, .9, .99)) if len(x) else (0, 0, 0)
    print(f'  {what:52s} n={len(x):6d} p50 {a:.4g} p90 {b:.4g} p99 {c:.4g} most {max(x, default=0):.4g}')
memo = [k for k in big if runs[1][k].leaf['hit'] + runs[1][k].leaf['miss'] > 0]
for title, g in (('all of them', big), ('those that read a certification memo', memo)):
    print(f'== questions under no other that count {least:,.0f} and more: {title}')
    say('cold over warm', [C[k][1] / max(C[k][0], 1) for k in g])
    say('charged warm, apart from charged cold (relative)', [abs(C[k][2] - C[k][3]) / C[k][3] for k in g])
    say('charged over cold', [C[k][3] / C[k][1] for k in g])
    print('  charged the same to the last operation:', sum(C[k][2] == C[k][3] for k in g), 'of', len(g))
print('\nthe twenty that weigh most and read a certification memo: warm, cold, charged warm, charged cold; hits and misses warm, cold')
for k in sorted(memo, key=lambda k: -C[k][1])[:20]:
    a, b = runs[0][k].leaf, runs[1][k].leaf
    print('  ' + ' '.join(f'{x:13,.0f}' for x in C[k]), f' {a["hit"]}/{a["miss"]} {b["hit"]}/{b["miss"]}  {k[2]} {k[0]}')
print('\nmoved most, cold over warm:')
for k in sorted(big, key=lambda k: -C[k][1] / max(C[k][0], 1))[:12]:
    print('  ' + ' '.join(f'{x:13,.0f}' for x in C[k]), f' {C[k][1] / max(C[k][0], 1):.3g} times  {k[2]} {k[0]}')
# A cap in the new unit: today's size at the search's middle cost of a step.
per, over = defaultdict(list), defaultdict(lambda: [0, 0, 0, 0.0])
for k in same:
    q = runs[1][k]
    if q.cap and q.spent and q.cap < 1 << 40: per[k[2]].append(count(q.leaf) / q.spent)
mid = {n: np.median(x) for n, x in per.items()}
for k in same:
    q = runs[1][k]
    if k[2] in per and q.cap < 1 << 40:
        cap = q.cap * mid[k[2]]
        c = [count(r[k].leaf) for r in runs]
        o = over[k[2]]
        o[0] += 1
        o[1] += (c[0] > cap) != (c[1] > cap)
        o[2] += (c[2] > cap) != (c[3] > cap)
        o[3] = max(o[3], c[1] / max(cap, 1))
print('\nat a cap of today\'s size times the median step: questions; over it cold and not warm, or the other way; the same when charged; nearest to it')
for n, o in sorted(over.items(), key=lambda x: (-x[1][1], -x[1][3]))[:20]:
    print(f'  {n:44s} {o[0]:8d} {o[1]:4d} {o[2]:4d} {o[3]:.3g}')
# Whatever the cap: how many move at all, and by how much.
for title, g in (('all', big), ('memo readers', memo)):
    far = np.array([max(C[k][:2]) / max(min(C[k][:2]), 1) for k in g] or [1.0])
    print(f'\n{title}: moved by history at all {np.mean(far > 1):.2%}, by a tenth {np.mean(far > 1.1):.2%}, twice {np.mean(far > 2):.2%}, ten times {np.mean(far > 10):.2%} of {len(g)}')
    dear = np.array([C[k][3] / C[k][1] for k in g] or [1.0])
    print(f'{title}: charged over cold more than twice {np.mean(dear > 2):.2%}, ten times {np.mean(dear > 10):.2%}; charged warm less than charged cold in {sum(C[k][2] < C[k][3] for k in g)}, more in {sum(C[k][2] > C[k][3] for k in g)}')
tot = np.array([C[k] for k in big]).sum(0)
print(f'all together: warm {tot[0]:.4g}, cold {tot[1]:.4g}, charged {tot[3]:.4g}')
for k in sorted(big, key=lambda k: -C[k][3] / C[k][1])[:6]:
    print('  dearest charge ' + ' '.join(f'{x:13,.0f}' for x in C[k]), f' {k[2]} {k[0]}')
