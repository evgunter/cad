"""Work by operation: ops.py <suite>=<dir> ...   (`O` frames under no other; the
count is interval operations and two a margin, as the thread's memos had it,
and in brackets by the operation's list, `once.py`)"""
import sys, glob
import numpy as np
from collections import defaultdict
def rows(d):
    out = []; free = [0, 0]
    for f in glob.glob(d + '/*.tsv'):
        test = '?'; marks = []; mine = []
        for l in open(f, errors='replace'):
            p = l.rstrip('\n').split('\t')
            if p[0] == 'T': test = p[3].split('::', 1)[-1]; continue
            if p[0] == 'D' and p[4].startswith(('scene:', 'cut:')): marks.append((int(p[1]), p[4]))
            if p[0] != 'O' or len(p) < 35 or not p[34].startswith('outer=1;'): continue
            a = dict(x.split('=', 1) for x in p[34].split(';') if x)
            most = next(((k[5:], int(v)) for k, v in a.items() if k.startswith('most!')), ('-', 0))
            g = lambda k: int(a.get(k, 0))
            mine.append(dict(seq=int(p[1]), op=p[4], raw=int(p[26]), lst=int(p[33]), n=g('n'), sum=g('sum'), sumb=g('sumb'), read=g('read'), readb=g('readb'), refine=g('refine'), refineb=g('refineb'), most=most, end=p[8], test=test))
        marks.sort()
        for r in mine:
            # A scene's mark stands after what was asked for it.
            m = [(s, n) for s, n in marks if n.startswith('scene:')]
            if len(m) > 1: r['test'] = next((n for s, n in m if s > r['seq']), 'after the last scene')
        out += mine
    return out
Q = lambda x: ' '.join(f'{v:.3g}' for v in (*np.quantile(x, (.1, .5, .9, .99)), max(x))) if len(x) else '-'
for a in sys.argv[1:]:
    name, d = a.split('='); R = rows(d); tot = sum(r['raw'] for r in R); totl = sum(r['lst'] for r in R)
    if not R: print(name, 'no operation'); continue
    s = lambda k: sum(r[k] for r in R)
    print(f'\n== {name}: {len(R)} operations, {tot:.4g} ({totl:.4g}); first readings {s("read")/tot:.1%} ({s("readb")/totl:.1%}), refining {s("refine")/tot:.1%} ({s("refineb")/totl:.1%}), other questions {(s("sum")-s("read")-s("refine"))/tot:.1%}, under no question {1-s("sum")/tot:.1%} ({1-s("sumb")/totl:.1%})')
    print(f'  an operation p10 p50 p90 p99 most: {Q([r["raw"] for r in R])} ({Q([r["lst"] for r in R])}); questions in it {Q([r["n"] for r in R])}')
    for lo in (10**6, 10**8):
        B = [r for r in R if r['raw'] >= lo]
        if B: print(f'  of {lo:.0e} and more: {len(B)}, {sum(r["raw"] for r in B)/tot:.1%} of the work; the dearest question\'s share p10 p50 p90 p99 most {Q([r["most"][1]/r["raw"] for r in B])}; it is over half in {np.mean([r["most"][1] > r["raw"]/2 for r in B]):.0%}; questions in it {Q([r["n"] for r in B])}')
    by = defaultdict(list)
    for r in R: by[r['op']].append(r)
    for op, g in sorted(by.items(), key=lambda x: -sum(r['raw'] for r in x[1]))[:14]:
        T = max(sum(r['raw'] for r in g), 1)
        print(f'  {op:42s} n {len(g):6d} work {T/tot:6.1%} p50 p90 most {np.median([r["raw"] for r in g]):.3g} {np.quantile([r["raw"] for r in g], .9):.3g} {max(r["raw"] for r in g):.3g}; reading {sum(r["read"] for r in g)/T:.0%} refining {sum(r["refine"] for r in g)/T:.0%}; most questions {max(r["n"] for r in g):,}')
    print('  dearest: work (by list), first reading, refining, questions, the dearest question and its share')
    for r in sorted(R, key=lambda r: -r['raw'])[:20]:
        print(f'    {r["raw"]:.3g} ({r["lst"]:.3g}) read {r["read"]/r["raw"]:.0%} refine {r["refine"]/r["raw"]:.0%} n {r["n"]:,} {r["most"][0]} {r["most"][1]/r["raw"]:.0%} | {r["op"]} {r["end"]} | {r["test"][:90]}')
