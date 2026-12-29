"""re-read: ruled spline (loft, degree 1) and bent spline walls by the notch; same truth as q1's cone for the ruled ones."""
from q1 import *
def loft(doc,secs,deg):
    ps=[doc.insert(Node.profile(l)) for l,_ in secs]
    return doc.insert(Node.loft(ps[0],[(p,[StationMove.slide("z",Formula.literal(z*m))]) for p,(_,z) in zip(ps[1:],secs[1:])],LoftMatch.in_order(),Formula.count(deg)))
Q=lambda r: circle_split(P((0,0)),Formula.literal(r*m),4,Formula.literal(0.3*rad))
def one(mk,g,sunk,sk,kind="edge"):
    doc=Doc("q2"); a=mk(doc); put(doc,plate(doc,g,kind),I,(0,0,-1),sk); put(doc,a,I,(0,0,-sunk*EPS),sk); return read(doc)[0]
if __name__=="__main__":
    bad=0
    for b in (5,20,25,28,35,60):
        a=math.radians(b); mk=lambda d: loft(d,[(Q(1),0),(Q(1+.4*math.cos(a)),.4*math.sin(a))],1)
        for g in (0,EPS,3*EPS,8*EPS,.5*math.sqrt(EPS),.1):
            for s in (0,.5):
                o=one(mk,g,s,True); d=dist(b,None,g,s*EPS)/EPS; f=not o and d<1.0001; bad+=f
                print("ruled b",b,"g/eps %.3g"%(g/EPS),"sunk",s,"d/eps %.3g"%d,kinds(o) if o else "QUIET","<<<<BAD" if f else "",flush=True)
    for nm,secs in (("bent out: level at the foot",[(1,0),(1.5,.135),(1.9,.6)]),("bent up",[(1,0),(1.1,.1),(1.8,.5)]),("steep then flatter",[(1,0),(1.2,.3),(1.8,.5)])):
        for g in (0,1e2*EPS,.5*math.sqrt(EPS),.1,-.3):
            try: o=one(lambda d: loft(d,[(Q(r),z) for r,z in secs],2),g,0,True); print(nm,"g %.3g"%g,kinds(o) if o else "QUIET",flush=True)
            except Exception as e: print("ERR",nm,g,str(e)[:200],flush=True)
    print("bad",bad)
