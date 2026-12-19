#!/usr/bin/env python3
"""Delta analysis: base -> yes / no, with the pointwise fit of the DESIGNED candidate computed exactly (30 digits)."""
import sys, json, struct, collections, math
from mpmath import mp, mpf, sqrt
mp.dps = 30
eps = float(sys.argv[1]); stem = sys.argv[2]; which = sys.argv[3]; K = 10
BOXREACH = 16*1.1102230246251565e-16*1e3/((K-1)*eps)
f = lambda x: mpf(struct.unpack('>d', bytes.fromhex(x))[0])
ff = lambda x: struct.unpack('>d', bytes.fromhex(x))[0]
sub = lambda a, b: (a[0]-b[0], a[1]-b[1]); add = lambda a, b: (a[0]+b[0], a[1]+b[1]); mul = lambda a, s: (a[0]*s, a[1]*s)
nrm = lambda a: sqrt(a[0]*a[0]+a[1]*a[1]); dot = lambda a, b: a[0]*b[0]+a[1]*b[1]; perp = lambda a: (-a[1], a[0])
def exact(line, d, o):
    t = line.split(); r = None; legs = []
    Pd = (mpf(o['centre'][0]), mpf(o['centre'][1]))
    def arc(i, typ): 
        O = (f(t[i]), f(t[i+1])); A = (f(t[i+3]), f(t[i+4])); R = nrm(sub(A, O))
        return dict(k='C', O=O, A=A, R=R, typ=typ)
    def lin(ip, idr, typ):
        A = (f(t[ip]), f(t[ip+1])); dr = (f(t[idr]), f(t[idr+1])); dr = mul(dr, 1/nrm(dr)); return dict(k='L', A=A, t=dr, typ=typ)
    if t[0] == 'AA': legs = [arc(1, d['tin']), arc(7, d['tout'])]; r = f(t[6])
    elif t[0] == 'LA': legs = [lin(1, 3, 'L'), arc(6, d['tout'])]; r = f(t[5])
    else: legs = [arc(1, d['tin']), lin(9, 7, 'L')]; r = f(t[6])
    for L in legs:
        if L['k'] == 'C': L['rho'] = L['R'] - r if L['typ'] == 'N' else L['R'] + r
        else:
            n = perp(L['t']); side = 1 if dot(sub(Pd, L['A']), n) > 0 else -1; L['n'] = mul(n, side); L['q'] = add(L['A'], mul(L['n'], r))
    a, b = legs
    if a['k'] == 'C' and b['k'] == 'C':
        dv = sub(b['O'], a['O']); dd = nrm(dv); al = (dd*dd+a['rho']**2-b['rho']**2)/(2*dd); h2 = a['rho']**2-al*al
        if h2 <= 0: return None
        h = sqrt(h2); e = mul(dv, 1/dd); cs = [add(add(a['O'], mul(e, al)), mul(perp(e), s*h)) for s in (1, -1)]
    else:
        Ln, Cc = (a, b) if a['k'] == 'L' else (b, a)
        hh = dot(sub(Cc['O'], Ln['q']), perp(Ln['t'])); h2 = Cc['rho']**2-hh*hh
        if h2 <= 0: return None
        h = sqrt(h2); foot = sub(Cc['O'], mul(perp(Ln['t']), hh)); cs = [add(foot, mul(Ln['t'], s*h)) for s in (1, -1)]
    cs.sort(key=lambda c: nrm(sub(c, Pd))); P, P2 = cs; spread = nrm(sub(P, P2))
    us = []
    for L in legs:
        if L['k'] == 'C':
            v = sub(P, L['O']); v = mul(v, 1/nrm(v)); us.append(v if L['typ'] == 'N' else mul(v, -1))
        else: us.append(mul(L['n'], -1))
    cosw = dot(us[0], us[1]); half = sqrt(max(mpf(0), (1+cosw)/2))
    res = dict(cos=float(cosw), coshalf=float(half), spread=float(spread), legs=[])
    for k, L in enumerate(legs):
        other = legs[1-k]; run = o['run_'+('in' if k == 0 else 'out')]
        PA = add(L['O'], mul(sub(L['A'], L['O']), L['rho']/L['R'])) if L['k'] == 'C' else L['q']
        between = nrm(sub(PA, P)); 
        cl = abs(other['rho'] - nrm(sub(PA, other['O']))) if other['k'] == 'C' else abs(dot(sub(PA, other['q']), perp(other['t'])))
        useclear = cosw > 0 and between <= nrm(sub(PA, P2))
        m = float(cl if useclear else between) * (1 if run >= 0 else -1)
        res['legs'].append(dict(m=m, between=float(between), clear=float(cl), useclear=bool(useclear), far=bool(useclear and between > spread/2)))
    return res
