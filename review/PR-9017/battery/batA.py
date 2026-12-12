#!/usr/bin/env python3
import sys, json
sys.path.insert(0, '/home/user/review-scratch')
from gen import design, K
eps = float(sys.argv[1]); out = sys.argv[2]
frames = {'A': (0, 0, 0)}
if len(sys.argv) > 3 and sys.argv[3] == 'frames':
    frames = {'A': (0, 0, 0), 'B': (0, 0.39, 0.11), 'C': (0, 500, -300), 'D': (0.7, 0, 0), 'E': (2.3, 990, -985), 'F': (-1.1, 0.02, 3.0)}
bodies = []
def emit(**d):
    for fr, (phi, tx, ty) in frames.items():
        dd = dict(d, phi=phi, tx=tx, ty=ty, frame=fr)
        try:
            line, o = design(dd)
        except Exception as e:
            print('gen fail', e, d, file=sys.stderr); return
        bodies.append((line, dd, o))
scales = [1e-3, 1e-1, 1.0] if len(frames) > 1 else [1e-3, 1e-1, 1.0, 1e3]
def uniq(xs):
    r = []
    for x in xs:
        if all(abs(x-y) > 1e-9*abs(y) for y in r) and x >= 0: r.append(x)
    return r
for r in scales:
    rhos = uniq([0.5*r, 0.1*r, 1e-2*r, 1e-3*r, 1e-4*r, 1e-6*r, 300*K*eps, 30*K*eps, 3*K*eps, 1.5*K*eps, 0.5*K*eps, 0.5*eps, 0.0])
    rhos = [x for x in rhos if x <= 0.5*r]
    partners = [('N', 0.5*r), ('O', 1.5*r), ('L', 0)]
    for sigma in (1, -1):
        for da in (1.7,):
            # small-rho nested leg on either side
            for rho in rhos:
                R = r + rho
                W = K*eps*R/rho if rho > 0 else K*eps
                runs = uniq([0.3*R, 10*W, 2*W, 0.5*W, 0.05*W, 2*K*eps, 0.5*K*eps, 0.5*eps, 0.0])
                runs = [x for x in runs if x <= 0.3*R]
                for (pt, pv) in partners:
                    pR = (r+pv) if pt == 'N' else (pv if pt == 'O' else r)
                    pW = K*eps*(r+pv)/pv if pt == 'N' else K*eps
                    pruns = uniq([2*pW, 0.5*pW, 0.05*pW, 1.5*K*eps, 0.5*eps, 0.0])
                    for side in ('in', 'out'):
                        for run in runs:   # vary the run on the small-rho leg
                            if side == 'out':
                                emit(tin=pt, vin=pv, tout='N', vout=rho, sigma=sigma, r=r, a1=0.4, da=da, run_in=0.3*pR, run_out=run, fam='small-'+side+'/'+pt, vary='small')
                            else:
                                emit(tin='N', vin=rho, tout=pt, vout=pv, sigma=sigma, r=r, a1=0.4, da=da, run_in=run, run_out=0.3*pR, fam='small-'+side+'/'+pt, vary='small')
                        for run in pruns:  # vary the run on the OTHER leg
                            if side == 'out':
                                emit(tin=pt, vin=pv, tout='N', vout=rho, sigma=sigma, r=r, a1=0.4, da=da, run_in=run, run_out=0.3*R, fam='small-'+side+'/'+pt, vary='other')
                            else:
                                emit(tin='N', vin=rho, tout=pt, vout=pv, sigma=sigma, r=r, a1=0.4, da=da, run_in=0.3*R, run_out=run, fam='small-'+side+'/'+pt, vary='other')
                # both legs small
                for run in [0.3*R, 2*W, 0.5*W, 0.05*W, 0.0]:
                    if run <= 0.3*R:
                        emit(tin='N', vin=rho, tout='N', vout=rho, sigma=sigma, r=r, a1=0.4, da=da, run_in=run, run_out=run, fam='both-small', vary='both')
            # no nested leg at all: nothing should change
            for (ta, va), (tb, vb) in [(('O', 1.5*r), ('O', 0.4*r)), (('O', 1.5*r), ('L', 0)), (('L', 0), ('O', 0.4*r)), (('O', 3*r), ('O', 3*r))]:
                for run in uniq([0.3*r, 20*K*eps, 2*K*eps, 1.5*K*eps, 0.5*K*eps, 0.5*eps, 0.0]):
                    Ra = va if ta == 'O' else r; Rb = vb if tb == 'O' else r
                    emit(tin=ta, vin=va, tout=tb, vout=vb, sigma=sigma, r=r, a1=0.4, da=da, run_in=0.3*Ra, run_out=run, fam='outside', vary='out')
                    emit(tin=ta, vin=va, tout=tb, vout=vb, sigma=sigma, r=r, a1=0.4, da=da, run_in=run, run_out=0.3*Rb, fam='outside', vary='in')
with open(out+'.bodies', 'w') as fb, open(out+'.jsonl', 'w') as fj:
    for line, dd, o in bodies:
        fb.write(line+'\n'); fj.write(json.dumps(dict(d=dd, o=o), default=float)+'\n')
print(len(bodies), 'bodies')
