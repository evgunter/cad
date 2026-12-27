"""The questions that a user would name (`U`), answered and refused:
named.py <suite>=<dir> ...   (one that another of its name holds is left out)"""
import sys, glob, re
import numpy as np
from collections import defaultdict, Counter
R = defaultdict(list)
for a in sys.argv[1:]:
    suite, d = a.split('=')
    for f in glob.glob(d + '/*.tsv'):
        test = '?'; below = []; marks = []; mine = []
        for l in open(f, errors='replace'):
            p = l.rstrip('\n').split('\t')
            if p[0] == 'T': test = p[3].split('::', 1)[-1]; continue
            if p[0] == 'D' and p[4].startswith('scene:'): marks.append((int(p[1]), p[4]))
            body = p[0] == 'Q' and p[4] == 'embedding' and p[12] == '1' and len(p) > 34
            if not body and (p[0] != 'U' or len(p) < 35): continue
            if body: p[8] = 'refused' if p[8] == 'cap' else p[8]; p[4] = 'embedding, the search'; p[34] += 'cap!max_cell_pairs=%s;' % p[6] if p[8] == 'refused' and int(p[7]) >= int(p[6]) else ''
            # Frames are written as they close, so what lies deeper and earlier is held.
            r = dict(name=p[4], seq=int(p[1]), depth=int(p[3]), end=p[8], raw=int(p[26]), lst=int(p[31]), cap=next((x[4:] for x in p[34].split(';') if x.startswith('cap!') and not x.endswith('=0')), ''), why=p[35] if len(p) > 35 else '', test=test, suite=suite, held=False)
            while below and below[-1]['depth'] > r['depth']:
                b = below.pop()
                if b['name'] == r['name']: b['held'] = True
                else: r.setdefault('kept', []).append(b)
            below += r.pop('kept', [])[::-1] + [r]; mine.append(r)
        marks.sort()
        for r in mine:
            # A scene's mark stands after what was asked for it.
            if len(marks) > 1: r['test'] = next((n for s, n in marks if s > r['seq']), 'after the last scene')
            told = re.search(r'Capped|RanOut|Budget \{', r['why'])
            if r['end'] == 'refused' and not r['cap'] and told:
                n = re.search(r'name: "(\w+)"', r['why']); r['cap'] = 'by its text: ' + (n[1] if n else r['why'][:60])
            if not r['held']: R[r['name']].append(r)
Q = lambda g: ' '.join(f'{v:.3g}' for v in (*np.quantile([r['raw'] for r in g], (.5, .9, .99)), max(r['raw'] for r in g)))
for name, g in R.items():
    ok = [r for r in g if r['end'] != 'refused']; no = [r for r in g if r['end'] == 'refused']; capped = [r for r in no if r['cap']]
    print(f'\n== {name}: {len(ok)} answered, p50 p90 p99 most {Q(ok) if ok else "-"}; {len(no)} refused, {Q(no) if no else "-"}; {len(capped)} of them after a cap ran out inside, {Q(capped) if capped else "-"}')
    print('  caps that ran out in the refused:', dict(Counter(r['cap'] for r in capped).most_common(8)))
    seen = Counter()
    for title, h, n in (('answered', ok, 6), ('refused after a cap', capped, 10), ('refused, no cap', [r for r in no if not r['cap']], 4)):
        print(' ', title); seen.clear()
        for r in sorted(h, key=lambda r: -r['raw']):
            if seen[r['test']] >= 1 or sum(seen.values()) >= n: continue
            seen[r['test']] += 1
            print(f'    {r["raw"]:.3g} ({r["lst"]:.3g}) {r["suite"]} {r["test"][:80]} {"cap " + r["cap"] if r["cap"] else ""} {r["why"][:150]}')
