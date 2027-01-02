# the pen far from its last written number, drawn back to near the origin, by how many equal legs
from lib import *
print('legs of 50 mm at 1:10000, from a corner (-X,-X), then until y = 2 mm: error along, in units of 1e-9 m (headroom 9)')
for X in (6.037,60.037,300.037,600.037):
  for n in (10,30,100,300):
    res=[]
    for w in('base','head'):
      m=[]
      for j in range(40):
        x=round(X+j*.013,3); s=round(1e-4*(1+j*.003),8); L=math.sqrt(2*x*x)
        p=[f'P {-x} {-x}','W 1 1',f'L {L!r}',f'W 1 {s!r}','L 0.05']+['T','L 0.05']*(n-1)+['T','Y 0.002']
        o=run(w,[p],every=10**9)[0][-1]; m.append(off([o],ref(p))[0][1] if o[0]!='R' else None)
      z=sorted(v*1e9 for v in m if v is not None); res.append('%s median %.2g worst %.2g over headroom %d/%d'%(w,z[len(z)//2],z[-1],sum(v>9 for v in z),len(z)))
    print(X,n,' | '.join(res))
