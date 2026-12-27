"""Reading and searching by operation that answers: reading.py <suite>=<dir> ...

Reading: volumes' first readings, each face read once more, the structural
checks whole, and a counter's work before its first charge where nothing else
holds it (a found curve's first hull, an image's first build).
Searching, wide: all the rest. Narrow: what is left of the outermost questions
(the faces read once more lie inside a volume's refining, and are taken out)."""
import sys, glob
import numpy as np
from collections import defaultdict
def rows(d):
    out = []
    for f in glob.glob(d + '/*.tsv'):
        test = '?'; marks = []; mine = []
        for l in open(f, errors='replace'):
            p = l.rstrip('\n').split('\t')
            if p[0] == 'T': test = p[3].split('::', 1)[-1]; continue
            if p[0] == 'D' and p[4].startswith(('scene:', 'plate:')): marks.append((int(p[1]), p[4], int(p[26]), int(p[33]), {k: int(v) for k, v in (x.split('=', 1) for x in p[34].split(';') if x)}))
            if p[0] != 'O' or len(p) < 35 or not p[34].startswith('outer=1;') or p[8] == 'refused': continue
            a = {k: int(v) for k, v in (x.split('=', 1) for x in p[34].split(';') if x)}
            w = int(p[26]); parts = [a['reading'], a['again'], a['checks'], a['first']]; R = sum(parts)
            mine.append(dict(op=p[4], w=w, parts=parts, R=R, wide=w - R, narrow=max(a['search'] - a['again'], 0), checked=a['checked'], faces=a['most_faces'], n=a.get('n', 0), seq=int(p[1]), test=test))
        marks.sort()
        for r in mine:
            m = [(s, n) for s, n, *_ in marks if n.startswith('scene:')]
            if len(m) > 1: r['test'] = next((n for s, n in m if s > r['seq']), 'after')
            k = [n for s, n, *_ in marks if n.startswith('plate:') and s < r['seq']]
            if k: r['plate'] = k[-1]
        out += mine
    return out
Q = lambda x: ' '.join(f'{v:.3g}' for v in (*np.quantile(x, (.1, .5, .9, .99)), max(x))) if len(x) else '-'
div = lambda a, b: a / b if b else (np.inf if a else 0)
if __name__ == '__main__':
    for arg in sys.argv[1:]:
        name, d = arg.split('='); R = rows(d); T = sum(r['w'] for r in R)
        print(f'\n== {name}: {len(R)} operations that answer, {T:.4g}; of the work, first readings, faces again, checks, before a first charge: ' + ', '.join(f'{sum(r["parts"][i] for r in R)/T:.1%}' for i in range(4)) + f'; questions outside them {sum(r["narrow"] for r in R)/T:.1%}; under none of these {sum(r["wide"]-r["narrow"] for r in R)/T:.1%}; questions inside the checks {sum(r["checked"] for r in R)/T:.1%}')
        for lo in (1e4, 1e6, 1e8):
            B = [r for r in R if r['w'] >= lo]
            if not B: continue
            print(f'  {lo:.0e} and more: {len(B)}; reading none in {np.mean([r["R"] == 0 for r in B]):.0%}; where some, searching over reading p10 p50 p90 p99 most: wide {Q([r["wide"]/r["R"] for r in B if r["R"]])}; narrow {Q([r["narrow"]/r["R"] for r in B if r["R"]])}; summed {div(sum(r["wide"] for r in B), sum(r["R"] for r in B)):.3g}, {div(sum(r["narrow"] for r in B), sum(r["R"] for r in B)):.3g}')
        print('  by the most faces that one volume of it reads: operations, reading p50, wide p50, narrow p50, wide over reading p50 p90, narrow over reading p50 p90')
        for lo, hi in ((1, 7), (7, 13), (13, 31), (31, 101), (101, 301), (301, 10**9)):
            B = [r for r in R if lo <= r['faces'] < hi and r['R']]
            if B: print(f'    {lo}-{hi-1 if hi < 10**9 else ""}: {len(B)}, {np.median([r["R"] for r in B]):.3g}, {np.median([r["wide"] for r in B]):.3g}, {np.median([r["narrow"] for r in B]):.3g}, ' + ', '.join(f'{v:.3g}' for k in ('wide', 'narrow') for v in np.quantile([r[k]/r['R'] for r in B], (.5, .9))))
        by = defaultdict(list)
        for r in R: by[r['op']].append(r)
        for op, g in sorted(by.items(), key=lambda x: -sum(r['w'] for r in x[1]))[:12]:
            rd = [r for r in g if r['R']]
            print(f'    {op}: {len(g)}, none read in {len(g)-len(rd)}; summed wide {div(sum(r["wide"] for r in g), sum(r["R"] for r in g)):.3g} narrow {div(sum(r["narrow"] for r in g), sum(r["R"] for r in g)):.3g}; wide p50 p90 most {Q([r["wide"]/r["R"] for r in rd])}')
        print('  furthest, of 10 million and more: over reading wide, narrow; work, reading')
        for r in sorted((r for r in R if r['w'] >= 1e7 and r['R']), key=lambda r: -div(r['narrow'], r['R']))[:12]:
            print(f'    {div(r["wide"], r["R"]):.3g} {div(r["narrow"], r["R"]):.3g} {r["w"]:.3g} {r["R"]:.3g} {r["op"]} faces {r["faces"]} | {r["test"][:80]}')
