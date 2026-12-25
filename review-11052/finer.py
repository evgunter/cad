import sys, math, random, subprocess
S='.'; sys.path.insert(0,S)
from oracle import *
def wall(p,q,ns,w):
    kn=lambda p,n:[0.0]*(p+1)+[i/n for i in range(1,n)]+[1.0]*(p+1)
    ku,kv=kn(p,ns),kn(q,1); nu,nv=len(ku)-p-1,q+1
    g=lambda i,n:sum(kn(p,ns)[i+1:i+p+1])/p
    pts=[[(x+.07*math.sin(3*x+y),y+.05*math.cos(2*x-5*y),.4+.3*math.sin(4*x+2*y)*math.cos(3*y)) for y in [j/(nv-1) for j in range(nv)]] for x in [g(i,nu) for i in range(nu)]]
    R=random.Random(5); return ku,kv,pts,[1.0 if w==1 else w**R.random() for _ in range(nu)]
if __name__=='__main__':
  loop=[(0.1,.2,.9,.2),(.9,.2,.9,.8),(.9,.8,.1,.8),(.1,.8,.1,.2)]
  jobs=[]
  for p in (3,4,5):
    for w in (1,3):
      for exe in ('main','new'):
        ku,kv,pts,wu=wall(p,2,1,w)
        rs=(0,4,8,10) if exe=='main' else (0,)
        inp="\n".join(line(f"p{p}-w{w}-{exe}-r{r}",(p,2),ku,kv,pts,wu,[loop],0.0,r,r) for r in rs)+"\n"
        jobs.append(subprocess.Popen([S+'/door_'+exe],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)); jobs[-1].stdin.write(inp); jobs[-1].stdin.close()
        for l in jobs[-1].stdout:
            f=l.split()
            if f[1]=='err': print(l.strip()[:100]); continue
            lo,hi=unbits(f[2]),unbits(f[3]); print(f"{f[0]:18} width {hi-lo:.2e} rem {f[4]} spent {f[5]} next {f[6]} ms {f[7]} {f[8]}",flush=True)
