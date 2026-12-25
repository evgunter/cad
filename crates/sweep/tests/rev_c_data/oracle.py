"""Exact grid oracle over brick expressions, by the per-piece rule, and generators."""
import random, itertools, sys, re
def toks(s): return s.replace('(',' ( ').replace(')',' ) ').split()
def parse(t):
    x=t.pop(0)
    if x!='(': return x
    v=[]
    while t[0]!=')': v.append(parse(t))
    t.pop(0); return v
def show(e): return e if isinstance(e,str) else '('+' '.join(show(x) for x in e)+')'
def bricks(e,out):
    if isinstance(e,str): return
    if e[0]=='b': out.append([float(x) for x in e[1:]])
    for x in e[1:]: bricks(x,out)
class Grid:
    def __init__(s,e):
        bs=[]; bricks(e,bs); s.p=[]
        for k in range(3):
            v=sorted({x for b in bs for x in b[2*k:2*k+2]}); s.p.append([v[0]-1]+v+[v[-1]+1])
        s.ix=[{v:i for i,v in enumerate(p)} for p in s.p]
        s.n=[len(p)-1 for p in s.p]
        s.all=frozenset(itertools.product(*map(range,s.n)))
    def brick(s,b):
        r=[range(s.ix[k][b[2*k]],s.ix[k][b[2*k+1]]) for k in range(3)]
        return frozenset(itertools.product(*r))
    def comps(s,cells):
        left=set(cells); out=[]
        while left:
            st=[left.pop()]; c=set(st)
            while st:
                a=st.pop()
                for k in range(3):
                    for d in(-1,1):
                        q=a[:k]+(a[k]+d,)+a[k+1:]
                        if q in left: left.remove(q); c.add(q); st.append(q)
            out.append(frozenset(c))
        return out
    def vol(s,c):
        t=0
        for a in c:
            v=1
            for k in range(3): v*=s.p[k][a[k]+1]-s.p[k][a[k]]
            t+=v
        return t
    def manifold(s,c):
        """whether c's boundary is a 2-manifold (no edge/vertex self-touch)"""
        for a in itertools.product(*[range(1,n) for n in s.n]):
            cube={d:tuple(a[k]-1+d[k] for k in range(3)) in c for d in itertools.product((0,1),repeat=3)}
            for val in(True,False):
                w=[d for d in cube if cube[d]==val]
                if not w: continue
                seen={w[0]}; st=[w[0]]
                while st:
                    x=st.pop()
                    for y in w:
                        if y not in seen and sum(i!=j for i,j in zip(x,y))==1: seen.add(y); st.append(y)
                if len(seen)!=len(w): return False
        return True
    def ev(s,e):
        h=e[0]
        if h=='b': return [s.brick([float(x) for x in e[1:]])]
        a=[s.ev(x) for x in e[1:]]
        if h=='+': return sum(a,[])
        if h in('-','n-'):
            t=frozenset().union(*[c for x in a[1:] for c in x])
            return [c for p in a[0] for c in s.comps(p-t)]
        if h in('&','n&'):
            cur=a[0]
            for x in a[1:]: cur=[c for p in cur for q in x for c in s.comps(p&q)]
            return cur
        if h=='u':
            ps=a[0]+a[1]; na=len(a[0]); root=list(range(len(ps)))
            def f(k):
                while root[k]!=k:k=root[k]
                return k
            nb=lambda P,Q: any((x[:k]+(x[k]+d,)+x[k+1:]) in Q for x in P for k in range(3) for d in(-1,1))
            for i in range(na):
                for j in range(na,len(ps)):
                    if ps[i]&ps[j] or nb(ps[i],ps[j]): root[f(j)]=f(i)
            g={}
            for i in range(len(ps)): g.setdefault(f(i),set()).update(ps[i])
            return [c for v in g.values() for c in s.comps(v)]
        raise Exception(h)
def want(expr):
    e=parse(toks(expr)); g=Grid(e); r=g.ev(e)
    sh=sorted(len(g.comps(g.all-c)) for c in r)
    man=all(g.manifold(c) for c in r)
    return len(r),sh,sum(g.vol(c) for c in r),man
def overlaps_in(expr):
    """for top op - or &: whether two solids of target overlap within the other's material / box"""
    pass
