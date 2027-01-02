from lib import *
# one arc, every size of sweep: head/base error in ulps of the corner
w={'head':0,'base':0}; worst={}
ps=[];
for r in (1e-3,1,100,900):
  for a in [1e-6/r*10,1e-3,.01,.3,1,math.pi/2,2,3,math.pi,4,5,6,6.28,2*math.pi-1e-4/max(r,1)]:
    for h in (0,.3,2.9):
      for sd in 'LR': ps.append([f'P 0 0',f'A {h!r}',f'S {r!r} {sd} {a!r}'])
H,B=run('head',ps),run('base',ps)
import collections
d=collections.defaultdict(lambda:[0,0,0])
for p,h,b in zip(ps,H,B):
    if h[-1][0]=='R': d[p[2].split()[3]][2]+=1; assert b[-1][0]=='R'; continue
    f=ref(p); q=float(sqrt(f[2][0]**2+f[2][1]**2)); k=p[2].split()[3]
    for i,o in enumerate((h,b)): d[k][i]=max(d[k][i],off(o,f)[0][1]/math.ulp(q))
for k,v in sorted(d.items(),key=lambda t:float(t[0])): print('sweep %.8g: head %.1f base %.1f ulps of the chord, refused %d'%(float(k),*v))
