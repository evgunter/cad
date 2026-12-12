import sys, json, math, struct, subprocess, collections
sys.path.insert(0,'.')
from gen import design, K
hx=lambda x: struct.pack('>d', x).hex(); fx=lambda s: struct.unpack('>d', bytes.fromhex(s))[0]
e=sys.argv[1]; eps=float(e)
rows=[]; lines=[]
for r in (1.0, 10.0):
    for rr in (1e5, 1e6, 1e7, 1e8, 1e9):
        rho=r/rr
        if rho < 3*K*eps: continue
        R=r+rho; W=K*eps*R/rho
        for side in ('in','out'):
            for k in range(160):
                run=min(0.02*W*(2500.0**(k/159.0)), 0.9*R)
                d=dict(tin='N' if side=='in' else 'O', vin=rho if side=='in' else 1.5*r, tout='O' if side=='in' else 'N', vout=1.5*r if side=='in' else rho, sigma=1, r=r, a1=0.4, da=1.7,
                       run_in=run if side=='in' else 0.3*r, run_out=0.3*r if side=='in' else run, phi=0.2, tx=0.3, ty=-0.1, frame='A', fam='ulp', vary=side)
                line,o=design(d); t=line.split()
                for du in (0,1,-1):
                    t2=list(t); rv=fx(t[6]); t2[6]=hx(math.nextafter(rv, math.inf) if du>0 else (math.nextafter(rv,-math.inf) if du<0 else rv)); lines.append(' '.join(t2))
                rows.append((r,rho,side,run,W))
open('ulp_%s.bodies'%e,'w').write('\n'.join(lines)+'\n')
for w,b in (('head','/home/user/review-target/release/examples/zz_battery'),('base','/home/user/review-target-base/release/examples/zz_battery')):
    out=subprocess.run([b],stdin=open('ulp_%s.bodies'%e),capture_output=True,text=True,env={'CAD_TOLERANCE_EPS':e}).stdout.split('\n')
    v=lambda l: ' '.join(l.split()[:2])
    flips=collections.Counter(); ex={}
    for i,(r,rho,side,run,W) in enumerate(rows):
        vs=[v(out[3*i+k]) for k in range(3)]
        if len(set(vs))>1:
            if w=='head': inband=any(b/1.3<run<b*1.3 for b in (W,W/10))
            else: inband=any(b/1.3<run<b*1.3 for b in (K*eps,eps))
            key=('in a band' if inband else 'OUTSIDE a band'); flips[key]+=1; ex.setdefault(key,[]).append((r,rho,side,'run=%.3g W'%(run/W),'run=%.3g eps'%(run/eps),vs))
    print(e,w,len(rows),'positions x (r, r+1ulp, r-1ulp):',dict(flips)); 
    for k in ex:
        if k.startswith('OUTSIDE'): print('     e.g.',ex[k][0], ex[k][len(ex[k])//2])
