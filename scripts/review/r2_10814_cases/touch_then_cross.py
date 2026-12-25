# A circle that touches a slanted ellipse at T and crosses it again N reaches on (the two
# stay within the band from T to the crossing X where N is small). Asked at T, at X, between.
import math, sys, random, json, numpy as np
sys.path.insert(0, __import__('os').path.join(__import__('os').path.dirname(__file__), '..'))
import r2_10814_survey as R
EPS=1e-9
rng=random.Random(5)
lines=[];ks=[];truth={}
for trial in range(400):
    a=math.exp(rng.uniform(math.log(0.3),math.log(2.0))); b=a*rng.uniform(0.3,0.9)
    at=rng.uniform(0.3,1.3)+rng.choice([0,math.pi/2,math.pi,1.5*math.pi])
    up=rng.random()<0.5
    t=(-a*math.sin(at), b*math.cos(at))
    turn=-math.atan2(t[1],t[0])+(0.0 if up else math.pi)
    E=R.Conic((0,0),a,b,turn); E.c=-(E.pt(at)-E.c)
    kap=a*b/(a*a*math.sin(at)**2+b*b*math.cos(at)**2)**1.5
    N=rng.choice([1,2,3,5,10,30])
    for sign in (1,-1):
        found=None
        for dk in np.geomspace(1e-5,3e-2,60):
            kc=kap+sign*dk
            if kc<=0: continue
            r=1/kc
            C=R.Conic((0,(r if up else -r)),r,r)
            reach=math.sqrt(1.8*EPS/dk)
            # the crossing: a sign change of the ellipse's distance to the circle, off T
            hs=np.geomspace(reach*0.3,0.3,400)
            for way in (1,-1):
                v=np.array([float(C.implicit(E.pt(at+way*h/ (a*b)**0.5))) for h in hs])
                idx=np.nonzero(np.sign(v[:-1])!=np.sign(v[1:]))[0]
                if len(idx):
                    lo,hi=hs[idx[0]],hs[idx[0]+1]
                    for _ in range(80):
                        m=0.5*(lo+hi)
                        if (float(C.implicit(E.pt(at+way*m/(a*b)**0.5)))>0)==(v[idx[0]]>0): lo=m
                        else: hi=m
                    tx=at+way*lo/(a*b)**0.5
                    dist=np.hypot(*(E.pt(tx)-E.pt(at)))
                    if found is None or abs(dist/reach-N)<abs(found[0]/found[1]-N):
                        found=(dist,reach,C,tx,way,dk)
        if found is None: continue
        dist,reach,C,tx,way,dk=found
        if not (0.5*N<dist/reach<2*N): continue
        where=rng.choice(['T','X','mid'])
        tq={'T':at,'X':tx,'mid':0.5*(at+tx)}[where]
        q=E.pt(tq)
        if abs(float(C.implicit(q)))>0.9*EPS: continue
        up_a,up_b=rng.random()<0.5,rng.random()<0.5
        modes=["thru","from","to"]
        mb=rng.choice(modes); ma=rng.choice(["thru","thru","from","to"])
        tc=R.foot(C,q,-0.5*math.pi if up else 0.5*math.pi)
        fa=R.face(rng,C,tc,up,up_a,ma,1.0); fb=R.face(rng,E,tq,up,up_b,mb,1.0)
        if fa is None or fb is None: continue
        (la,ona),(lb,onb)=fa,fb
        name=f"tx{trial}{'p' if sign>0 else 'm'}_N{dist/reach:.2g}_{where}"
        line=" | ".join([" ".join(x.token() for x in la)," ".join(x.token() for x in lb),R.nums(q[0],q[1]),ona,onb])
        ra,rb,rq,_,_=R.parse_case("F x | "+line)
        clear=min(R.clearance(ra,rq),R.clearance(rb,rq))
        radii=[dist*k for k in (3,5,10,20,40) if dist*k<clear/2]
        if len(radii)<3: continue
        m=[R.share(ra,rb,rq,rho) for rho in radii]
        def v(i):
            if all(x[i]>20*EPS for x in m): return True
            if all(x[i]<0 for x in m): return False
            return None
        truth[name]=dict(same=v(0),opposite_ab=v(1),opposite_ba=v(2),faces=None,family='tx',N=dist/reach,where=where,modes=[ma,mb],ups=[up_a,up_b],gap=0.0,width=reach,kinds='CE',tilt=0.0)
        lines.append(f"F {name} | {line}")
        ks.append(f"K {name} | {C.spec()} 0.0 6.283185307179586 {tc!r} | {E.spec()} 0.0 6.283185307179586 {tq!r}")
        ks.append(f"K {name}:r | {E.spec()} 0.0 6.283185307179586 {tq!r} | {C.spec()} 0.0 6.283185307179586 {tc!r}")
open('special3.txt','w').write("\n".join(ks+lines)+"\n"); json.dump(truth,open('tspecial3.json','w'))
print(len(lines))
