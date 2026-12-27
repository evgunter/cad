import sys,random,re,collections; sys.path.insert(0,'/tmp/claude-0/s/931986972901/scratchpad/n4')
from orc import *
from math import *
random.seed(int(sys.argv[2])); eps=float(sys.argv[1]); rows=[];meta=[]
Z="0 0 0 0 0 0 0"
for a,c in [(1,1),(100,100),(.01,.01),(1,30),(1,100),(.01,1),(10,1000)]:
  for i in range(int(sys.argv[3])):
    while 1:
      v=[random.gauss(0,1) for _ in range(3)]; m=sqrt(sum(x*x for x in v)); v=[abs(x/m) for x in v]
      if min(v)>.2: break
    k=random.uniform(-.95,.95); n=[v[0]/a,v[1]/c,v[2]/a]; m=sqrt(sum(x*x for x in n))
    p=[a*v[0]-k*eps*n[0]/m,c*v[1]-k*eps*n[1]/m,a*v[2]-k*eps*n[2]/m]
    f=random.uniform(.05,.3)
    for op in '-':
      rows.append(f"{op} {a} {c} {Z} | {-f*a} {p[0]!r} {-f*c} {p[1]!r} {-f*a} {p[2]!r}"); meta.append((a,c,op,k))
out=run('/tmp/claude-0/s/931986972901/scratchpad/n4/nb','review_n4_bool::n4_bool',rows,eps,'corn')
t=collections.Counter(); ex={}
for r,(a,c,op,k),o in zip(rows,meta,out):
    s=o.split(';')[-2] if 'ERR' not in o and o.count(';')>1 else o.split(';')[-1]
    m=re.search('SAYS (.{0,60})',o); key=(a,c,op,m.group(1) if m else ('EMPTY' if 'EMPTY' in o else 'OK '+(re.search(r'OK (\d+)',o) or [0,o[:40]])[1]))
    t[key]+=1; ex.setdefault(key,(k,r,o[-700:]))
for k,v in sorted(t.items(),key=str): print(v,*k)
for k in ex:
    if 'invariant' in k[3]: print(ex[k])
