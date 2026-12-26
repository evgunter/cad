"""targeted unions: crossing bars (2-4) against caps, L-joins, sleeves, plugs. genu.py seed n (bin|nary) grid"""
import sys,random,itertools
import gen
from oracle import *
seed,n,kind,grid=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3],sys.argv[4]=='1'
r=random.Random(seed); j=lambda x: x if grid else round(x+r.uniform(-.2,.2),3)
def B(v): return '(b %s)'%' '.join('%g'%x for x in v)
i=0
while i<n:
    k=r.choice([2,2,3,4]); bars=[]
    for _ in range(k):
        ax=r.randrange(3); v=[]
        c=r.choice([0,0,0,3])
        for a in range(3):
            v+= [j(-6),j(6)] if a==ax else [j(-1+(c if a==(ax+1)%3 else 0)),j(1+(c if a==(ax+1)%3 else 0))]
        bars.append((ax,v))
    def cap(b):
        ax,v=b; s=r.choice([0,1]); w=[]
        for a in range(3):
            lo,hi=v[2*a],v[2*a+1]
            if a==ax: w+= [j(5),j(8)] if s else [j(-8),j(-5)]
            else:
                e=r.choice([-.5,.5,.5]) if not grid else r.choice([1,1,0]); w+=[lo-e,hi+e]
        return w
    def sleeve(b):
        ax,v=b; e=r.choice([.5,1,-.4]); f=r.choice([1,1,-1.5,0]) if not grid else r.choice([1,0])
        return sum(([v[2*a]-(f if a==ax else e),v[2*a+1]+(f if a==ax else e)] for a in range(3)),[])
    def part():
        q=r.random(); b=r.choice(bars)
        if q<.3: return B(cap(b))
        if q<.75:
            # a frame round the far ends of two bars: a plate past the ends less nothing, or an L
            c,d=r.sample(bars,2); u,v=cap(c),cap(d); 
            h=[]
            for a in range(3): h.append((min(u[2*a],v[2*a]),max(u[2*a+1],v[2*a+1])))
            # leg along: extend u to reach v's box corner in the plane of the two axes
            u2=list(u); 
            for a in range(3):
                if a!=c[0]: u2[2*a],u2[2*a+1]=min(u[2*a],v[2*a]),max(u[2*a+1],v[2*a+1])
            v2=list(v)
            for a in range(3):
                if a!=d[0]: v2[2*a],v2[2*a+1]=min(u[2*a],v[2*a])-.05*(not grid),max(u[2*a+1],v[2*a+1])+.03*(not grid)
            return '(u %s %s)'%(B(u2),B(v2))
        if q<.9: return B(sleeve(b))
        m=[r.uniform(-1.5,1.5) for _ in range(3)] if not grid else [r.randint(-7,7) for _ in range(3)]; s=.6 if not grid else 1
        return B(sum(([round(x-s,3),round(x+s,3)] for x in m),[]))
    A=gen.asm([B(v) for _,v in bars])
    if kind=='bin': M=[gen.asm([part() for _ in range(r.choice([1,1,2]))])]
    else: M=[gen.asm([part() for _ in range(r.choice([1,1,1,2]))]) for _ in range(r.choice([2,2,3]))]
    M.append(A); r.shuffle(M)
    e='(%s %s)'%('u' if kind=='bin' else 'nu',' '.join(M))
    try:
        t=parse(toks(e)); G=Grid(t)
        if any(len(G.ev(x))==0 for x in t[1:]): continue
        # an L that came apart is no single solid: fine
    except Exception: continue
    print('g%s%d%d-%d\t%s'%(kind,grid,seed,i,e)); i+=1
