"""Two-size rule on stated covers, margins in eps, K=10. A piece is a list of
Bernstein coefficients, each an interval (lo,hi). P = most the faces part on a side."""
import random
K=10.0; DEPTH=10; READS=513
def hull(p): return min(c[0] for c in p), max(c[1] for c in p)
def halve(p):
    a=list(p); L=[a[0]]; R=[a[-1]]
    while len(a)>1:
        a=[((x[0]+y[0])/2,(x[1]+y[1])/2) for x,y in zip(a,a[1:])]
        L.append(a[0]); R.append(a[-1])
    return L,R[::-1]
def neg(p): return [(-h,-l) for l,h in p]
def two(cover, fold=None):
    """class from two sizes alone. returns crease+/crease-/touch/mixed/open"""
    ps=[(p,0) for p in cover]; spent=len(ps)
    while True:
        hs=[hull(p) for p,_ in ps]
        pos=any(max(p[0][0],p[-1][0])>=K for p,_ in ps); ne=any(min(p[0][1],p[-1][1])<=-K for p,_ in ps)
        if pos and ne: return 'mixed'
        if all(-1<=l and h<=1 for l,h in hs): return 'touch'
        if pos and all(l>=-1 for l,_ in hs): return 'crease+'
        if ne and all(h<=1 for _,h in hs): return 'crease-'
        # halve what still keeps a question open
        def openp(l,h):
            if pos: return l<-1
            if ne: return h>1
            return (h>=K or l<=-K) if any(b>=K or a<=-K for a,b in hs) else (l<-1 or h>1)
        todo=[i for i,(l,h) in enumerate(hs) if openp(l,h) and ps[i][1]<DEPTH]
        if not todo or spent+2*len(todo)>READS: return 'open'
        spent+=2*len(todo); new=[]
        for i,(p,d) in enumerate(ps):
            if i in todo:
                a,b=halve(p); new+= [(a,d+1),(b,d+1)]
            else: new.append((p,d))
        ps=new
def run(cover):
    """'approach' rule: from each end to first crossing piece lean<=1, all between cross."""
    ps=[(p,0) for p in cover]
    for _ in range(DEPTH+1):
        hs=[hull(p) for p,_ in ps]
        for s in (1,-1):
            x=[(l>=K) if s>0 else (h<=-K) for l,h in hs]
            ok=[(l>=-1) if s>0 else (h<=1) for l,h in hs]
            if any(x):
                a=x.index(True); b=len(x)-1-x[::-1].index(True)
                if all(x[a:b+1]) and all(ok[:a]) and all(ok[b:]): return 'crease'+('+' if s>0 else '-')
        new=[]; ch=False
        for (p,d),(l,h) in zip(ps,hs):
            if not(l>=K or h<=-K or (l>=-1 and h<=1)) and d<DEPTH:
                a,b=halve(p); new+=[(a,d+1),(b,d+1)]; ch=True
            else: new.append((p,d))
        ps=new
        if not ch or len(ps)>READS: break
    return 'open'
pt=lambda *c:[(float(v),float(v)) for v in c]
def fam(h0,h1): I=(h0,h1); c=lambda v:(float(v),float(v)); return [[c(0),I],[I,I],[I,c(5)],[c(5),c(100)],[c(100),c(100)]]
if __name__=='__main__':
    print('box [8,15]: approach',run(fam(8,15)),' two sizes',two(fam(8,15)))
    for h in (8,9,11,13,15): print('  h',h,run(fam(h,h)),two(fam(h,h)))
    def split(p,t):
        a=[c[0] for c in p];L=[a[0]];R=[a[-1]]
        while len(a)>1:
            a=[(1-t)*x+t*y for x,y in zip(a,a[1:])];L.append(a[0]);R.append(a[-1])
        return [pt(*L),pt(*R[::-1])]
    q=pt(0,1.59,25.5,84.6,200); print('knot:',two([q]),two(split(q,.25)))
    print('loft dip',two([pt(1e6,-1e6,1e6)]), ' -0.9 dip',two([pt(100,-0.9),pt(-0.9,100)]),' -5 dip',two([pt(100,-5),pt(-5,100)]),' sign change',two([pt(100,-100)]), ' never past',two([pt(0,9)]))
    rng=random.Random(1); scale=[0,.5,.9,2,5,8,12,20,60,200]
    def draw():
        n=rng.randint(1,5); d=rng.randint(1,4); s=rng.choice((1,-1)); v=rng.choice(scale); out=[]
        for _ in range(n):
            c=[v]+[rng.choice(scale)*rng.uniform(.7,1.3)*(1 if rng.random()<.93 else -.2) for _ in range(d)]; v=c[-1]; out.append([s*x for x in c])
        return out
    st=dict(two=[0,0,0],run=[0,0,0])
    for _ in range(12000):
        c=draw(); w=rng.choice((.01,.1,.5,2,6)); 
        box=[[(x-rng.random()*w,x+rng.random()*w) for x in p] for p in c]
        # members: independent coefficient choices, plus the corners
        mem=[[pt(*[rng.uniform(*i) for i in p]) for p in box] for _ in range(3)]+[[pt(*[i[rng.randint(0,1)] for i in p]) for p in box] for _ in range(3)]
        for name,f in (('two',two),('run',run)):
            b=f(box)
            if b.startswith('crease') or (name=='two' and b in('touch','mixed')):
                st[name][0]+=1; bad=[f(m) for m in mem if f(m)!=b]
                if bad: st[name][1]+=1
    print('boxes decided / with a member that differs:',{k:v[:2] for k,v in st.items()})
    cut=dict(two=0,run=0); tot=0; ex=[]
    wrong=0; cre=0
    for _ in range(tot):
        c=[pt(*p) for p in draw()]; k=rng.randrange(len(c)); c2=c[:k]+split(c[k],rng.uniform(.05,.95))+c[k+1:]
        for name,f in (('two',two),('run',run)):
            a,b=f(c),f(c2)
            if a!=b:
                cut[name]+=1
                if name=='two': ex.append((a,b))
        a=two(c)
        if a.startswith('crease'):
            cre+=1; s=1 if a[-1]=='+' else -1
            def ev(p,t):
                a=[x[0] for x in p]
                while len(a)>1:a=[(1-t)*x+t*y for x,y in zip(a,a[1:])]
                return s*a[0]
            vals=[ev(p,i/64) for p in c for i in range(65)]
            if min(vals)<-1-1e-9 or max(vals)<K-1e-6: wrong+=1
    print('verdict moved by one inserted knot, of',tot,cut,ex[:5]); print('creases',cre,'false',wrong)