J = [json.loads(l) for l in open(stem+'.jsonl')]; Bd = open(stem+'.bodies').read().split('\n')
X = open(stem+'.'+which).read().split('\n'); B = open(stem+'.b').read().split('\n')
def parse(l):
    t = l.split()
    if t[0] != 'OK': return dict(ok=False, v=t[1] if len(t) > 1 else t[0])
    n = int(t[1]); seg = l.split('|')[1].split(); cen = []; q = 0
    while q < len(seg):
        if seg[q] == 'L': q += 1; continue
        cen.append((ff(seg[q+1]), ff(seg[q+2]), ff(seg[q+3]))); q += 4
    return dict(ok=True, n=n, cen=cen, val=l.split('|')[2].strip()[4:])
tr = collections.Counter(); ex = collections.defaultdict(list)
for i, j in enumerate(J):
    pb, px = parse(B[i]), parse(X[i]); d, o = j['d'], j['o']
    if not pb['ok']:
        tr['refused->built' if px['ok'] else 'refused->refused'] += 1; continue
    E = exact(Bd[i], d, o) if o.get('centre') else None
    def fil(p):
        c = [c for c in p['cen'] if c[2] == d['r']]
        return c[0] if c else None
    if not px['ok']:
        key = 'built->refused: '
        if px['v'] == 'NCP:NearHalfTurn' or 'NearHalfTurn' in px['v']:
            key += 'NearHalfTurn, ' + ('inside 2*asin(box/reach)' if E and E['coshalf'] <= 1.05*BOXREACH else 'OUTSIDE the stated class')
        elif px['v'] == 'ESC:fillet_leg_fit':
            if E is None: key += 'fit, no exact centre'
            else:
                band = [L for L in E['legs'] if 0.95*eps < abs(L['m']) < 1.05*K*eps]
                if any(L['far'] for L in band): key += 'fit, the leg ends near the OTHER crossing (clearance reading)'
                elif band: key += 'fit, own run inside its window (class 1)'
                else: key += 'fit, designed fillet decided on both legs (UNEXPLAINED by its own margins)'
        else: key += px['v']
    else:
        cb, cx = fil(pb), fil(px)
        if cb is None or cx is None: key = 'built->built (fillet not found)'
        else:
            dc = math.hypot(cb[0]-cx[0], cb[1]-cx[1])
            if dc <= eps and pb['n'] == px['n']: key = 'same'
            elif E and math.hypot(cx[0]-o['centre'][0], cx[1]-o['centre'][1]) > 0.5*E['spread'] and math.hypot(cb[0]-o['centre'][0], cb[1]-o['centre'][1]) < 0.1*E['spread']: key = 'built->built at the OTHER crossing'
            elif dc <= eps: key = 'built->different (vertex count; centre within eps)'
            else: key = 'built->different (centre moved %s)' % ('<= K eps' if dc <= K*eps else '> K eps')
        if pb['val'] == 'ok' and px['val'] != 'ok': key += ' ; validation ok->' + px['val'].split(':')[0]
    tr[key] += 1; ex[key].append(i)
print('==', stem, which, 'eps', eps)
for k, c in sorted(tr.items(), key=lambda x: -x[1]): print('%6d %s%s' % (c, k, '' if k in ('same', 'refused->refused', 'refused->built') else '   e.g. ' + str(ex[k][:3])))
json.dump({k: v for k, v in ex.items()}, open('%s.%s.delta.json' % (stem, which), 'w'))
