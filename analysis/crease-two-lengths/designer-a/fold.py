"""Second half: verdict under knot insertion, false creases, and the fold rule
(a folded stretch short of the band is conceded only where the margin rises from an end)."""
import random,sys
from two_sizes import *
def rises(prev,p):
    seq=([prev] if prev else [])+list(p)
    return all(b[0]>=a[1]-1e-12 or a is b for a,b in zip(seq,seq[1:]))
def folded(cover,s):
    ps=[(p if s>0 else neg(p),0) for p in cover]; spent=len(ps)
    while True:
        x=[hull(p)[0]>=K-1e-9 for p,_ in ps]; ok=set()
        for rev in (0,1):
            idx=range(len(ps)) if not rev else range(len(ps)-1,-1,-1); prev=None; run=[]
            for i in idx:
                if x[i]: ok|=set(run); break
                p=ps[i][0] if not rev else ps[i][0][::-1]
                if not rises(prev,p): break
                run.append(i); prev=p[-1]
        bad=[i for i in range(len(ps)) if not x[i] and i not in ok]
        if not bad: return True
        # halve every piece that does not cross
        todo=[i for i in range(len(ps)) if not x[i] and ps[i][1]<DEPTH]
        if not todo or spent+2*len(todo)>READS: return False
        spent+=2*len(todo); new=[]
        for i,(p,d) in enumerate(ps):
            if i in todo: a,b=halve(p); new+=[(a,d+1),(b,d+1)]
            else: new.append((p,d))
        ps=new
def fclass(c):
    a=two(c)
    return a if not a.startswith('crease') or folded(c,1 if a[-1]=='+' else -1) else 'open'
def split(p,t):
    a=[c[0] for c in p];L=[a[0]];R=[a[-1]]
    while len(a)>1:
        a=[(1-t)*x+t*y for x,y in zip(a,a[1:])];L.append(a[0]);R.append(a[-1])
    return [pt(*L),pt(*R[::-1])]
rng=random.Random(2); S=[0,.5,.9,2,5,8,12,20,60,200]
def draw():
    n=rng.randint(1,4); d=rng.randint(1,4); s=rng.choice((1,-1)); v=rng.choice(S); out=[]
    for _ in range(n):
        c=[v]+[rng.choice(S)*rng.uniform(.7,1.3)*(1 if rng.random()<.93 else -.2) for _ in range(d)]; v=c[-1]; out.append([s*x for x in c])
    return out
def ev(p,t):
    a=[x[0] for x in p]
    while len(a)>1:a=[(1-t)*x+t*y for x,y in zip(a,a[1:])]
    return a[0]
moved=fmoved=cre=false=0; ex=[]; N=20000
for _ in range(N):
    c=[pt(*p) for p in draw()]; k=rng.randrange(len(c)); c2=c[:k]+split(c[k],rng.uniform(.05,.95))+c[k+1:]
    a,b=two(c),two(c2)
    if a!=b: moved+=1; v=[ev(p,i/500) for p in c for i in range(501)]; ex.append((a,b,round(min(v),4),round(max(v),4)))
    if fclass(c)!=fclass(c2): fmoved+=1
    if a.startswith('crease'):
        cre+=1; s=1 if a[-1]=='+' else -1; v=[s*ev(p,i/64) for p in c for i in range(65)]
        false+= min(v)<-1-1e-9 or max(v)<K-1e-6
print('knot insertion, of',N,'moved',moved,'fold rule moved',fmoved,'creases',cre,'false',false); print(ex[:6])
print('folded: lens end',fclass([pt(0,1e6)]),' slow lens',fclass([pt(-.9,40)]),' dip inside',fclass([pt(1e6,-1e6,1e6)]),' both ends close',fclass([pt(0,1e6),pt(1e6,0)]))
dec=bad=0
for _ in range(6000):
    c=draw(); w=rng.choice((.01,.1,.5,2)); box=[[(x-rng.random()*w,x+rng.random()*w) for x in p] for p in c]
    b=fclass(box)
    if b.startswith('crease'):
        dec+=1
        for _ in range(4):
            m=[[ (q,q) for q in (rng.uniform(*i) for i in p)] for p in box]
            if fclass(m)!=b: bad+=1; break
print('fold rule: boxes a crease',dec,'with a member that is not',bad)

# lean decided past eps at a point of a member, and the size of the shell left open
print('real tangency then crease',two([pt(0,0),pt(0,300)]),' crease, tangent stretch, crease',two([pt(300,0),pt(0,0),pt(0,300)]),' lean -3 at an end',two([pt(-3,50)]))
