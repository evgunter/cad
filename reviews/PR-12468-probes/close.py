# random outlines closed by a line to their start: verdicts of head and base
from fuzz import *
from collections import Counter
for eps in('1e-9','1e-6','1.37e-12'):
    r=random.Random(23); ps=[gen(r,r.choice(['lines','mix'])) for _ in range(12000)]
    H,B=run('head',ps,'close',eps=eps),run('base',ps,'close',eps=eps); c=Counter(); ex=[]
    for p,h,b in zip(ps,H,B):
        a=lambda m:'valid' if m[-1][0]!='R' else kind(m)[:60]
        c['both valid' if a(h)==a(b)=='valid' else 'same refusal' if a(h)==a(b) else 'DIFF']+=1
        if a(h)!=a(b): ex.append((a(h),a(b)))
    print(eps,dict(c)); [print('  head:',x,'| base:',y) for x,y in ex[:6]]
# the same small legs as plot, closed
for eps in('1e-9','1e-6','1.37e-12'):
  for n in(10,30,100,300):
    ps=[]
    for j in range(40):
        x=round(600.037-j*.513,3); s=round(1e-4*(1+j*.003),8); L=math.sqrt(2*x*x)
        ps.append([f'P {-x} {-x}','W 1 1',f'L {L!r}',f'W 1 {s!r}','L 0.05']+['T','L 0.05']*(n-1)+['T','Y 0.002','W 0 -1','Y -3.0'])
    H,B=run('head',ps,'close',eps=eps),run('base',ps,'close',eps=eps)
    print(eps,n,'legs: refused of 40: head',sum(h[-1][0]=='R' for h in H),'base',sum(h[-1][0]=='R' for h in B))
