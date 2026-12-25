# A horn: the face between the unit circle and one of 0.4 inside it, from their common point
# on to one side. The inner circle stands `out` eps past touching, so the two cross twice
# within the band, and the horn's vertex is at either crossing or (out = 0) at the touch.
import math, sys, random, json, numpy as np
sys.path.insert(0, __import__('os').path.join(__import__('os').path.dirname(__file__), '..'))
import r2_10814_survey as R
EPS=1e-9; H=math.pi/2
rng=random.Random(9)
lines=[];truth={}
C0=R.Conic((0,-1.0),1.0,1.0)
for out in (0.0,0.5,0.85):
    ri=0.4
    Ci=R.Conic((0,-ri+out*EPS),ri,ri)
    # common points
    if out==0: xs=[0.0]
    else:
        lo,hi=0.0,1e-3
        f=lambda x: float(C0.implicit(Ci.pt(H-x/ri)))
        for _ in range(100):
            m=0.5*(lo+hi)
            if (f(m)>0)==(f(0.0)>0): lo=m
            else: hi=m
        xs=[-lo,lo]
    for xq in xs:
        for way in (1,-1):   # the horn runs on to +x or to -x
            ti=H-xq/ri
            q=Ci.pt(ti)
            to=R.foot(C0,q,H)
            ext=0.3
            if way>0:
                inner=R.Piece(Ci,ti,ti-ext/ri)         # cw, to the right
                outer=R.Piece(C0,to-ext,to)            # ccw, back to q
                horn=[inner,R.Piece.seg(inner.p1,outer.p0),outer]; onh='V0'
            else:
                outer=R.Piece(C0,to,to+ext)            # ccw, to the left, from q
                inner=R.Piece(Ci,ti+ext/ri,ti)         # cw, back to q
                horn=[outer,R.Piece.seg(outer.p1,inner.p0),inner]; onh='V0'
            twice = not R.simple(horn)
            others={'outer':C0,'inner':Ci,'mid':R.Conic((0,-0.7),0.7,0.7),'small':R.Conic((0,-0.2),0.2,0.2),
                    'line':R.Line((0,0),(1,0)),'above':R.Conic((0,0.5),0.5,0.5)}
            for kname,K in others.items():
                if abs(float(K.implicit(q)))>0.9*EPS: continue
                for up in (True,False):
                    for mode in ('thru','from','to'):
                        tk=R.foot(K,q,H if kname!='above' else -H)
                        rising = (kname in('line','above'))
                        made=R.face(rng,K,tk,rising,up,mode,1.0)
                        if made is None: continue
                        lo_,on=made
                        name=f"horn{'2x' if twice and out>0 else ''}_o{out}_x{'L' if xq<0 else 'R' if xq>0 else '0'}_w{way}_{kname}_{'up' if up else 'dn'}_{mode}"
                        line=" | ".join([" ".join(x.token() for x in horn)," ".join(x.token() for x in lo_),R.nums(q[0],q[1]),onh,on])
                        ra,rb,rq,_,_=R.parse_case("F x | "+line)
                        clear=min(R.clearance(ra,rq),R.clearance(rb,rq))
                        w=3.5e-5
                        radii=[w*k for k in (3,5,10,30,100,300,1000) if w*k<clear/2]
                        m=[R.share(ra,rb,rq,rho) for rho in radii]
                        def v(i):
                            if all(x[i]>0 for x in m) and all(x[i]>20*EPS for x in m[3:]): return True
                            if all(x[i]<0 for x in m): return False
                            return None
                        truth[name]=dict(same=v(0),opposite_ab=v(1),opposite_ba=v(2),faces=None,family='horn',modes=['horn',mode],ups=[True,up],gap=out,width=w,kinds='CC',tilt=0.0)
                        lines.append(f"F {name} | {line}")
open('special4.txt','w').write("\n".join(lines)+"\n"); json.dump(truth,open('tspecial4.json','w')); print(len(lines))
