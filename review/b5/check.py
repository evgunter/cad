import sys, json, collections
from fractions import Fraction as Fr
from decimal import Decimal
stem, outf = sys.argv[1], sys.argv[2]
ver = len(sys.argv) > 3
T = {}; C = {}
for l in open(stem+'.truth'): d = json.loads(l); T[d['id']] = d
for l in open(stem+'.json'): d = json.loads(l); C[d['id']] = d
cnt = collections.Counter(); worst = {}; miss = []; refus = collections.Counter(); byid = collections.defaultdict(dict)
fr = lambda s: Fr(Decimal(s))
for l in open(outf):
    w = l.split(); byid[int(w[1])].setdefault(w[0], []).append(w[2:])
def size(c):
    a, k = c['head'][:2]; r = a*a*max(1, k); pl = sum(abs(x) for x in c['head'][2:5]); return [r, r*(a*max(1,k)+pl)]
def w_(k, v, info):
    if k not in worst or v > worst[k][0]: worst[k] = (v, info)
np_ = lambda c: sum(len(p) for _, p in c['loops'])
def pname(c, s):
    n = np_(c)
    if s < 7: return ['a', 'k', 'cx', 'cy', 'cz', 'lean', 'az'][s]
    if s < 7+3*n: return ['pl.lean', 'pl.about', 'pl.d'][(s-7) % 3]
    return 'off'
for i, r in sorted(byid.items()):
    c, t = C[i], T[i]; sz = size(c)
    if c['against']:
        neg = lambda x: x[1:] if x[0] == '-' else '-'+x
        t = dict(val=[t['val'][0], neg(t['val'][1])], rate=[[x, neg(y)] for x, y in t['rate']])
    for k in 'FE IE CE DE BE dE bE P'.split():
        for x in r.get(k, []): refus[(k, x[-1][:60] if x else '')] += 1
    for a, b in (('F', 'D'), ('I', 'B')):
        ok, d = a in r, b in r
        cnt[f'{a}{int(ok)} {b}{int(d)}' + (f" C{int('C' in r)}")] += 1
        if ok and d: cnt[a+b+(' same' if r[a] == r[b] else ' DIFFER')] += 1
        if ok and not d: print('READ AT', a, 'REFUSED AT', b, i, c['kind'], c['head'][:2], r[b+'E'])
        if 'C' in r and not d: print('CERT READ, DUAL REFUSED', b, i, c['kind'], c['head'][:2], r[b+'E'])
    for key in 'FD':
        if key in r:
            for q in (0, 1): w_((key, 'value', q), abs(float(fr(r[key][0][q])-fr(t['val'][q])))/sz[q], (i, c['kind'], c['head'][1]))
    for key in 'IBC':
        if key in r:
            for q in (0, 1):
                lo, hi = map(fr, r[key][0][2*q:2*q+2]); v = fr(t['val'][q]); cnt[key+' value encl'] += 1
                m = max(lo-v, v-hi)
                if m > 0: cnt[key+' value MISS'] += 1; miss.append((float(m)/sz[q], key, 'value', q, i, c['kind'], c['head'][1], 'width', float(hi-lo)/sz[q]))
    for x in r.get('d', []):
        s = int(x[0]); p = pname(c, s)
        if s == 1 and c['head'][1] == 1.: continue
        for q in (0, 1): w_(('d', 'off' if p == 'off' else 'rate', q), abs(float(fr(x[1+q])-fr(t['rate'][s][q])))/sz[q]/(1 if p != 'off' else 1/min(1,c['head'][1])), (i, c['kind'], c['head'][1], p))
    hasoff = any(any(p['off']) for _, pl in c['loops'] for p in pl)
    for x in r.get('b', []):
        s = int(x[0]); p = pname(c, s)
        if s == 1 and c['head'][1] == 1.: continue
        if hasoff and p != 'off': p += '/offband'
        if p == 'off' and 'nooff' in sys.argv: continue
        g = 'off' if p == 'off' else 'rate/offband' if hasoff else 'rate'
        for q in (0, 1):
            lo, hi = map(fr, x[1+2*q:3+2*q]); v = fr(t['rate'][s][q]); m = max(lo-v, v-hi); cnt['B '+g+' encl'] += 1
            w_(('b', g+' width', q), float(hi-lo)/sz[q], (i, c['kind'], c['head'][1], p))
            if m > 0: cnt['B '+g+' MISS'] += 1; miss.append((float(m)/sz[q], 'B', p, q, i, c['kind'], c['head'][1], 'width', float(hi-lo)/sz[q], s))
for k, v in sorted(cnt.items()): print(k, v)
for k, v in sorted(worst.items()): print(k, '%.2e' % v[0], v[1])
for k, v in refus.most_common(30): print(v, k)
miss.sort(key=lambda x: -x[0])
print(len(miss), 'misses'); [print(m) for m in miss[:25]]
