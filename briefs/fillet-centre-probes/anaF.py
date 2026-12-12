#!/usr/bin/env python3
import sys, json, struct, collections, math
eps = float(sys.argv[1]); stem = sys.argv[2]; which = sys.argv[3]; K = 10
J = [json.loads(l) for l in open(stem+'.jsonl')]
V = [l.rstrip('\n') for l in open(stem+'.'+which)]
def verdict(l):
    t = l.split()
    if t[0] != 'OK': return ' '.join(t)
    return 'OK %s %s' % (t[1], l.split('|')[2].strip())
def doorverdict(l):
    t = l.split()
    return ' '.join(t) if t[0] != 'OK' else 'OK '+t[1]
NF = 6
diff = collections.Counter(); ddoor = collections.Counter(); ex = collections.defaultdict(list); n = 0
for g in range(0, len(J), NF):
    grp = J[g:g+NF]; vs = [verdict(V[g+k]) for k in range(NF)]; ds = [doorverdict(V[g+k]) for k in range(NF)]
    assert grp[0]['d']['frame'] == 'A'
    n += 1
    if len(set(ds)) > 1:
        d = grp[0]['d']; o = grp[0]['o']
        # band flags from the design
        flags = []
        for nm in ('in', 'out'):
            t = d['t'+nm]; run = d['run_'+nm]
            if t == 'N':
                rho = d['v'+nm]; R = d['r'] + rho
                if rho <= 0: flags.append('rho0'); continue
                if 0.3*eps < rho < 3*K*eps: flags.append('rho-band')
                Z, W = eps*R/rho, K*eps*R/rho
            else:
                Z, W = eps, K*eps
            if run < 3e-13*max(1, 1000) or any(b/1.9 < run < b*1.9 for b in (Z, W)): flags.append('run-edge('+nm+')')
        key = ('in-band' if flags else 'OUTSIDE-BAND', tuple(sorted(set(ds))))
        ddoor[key] += 1; ex[key].append(g)
    elif len(set(vs)) > 1:
        diff[tuple(sorted(set(vs)))] += 1; ex[('val', tuple(sorted(set(vs))))].append(g)
print(n, 'designs x', NF, 'frames;', sum(ddoor.values()), 'designs whose DOOR verdict differs between frames;', sum(diff.values()), 'whose validation verdict alone differs')
for k, c in sorted(ddoor.items(), key=lambda x: (x[0][0] != 'OUTSIDE-BAND', -x[1])): print('  ', c, k, 'e.g. group', ex[k][:3])
for k, c in sorted(diff.items(), key=lambda x: -x[1])[:12]: print('   val', c, k, 'e.g. group', ex[('val', k)][:2])
