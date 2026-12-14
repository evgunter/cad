#!/usr/bin/env python3
"""Review lane r1 (delta): what the f64 walk answers on the `delta
shallow` grid of a dump: kind x sine -> steep / band / the refusal."""
import sys, re, collections
runs={}; cross={}
for l in open(sys.argv[1]):
    q=l.rstrip('\n').split('|')
    if l.startswith('RUN|') and q[2]==sys.argv[2]: runs[q[1]]=q[3]
    if l.startswith('CROSS|') and q[2]==sys.argv[2]: cross[q[1]]='|'.join(q[3:])
rows=collections.defaultdict(dict)
for lab,c in cross.items():
    m=re.match(r'delta shallow (near|far) (\w+) \(([^)]*)\) sin=(\S+)', lab)
    if not m: continue
    key=f"{m.group(1)} {m.group(2)} ({m.group(3)})"
    if c.startswith('refusal'):
        f=re.search(r'fault: (\w+)(\((\w+))?( \{ row: "(\w+)")?', c)
        cell=(f.group(3) or f.group(1)) if f else '?'
        if 'spline_composite_posed' in c: cell='SlopePose'
        if 'bracket_band' in c: cell+='@band'
    else:
        cl=re.findall(r',(steep|band|joined|end);', runs.get(lab,''))
        on=re.findall(r'meeting:(\w+)', c)
        cell='/'.join(sorted(set(cl))) + ':' + '/'.join(sorted(set(on)))
    rows[key][float(m.group(4))]=cell
sines=sorted({s for r in rows.values() for s in r}, reverse=True)
print('fixture'.ljust(34)+' '.join(f"{s:<13g}" for s in sines))
for k in rows: print(k.ljust(34)+' '.join(rows[k].get(s,'-')[:13].ljust(13) for s in sines))
