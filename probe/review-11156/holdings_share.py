import sys,re
# exact area of the common region of each held operand face with its result face, on z (or any flat axis), by sampling
import random
def loops(s):
    s=s.strip('[]'); return [[tuple(map(int,x.split('~')[0].split(','))) for x in l.split() ] for l in s.split('|') if l.strip()]
def inside(ls,p,ax):
    c=False
    for l in ls:
        for i in range(len(l)):
            a=[l[i][k] for k in ax];b=[l[(i+1)%len(l)][k] for k in ax]
            if (a[1]>p[1])!=(b[1]>p[1]) and p[0]<(b[0]-a[0])*(p[1]-a[1])/(b[1]-a[1])+a[0]: c=not c
    return c
random.seed(1)
for l in open(sys.argv[1]):
    if '<' not in l or not l.startswith('['): continue
    f,h=l.rstrip().split('<',1); h=h.split('>')[0]
    F=loops(f); pts=[p for x in F for p in x]
    flat=[k for k in range(3) if len({p[k] for p in pts})==1]
    if not flat: continue
    ax=[k for k in range(3) if k!=flat[0]]
    lo=[min(p[k] for p in pts) for k in ax]; hi=[max(p[k] for p in pts) for k in ax]
    P=[]
    while len(P)<4000:
        p=[random.uniform(lo[i],hi[i]) for i in(0,1)]
        if inside(F,p,ax): P.append(p)
    for part in re.findall(r'[01]\[[^\]]*\]',h):
        G=loops(part[1:]); print(sys.argv[2],'face at',{'xyz'[flat[0]]:pts[0][flat[0]]/1e6},'holds operand',part[0],'common share %.3f'%(sum(inside(G,p,ax) for p in P)/4000),'corners',len(pts)) if (len(re.findall(r'[01]\[',h))>1 or True) else 0
