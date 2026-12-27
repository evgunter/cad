"""python3 gen.py SEED COUNT MODE > faces: MODE exact (on the surface), off (each edge within the band off it), gap (edges short of their vertices)."""
from lib import *
import sys
seed,count,mode=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3]
rng=random.Random(seed)
def kappa():
    r=rng.random()
    if r<0.08: return 1.0
    if r<0.25: return rng.uniform(0.7,1.5)
    if r<0.35: return rng.choice([100.0,0.01,10,0.1])
    return 10**rng.uniform(-2,2)
def rv3(): return tuple(rng.gauss(0,1) for _ in range(3))
def place(kap):
    a=rng.choice([1.0,1.0,0.2,10**rng.uniform(-2,2)])
    if rng.random()<0.4: return Place(a,kap)
    far=10**rng.uniform(-1,3)*max(a,0.05); v=rv3(); 
    c=tuple(far*x for x in v); return Place(a,kap,c,rv3(),rv3())
import os
AMP=[float(os.environ.get('AMP','3e-10'))]
def pert():
    if mode!='off' or rng.random()<0.25: return None
    kind=rng.choice(['move','axis','grow','turn','mix','squash'])
    amp=rng.choice(AMP)*rng.choice([1,-1]); dirn=unit(V(*rv3())); g1,g2=rng.gauss(0,1),rng.gauss(0,1)
    def f(pl,c,p,q):
        a,b=unit(p),unit(q); n=cross(a,b)
        if kind=='move': return add(c,mul(dirn,amp)),p,q
        if kind=='axis': return add(c,mul(pl.k,amp)),p,q
        if kind=='grow': return c,add(p,mul(a,amp)),add(q,mul(b,amp))
        if kind=='squash': return c,add(p,mul(a,amp)),add(q,mul(b,-amp))
        if kind=='turn': return c,add(p,mul(n,amp*g1/3)),add(q,mul(n,amp*g2/3))
        return add(c,mul(dirn,amp/2)),add(p,add(mul(a,amp/3),mul(n,amp*g1/6))),add(q,add(mul(b,-amp/4),mul(n,amp*g2/6)))
    return f
def dress(loops,pl):
    for lp in loops:
        for a in lp:
            a.pert=pert()
            if mode=='gap' and not a.full and rng.random()<0.6:
                g=rng.choice([1e-10,3e-10,5e-10])/float(max(pl.a,pl.c)); a.cut=(g,0) if rng.random()<0.5 else (0,g)
def sine(): 
    r=rng.random()
    if r<0.15: return rng.choice([-1,1])*(1-10**rng.uniform(-9,-2))
    if r<0.25: return 0.0
    return rng.uniform(-0.99,0.99)
