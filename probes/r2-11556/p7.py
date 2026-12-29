# spline and leaning walls over a rim
from lib import *
from p1shapes import *
def show(n,o):
    print(f"{n:78s} {len(o)} {kinds(o)}",flush=True)
    if "-v" in sys.argv:
        for s in o: print("     >",s)
def loft(doc,secs,deg=2):
    ps=[doc.insert(Node.profile(l)) for l,_ in secs]
    return doc.insert(Node.loft(ps[0],[(p,[StationMove.slide("z",Formula.literal(z*m))]) for p,(_,z) in zip(ps[1:],secs[1:])],LoftMatch.in_order(),Formula.count(deg)))
H=30*EPS
def scene(under,over,t,sk): 
    doc=Doc("l"); put(doc,under(doc),I,(0,0,0),sk); put(doc,over(doc),I,t,sk); return read(doc)[0]
Q=lambda r: circle_split(P((0,0)),Formula.literal(r*m),4,Formula.literal(0.3*rad))
barrel=lambda d: loft(d,[(Q(.5),0),(Q(.7),.25),(Q(.5),.5)])
waist=lambda d: loft(d,[(Q(.5),0),(Q(.35),.25),(Q(.5),.5)])
flare=lambda d: loft(d,[(Q(.5),0),(Q(1.),.02),(Q(1.),.5)])
dip=lambda d: loft(d,[(Q(.5),.0),(Q(1.),.02),(Q(1.2),.005),(Q(1.),.5)],3)
lean=lambda d: d.insert(Node.extrude(d.insert(Node.profile(C(0,0,.5))),Formula.literal(.5*m),(Formula.literal(.3*m),Formula.literal(.1*m))))
box=lambda d: ext(d,sq,1); disc=lambda d: ext(d,C(4,1.5,1),1); 
holed=lambda d: ext(d,[sq,C(3.6,1.5,.3)],1)
def dn(f,h=.5):   # turned over, hung below z=1? used as the lower part
    return f
for n,u in(("plate",box),("disc",disc),("holed plate",holed)):
    for nn,o in(("barrel",barrel),("waist",waist),("flare .02",flare),("dip loft",dip),("leaning rod",lean)):
        for sk in(False,True):
            for x in (4,3):
                for z,zn in((1,""),(1-H," 30e in"),(1-.02," .02 in")):
                    if sk and zn: continue
                    try: show(f"{nn} on {n} at x={x}{zn} skew={sk}",scene(u,o,(x,1.5,z),sk))
                    except Exception as e: print("ERR",nn,n,type(e).__name__,str(e)[:160],flush=True)
# spline against spline: a waist under a barrel, offset
FL=rot((1,0,0),math.pi)
for z in (0,-H,-.01):
    doc=Doc("ss"); put(doc,waist(doc),FL,(0,0,0)); put(doc,barrel(doc),I,(.4,0,z)); show(f"barrel on upside-down waist off .4 z={z:.3g}",read(doc)[0])
    doc=Doc("ss"); put(doc,flare(doc),FL,(0,0,0)); put(doc,flare(doc),I,(.4,0,z)); show(f"flare on upside-down flare off .4 z={z:.3g}",read(doc)[0])
    doc=Doc("ss"); put(doc,lean(doc),FL,(0,0,0)); put(doc,lean(doc),I,(.4,0,z)); show(f"lean on upside-down lean off .4 z={z:.3g}",read(doc)[0])
