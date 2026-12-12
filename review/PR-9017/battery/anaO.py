#!/usr/bin/env python3
"""Each body's fit verdict against the exact geometry of its own f64 inputs."""
import sys, json, collections
eps = float(sys.argv[1]); stem = sys.argv[2]; which = sys.argv[3]; K = 10; U = 1.1102230246251565e-16
J = [json.loads(l) for l in open(stem+'.jsonl')]
V = [l.rstrip('\n') for l in open(stem+'.'+which)]
mism = collections.Counter(); ex = {}; checked = 0; other = 0; worst = (0, None)
for i, (j, l) in enumerate(zip(J, V)):
    d, o = j['d'], j['o']
    t = l.split()
    v = 'OK '+t[1] if t[0] == 'OK' else t[1]
    if not (v.startswith('OK') or v == 'ESC:fillet_leg_fit' or v.startswith('NCP:AnchorOutside')): continue
    if not o.get('centre'): continue
    s = abs(d['tx'])+abs(d['ty'])+4*d['r']*(1+max(d['vin'] if d['tin']=='O' else 0, d['vout'] if d['tout']=='O' else 0)/d['r'])
    cl = []; dist = 1e300
    for nm in ('in', 'out'):
        run = o['run_'+nm]
        scale = 1.0 if (which == 'base' or d['t'+nm] != 'N') else o['rho_'+nm]/o['R_'+nm]
        m = run*scale
        c = 'Z' if abs(m) <= eps else ('P' if m >= K*eps else ('N' if m <= -K*eps else 'E'))
        cl.append(c)
        # distance to a boundary, in metres of margin; the margin's noise is ~u*s (head) or u*s*R/rho (base)
        noise = U*s * (1.0 if which == 'head' or d['t'+nm] != 'N' else o['R_'+nm]/o['rho_'+nm])
        for b in (eps, -eps, K*eps, -K*eps): dist = min(dist, abs(m-b)/noise)
    if 'E' in cl: want = 'ESC:fillet_leg_fit'
    elif 'N' in cl: want = 'NCP:AnchorOutside'
    else: want = 'OK %d' % (2 + cl.count('P'))
    if t[0] == 'OK':
        import struct, math
        f = lambda x: struct.unpack('>d', bytes.fromhex(x))[0]
        sg = l.split('|')[1].split(); k = 0; found = False
        while k < len(sg):
            if sg[k] == 'L': k += 1; continue
            c = (f(sg[k+1]), f(sg[k+2])); rad = f(sg[k+3]); k += 4
            if rad == d['r'] and math.hypot(c[0]-o['centre'][0], c[1]-o['centre'][1]) < 1e-3*d['r']: found = True
        if not found: other += 1; continue
    checked += 1
    got = 'NCP:AnchorOutside' if v.startswith('NCP:AnchorOutside') else v
    if got != want:
        band = 'near-boundary(<64 noise)' if dist < 64 else 'OUTSIDE-BAND'
        key = (band, want, got); mism[key] += 1; ex.setdefault(key, []).append((dist, i))
        if dist > worst[0]: worst = (dist, i)
print(which, 'eps', eps, ': checked', checked, 'fit verdicts against exact geometry; built another corner/candidate (skipped):', other, '; mismatches', sum(mism.values()))
for k, c in sorted(mism.items(), key=lambda x: (x[0][0] != 'OUTSIDE-BAND', -x[1])):
    print('   ', c, k, 'farthest', max(ex[k])[0], 'body', max(ex[k])[1])