i=0
while i<count:
    kap=kappa(); pl=place(kap); fam=rng.choice(['cap','cap','tcap','star','star','star','polar','thru','wedge','rect','step','notch','win','hole','lune'])
    held=[]; both=[NP,SP]
    if fam=='cap' or fam=='tcap':
        tilt=rng.uniform(0,math.pi) if fam=='cap' else rng.choice([0,10**rng.uniform(-11,-5),math.pi/2-rng.choice([0,10**rng.uniform(-11,-5)])])
        d=sine() if rng.random()<0.5 else rng.uniform(-0.9,0.9)
        lp,m=cap(mpf(tilt),mpf(rng.uniform(-3,3)),mpf(d)); lp[0].flip=rng.random()<0.5; loops=[lp]
        held=[p for p in both if dot(p,m)>d+mpf('1e-13')]
        if any(abs(dot(p,m)-d)<=mpf('1e-7') for p in both): continue
        if 1-abs(d)<1e-14: continue
    elif fam in('star','polar','thru'):
        size=10**rng.uniform(-3,0.05); c0=V(*rv3()) if fam=='star' or rng.random()<0.3 else add(rng.choice(both),mul(V(*rv3()),size*rng.uniform(0,0.6)))
        at=rng.choice(both) if fam=='thru' else None
        if at is not None: # a vertex at a pole
            c0=add(at,mul(cross(at,unit(V(*rv3()))),size*0.7))
        n=rng.choice([3,4,5,6]); lp=star(rng,c0,size,n,0.4 if at is None else 0.1,at=None)
        if at is not None:
            # put the first vertex at the pole, keeping the rest on the far side
            lp=star(rng,c0,size*0.7,n,0.1,at=None); vs=[a.A for a in lp]; j=min(range(n),key=lambda j:norm(sub(vs[j],at))); vs[j]=at; es=[]
            for A,B in zip(vs,vs[1:]+vs[:1]): es.append(Arc(A,B,cross(A,B),flip=rng.random()<0.5))
            lp=es
        loops=[lp]; held=[p for p in both if (at is None or p!=at) and abs(dot(p,unit(c0)))>0 and dot(p,unit(c0))>0 and inside(lp,p)==1]
    elif fam=='wedge':
        u0=rng.uniform(-3,3); u1=u0+rng.uniform(0.05,3); t=rng.uniform(0,0.6); d=rng.uniform(0.1,0.75)*math.cos(t); m=(mp.sin(t),mpf(0),mp.cos(t))
        def foot(u):
            aa,bb=mp.cos(t),mp.sin(t)*mp.cos(u); th=mp.atan2(bb,aa)+mp.acos(mpf(d)/mp.hypot(aa,bb)); return th
        A,B=[(mp.sin(foot(mpf(u)))*mp.cos(u),mp.sin(foot(mpf(u)))*mp.sin(u),mp.cos(foot(mpf(u)))) for u in(u0,u1)]
        lp=[Arc(NP,A,cross(NP,(mp.cos(u0),mp.sin(u0),mpf(0)))),Arc(A,B,m),Arc(B,NP,cross((mp.cos(u1),mp.sin(u1),mpf(0)),NP),flip=True)]; loops=[lp]
    elif fam in('rect','lune'):
        u0=rng.uniform(-3,3); u1=u0+rng.choice([rng.uniform(0.01,6),10**rng.uniform(-3,0)]); s=sorted([sine(),sine()]) if fam=='rect' else [-1,1]
        if rng.random()<0.3 and fam=='rect': s[rng.choice([0,1])]=None; s=[-1 if s[0] is None else s[0],1 if s[1] is None else s[1]]
        if s[1]-s[0]<1e-7: continue
        loops=[chart([(u0,s[0]),(u1,s[0]),(u1,s[1]),(u0,s[1])])]
    elif fam in('step','notch'):
        s=sorted(sine() for _ in range(3)); u=[0.0]+sorted(rng.uniform(0.05,3) for _ in range(3))
        if min(s[1]-s[0],s[2]-s[1])<1e-6 or min(u[1]-u[0],u[2]-u[1],u[3]-u[2])<1e-3: continue
        if fam=='step': c=[(u[0],s[0]),(u[3],s[0]),(u[3],s[2]),(u[1],s[2]),(u[1],s[1]),(u[0],s[1])]
        else: c=[(u[0],s[0]),(u[3],s[0]),(u[3],s[2]),(u[2],s[2]),(u[2],s[1]),(u[1],s[1]),(u[1],s[2]),(u[0],s[2])]
        if rng.random()<0.3: c=[(x,-y) for x,y in reversed(c)]
        loops=[chart(c)]
    elif fam=='win':
        s=sorted(rng.uniform(-0.98,0.98) for _ in range(4)); u=rng.uniform(-3,3); w=rng.uniform(0.05,5.5)
        if min(b-a for a,b in zip(s,s[1:]))<1e-3: continue
        loops=[[parallel(0,2*mp.pi,s[0])],[parallel(2*mp.pi,0,s[3])],chart([(u,s[1]),(u,s[2]),(u+w,s[2]),(u+w,s[1])])]
    elif fam=='hole':
        t=mpf(rng.uniform(0,3.1)); az=mpf(rng.uniform(-3,3)); d=mpf(rng.uniform(-0.5,0.5)); lp,m=cap(t,az,d)
        if any(abs(dot(p,m)-d)<1e-3 for p in both): continue
        c0=add(m,mul(V(*rv3()),0.05)); h=star(rng,c0,rng.uniform(0.05,0.4),4,0.2)
        if any(abs(dot(p,unit(c0)))>0.9 and inside(h,p) not in(0,1) for p in both): continue
        loops=[lp,reverse([h])[0]]; held=[p for p in both if dot(p,m)>d and not(dot(p,unit(c0))>0 and inside(h,p)==1)]
    if rng.random()<0.3 and fam not in('hole','win'):
        # what is left of the surface
        onb=[p for p in both if any(norm(sub(a.A,p))<1e-12 for lp in loops for a in lp)]
        loops=reverse(loops); held=[p for p in both if p not in held and p not in onb]
        if fam in('rect','step','notch','lune'): 
            if fam=='lune' : held=[]
        fam+='R'
    along=rng.random()<0.7
    if not along: loops=reverse(loops)
    dress(loops,pl)
    try: print(line('%s:%d:%d:%.3g:%.2g'%(fam,i,along,kap,float(pl.a)),pl,loops,held,along))
    except Exception as e: print('gen',e,file=sys.stderr); continue
    i+=1
