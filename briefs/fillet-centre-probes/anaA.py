#!/usr/bin/env python3
import sys, json, struct, collections
eps = float(sys.argv[1]); stem = sys.argv[2]; K = 10
J = [json.loads(l) for l in open(stem+'.jsonl')]
Hd = [l.rstrip('\n') for l in open(stem+'.head')]
Bs = [l.rstrip('\n') for l in open(stem+'.base')]
def parse(l):
    t = l.split()
    if t[0] != 'OK': return dict(ok=False, v=' '.join(t[1:]))
    n = int(t[1]); f = lambda s: struct.unpack('>d', bytes.fromhex(s))[0]
    vs = [(f(t[2+2*i]), f(t[3+2*i])) for i in range(n)]
    rest = l.split('|')
    return dict(ok=True, n=n, vs=vs, segs=rest[1].strip(), val=rest[2].strip()[4:], v='OK %d %s' % (n, rest[2].strip()[4:]))
def cls(j):
    """stated class membership from the oracle"""
    o = j['o']; c = []
    for nm in ('in', 'out'):
        rho = o.get('rho_'+nm); R = o.get('R_'+nm)
        t = j['d']['t'+nm]
        if t != 'N': continue
        rho_d = j['d']['v'+nm]
        if rho_d < 2*K*eps: c.append('zero-rho-or-band('+nm+')'); continue
        if o.get('centre') is None: continue
        run = o['run_'+nm]; W = K*eps*R/rho
        if run < 1.02*W and run > 0.98*max(K*eps, eps*R/rho): c.append('nested-run-in-window('+nm+')')
    return c
tr = collections.Counter(); ex = {}
outside = []
for i, (j, h, b) in enumerate(zip(J, Hd, Bs)):
    ph, pb = parse(h), parse(b)
    if pb['ok'] and not ph['ok']: k = 'built->refused'
    elif not pb['ok'] and ph['ok']: k = 'refused->built'
    elif pb['ok'] and ph['ok']:
        if pb['n'] != ph['n']: k = 'built->different(nverts)'
        else:
            dmax = max(max(abs(a[0]-c[0]), abs(a[1]-c[1])) for a, c in zip(pb['vs'], ph['vs']))
            k = 'same' if dmax <= eps else 'built->different(moved>eps)'
        if pb['val'] != ph['val']: k += ' VAL %s->%s' % (pb['val'], ph['val'])
    else:
        k = 'refused->refused' + ('' if pb['v'] == ph['v'] else ' (other words)')
    tr[k] += 1
    if k.startswith('built->refused') or ('VAL ok->' in k):
        c = cls(j)
        key = (k, j['d']['fam'], j['d']['vary'], ph['v'], ','.join(c) or 'OUTSIDE-CLASS')
        ex.setdefault(key, []).append(i)
    j['k'] = k; j['hv'] = ph['v']; j['bv'] = pb['v']
for k, n in sorted(tr.items(), key=lambda x: -x[1]): print('%6d %s' % (n, k))
print('--- built->refused / validation regressions, by class')
for key, ids in sorted(ex.items(), key=lambda x: (x[0][4] != 'OUTSIDE-CLASS', -len(x[1]))):
    print(len(ids), key, 'e.g. body', ids[0])
json.dump(J, open(stem+'.ana.json', 'w'))
# --- the "within eps of the fillet's circle" claim, and the stored fillet's ends
import math
worst_win = (0, None); worst_end = (0, None); nwin = 0; nwin_over = 0
for i, (j, h) in enumerate(zip(J, Hd)):
    o = j['o']
    if j['k'].startswith('built->refused') and j['hv'] == 'ESC:fillet_leg_fit':
        for nm in ('in', 'out'):
            if j['d']['t'+nm] == 'N' and o.get('centre') and o['rho_'+nm] > K*eps:
                R, rho, run = o['R_'+nm], o['rho_'+nm], o['run_'+nm]
                if 0.98*max(K*eps, eps*R/rho) < run < 1.02*K*eps*R/rho:
                    nwin += 1; off = o['anchor_off_fillet_'+nm]/eps
                    if off > 1: nwin_over += 1
                    if off > worst_win[0]: worst_win = (off, i)
    ph = parse(h)
    if ph['ok']:
        t = ph['segs'].split(); r = j['d']['r']; k = 0; si = 0
        f = lambda s: struct.unpack('>d', bytes.fromhex(s))[0]
        while k < len(t):
            if t[k] == 'L': k += 1; si += 1; continue
            c = (f(t[k+1]), f(t[k+2])); rad = f(t[k+3]); k += 4
            if rad == r:
                for v in (ph['vs'][si], ph['vs'][(si+1) % ph['n']]):
                    off = abs(math.hypot(v[0]-c[0], v[1]-c[1]) - rad)/eps
                    if off > worst_end[0]: worst_end = (off, i)
            si += 1
print('in-window newly-refused legs: %d; anchor farther than eps from the fillet circle: %d; worst %.3g eps (body %s)' % (nwin, nwin_over, worst_win[0], worst_win[1]))
print('head-built: worst stored fillet end off its own circle: %.3g eps (body %s)' % worst_end)
