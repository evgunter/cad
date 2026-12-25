"""Asks at degrees 2..9: the finest that main meets within the budget, then the same ask of the branch."""
from ask import *
import re,sys
def run(exe,nm,p,q,ns,w,size,loop,target,budget):
    ku,kv,pts,wu=wall(p,q,ns,w); pts=[[tuple(size*x for x in c) for c in r] for r in pts]
    P=subprocess.run([S+'/'+exe],input=line(nm,(p,q),ku,kv,pts,wu,[loop],0.0,target,98,budget)+"\n",capture_output=True,text=True)
    rows=[l.split() for l in P.stdout.splitlines()]
    r=[x for x in rows if x[1].startswith('r')]
    if not r: return None
    over=max(int(b[5])-int(b[3]) for b in r[1:]) if len(r)>1 else 0
    return dict(rounds=len(r),best=min(float(x[x.index('disp')+1]) for x in r),spent=int(r[-1][7]),met=any('MET'==x[1] for x in rows),over=over,first=int(r[0][5]))
for a in sys.argv[1].split(','):
    p=int(a)
    for ns,w,nm,l in ((1,1,'level',level),(3,20,'level',level),(8,1,'tilt',tilt),(8,20,'tilt',tilt)):
        q=3 if p==2 else 2
        B=8_000_000
        m=run('ask2_main','m',p,q,ns,w,100.0,l,1,B)
        t=int(m['best']*1.02e13)+1
        n=run('ask2_new','n',p,q,ns,w,100.0,l,t,B)
        print(f"p{p} q{q} spans {ns} w {w} {nm}: main best {m['best']:.2e} in {m['rounds']} rounds, work {m['spent']}; branch {'MET' if n['met'] else 'UNMET'} {n['best']:.2e} in {n['rounds']}, work {n['spent']}, over admitted {n['over']}; round 0 {m['first']} -> {n['first']}",flush=True)
