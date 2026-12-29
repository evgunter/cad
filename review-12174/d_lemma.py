# the lemma in 60 digits, no rounding of its data: crossing (same own sense) at both ends => at 1/8..7/8; radii allowed through zero as signed numbers
from meet2 import *
random.seed(5); ok=bad=neg=negok=0
def st(a,b,ka,kb):  # circles as (cx,cy,r) or lines (n,c) ; returns sign-able crossing condition
    if ka=='L' and kb=='L': return True
    if ka=='L': a,b=b,a
    if 'L' in (ka,kb): return abs(b[0]*a[0]+b[1]*a[1]-b[2])<abs(a[2])
    d=((a[0]-b[0])**2+(a[1]-b[1])**2).sqrt(); return abs(abs(a[2])-abs(b[2]))<d<abs(a[2])+abs(b[2])
for _ in range(200000):
    ks=[random.choice('LC') for _ in 'ab']; cs=[]
    for k in ks:
        if k=='L': f=random.uniform(0,6.28); cs.append([D(math.cos(f)),D(math.sin(f)),D(random.uniform(-1,1))])
        else: cs.append([D(random.uniform(-1,1)),D(random.uniform(-1,1)),D(random.uniform(.01,2))])
    d=[D(random.uniform(-3,3)) for _ in ks]
    at=lambda s:[[c[0],c[1],c[2]+s*e] for c,e in zip(cs,d)]
    E=at(D(1)); flip=any(k=='C' and e[2]<=0 for k,e in zip(ks,E))
    if not(st(*at(D(0)),*ks) and st(*E,*ks)): continue
    all_=all(st(*at(D(i)/16),*ks) for i in range(1,16))
    if flip: neg+=1; negok+=all_
    else: ok+=all_; bad+=not all_
print("both radii stay positive: crosses all the way",ok,"does not",bad,"| a radius turns its sign, taken as its size:",negok,"of",neg,"cross all the way")
