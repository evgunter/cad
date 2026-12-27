import sys,random,re,collections; sys.path.insert(0,'/tmp/claude-0/s/931986972901/scratchpad/n4')
from orc import *
from math import *
random.seed(int(sys.argv[2])); eps=float(sys.argv[1]); rows=[];meta=[]
Z="0 0 0 0 0 0 0"
for a,c in [(1,1),(1,1.5),(1.5,1),(1,10),(10,1),(1,100),(100,1)]:
  for i in range(int(sys.argv[3])):
    while 1:
      v=[random.gauss(0,1) for _ in range(3)]; m=sqrt(sum(x*x for x in v)); v=[abs(x/m) for x in v]
      if min(v)>.2: break
    k=random.uniform(-.95,.95); n=[v[0]/a,v[1]/c,v[2]/a]; m=sqrt(sum(x*x for x in n))
    p=[a*v[0]-k*eps*n[0]/m,c*v[1]-k*eps*n[1]/m,a*v[2]-k*eps*n[2]/m]
    f=random.uniform(.05,.3)
    for op in '-&+r':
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
q=collections.Counter()
for r,(a,c,op,k),o in zip(rows,meta,out):
    m=re.search('_predicate:_"([^"]*)"',o); d=re.search('_decision:_(\w+)',o)
    if m and op=='-': q[(a,c,m.group(1),d and d.group(1))]+=1
print(q)
bad=0;w=0
for r,(a,c,op,k),o in zip(rows,meta,out):
    s=o.split(';')
    if 'ERR' in o or 'EMPTY' in o or 'OK' not in o: continue
    b=[float(x) for x in r.split('|')[1].split()]; vb=(b[1]-b[0])*(b[3]-b[2])*(b[5]-b[4]); v=4*pi*a*a*c/3
    g=float([x for x in s if 'OK' in x][-1].split()[2]); want={'-':v-vb,'&':vb,'+':v,'r':0}[op]
    e=abs(g-want)/(a*a*c); 
    if op=='r' and g>0: print('r not empty',a,c,k,g)
    w=max(w,e)
print('worst relative volume',w)
