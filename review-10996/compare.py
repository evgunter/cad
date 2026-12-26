"""Pairs head's and main's `bool` runs by seed and operation.
Usage: compare.py head.txt main.txt"""
import re, sys
from collections import Counter
def read(f):
    out, text, wrong = {}, {}, []
    for l in open(f):
        m = re.match(r'CASE (\d+) \| (.*)', l)
        if m: text.setdefault(m[1], m[2][:230])
        m = re.match(r'  (\d+) (U|I|A-B|B-A)(\d) (\d+)ms (.*)', l)
        if m: out[(m[1], m[2], m[3])] = (int(m[4]), m[5])
        if re.search('WRONG|TURNS|TIER3|PANIC|NOVOL|TIMEOUT', l): wrong.append(l.strip()[:300])
    return out, text, wrong
(h, th, wh), (m, tm, wm) = read(sys.argv[1]), read(sys.argv[2])
c, pads, ratios = Counter(), [], []
kind = lambda s: 'V' if s.startswith('V ') else 'EMPTY' if s.startswith('EMPTY') else 'ERR'
for k in sorted(set(h) & set(m), key=lambda k: (int(k[0]), k)):
    a, b = h[k], m[k]; ka, kb = kind(a[1]), kind(b[1]); c[(ka, kb)] += 1
    if ka == kb == 'V':
        (va, pa), (vb, pb) = [tuple(map(float, re.match(r'V (\S+) ±(\S+)', x[1]).groups())) for x in (a, b)]
        if pb: pads.append(pa/pb)
        if abs(va-vb) > pa+pb+1e-9: print('VOLUMES APART', k, va, pa, vb, pb, th[k[0]])
        if b[0] > 200: ratios.append(a[0]/b[0])
    if ka != kb: print(f'{ka} on head, {kb} on main', k, '|', th[k[0]][:200], '|', (a if ka == 'ERR' else b)[1][:170])
print('(head, main):', dict(c))
med = lambda x: sorted(x)[len(x)//2] if x else None
print('pads head/main: median', med(pads), 'greatest', max(pads, default=None), '| time head/main: median', med(ratios), 'of', len(ratios))
print('head flags', *wh, sep='\n  '); print('main flags', *wm, sep='\n  ')
