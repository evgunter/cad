# several seats, cavities, pockets, steps; containment
from lib import *
from p1shapes import *
def show(n,o):
    print(f"{n:70s} {len(o)} {kinds(o)}",flush=True)
    if "-v" in sys.argv:
        for s in o: print("     >",s)
from placing import against
def cut(doc,T,tools): return doc.insert(Node.subtract(T,[doc.output(against(doc,T,b,slid(*t))) for b,t in tools]))
def scene(f,skew=False):
    doc=Doc("s"); f(doc,skew); return read(doc)[0]
def pocket(rp,ro,zp,h,x=2,top=None):
    def f(doc,sk):
        T=ext(doc,sq,1); T=cut(doc,T,[(ext(doc,C(0,0,rp),2),(2,1.5,zp))])
        put(doc,T,I,(0,0,0),sk); put(doc,ext(doc,C(0,0,ro),h),I,(x,1.5,zp),sk)
    return f
H=30*EPS
for sk in(False,True):
    show(f"post in wider pocket, tops flush sk={sk}",scene(pocket(.6,.4,.5,.5),sk))
    show(f"post in wider pocket, 30e sunk sk={sk}",scene(lambda d,s:(put(d,cut(d,ext(d,sq,1),[(ext(d,C(0,0,.6),2),(2,1.5,.5))]),I,(0,0,0),s),put(d,ext(d,C(0,0,.4),.5),I,(2,1.5,.5-H),s)),sk))
    show(f"post in pocket, touching its wall sk={sk}",scene(pocket(.6,.4,.5,.5,2.2),sk))
    show(f"post in pocket, 30e into its wall sk={sk}",scene(pocket(.6,.4,.5,.5,2.2+H),sk))
    show(f"post in pocket, .1 into its wall sk={sk}",scene(pocket(.6,.4,.5,.5,2.3),sk))
    show(f"post wider than the pocket sk={sk}",scene(pocket(.4,.6,.5,.5),sk))
    # cavity: sealed box
    def cav(ro,zoff,h=.5,y=1.5):
        def f(doc,s):
            T=ext(doc,S(0,0,4,3),3); T=cut(doc,T,[(ext(doc,C(0,0,1),1),(2,1.5,1))])
            put(doc,T,I,(0,0,0),s); put(doc,ext(doc,C(0,0,ro),h),I,(2,y,1+zoff),s)
        return f
    for ro,zo,h,t in [(.5,0,.5,"stands on cavity floor"),(.5,0,1,"fills floor to ceiling"),(.5,-H,.5,"30e into floor"),(.5,0,1+H,"30e into ceiling"),(1.2,0,.5,"wider than cavity"),(1.2,0,1,"wider, floor to ceiling"),(.5,1,.5,"in material on the ceiling plane"),(.5,-.5,.5,"in material under the floor, tops flush"),(1.2,-.5,.5,"wider, in material under the floor"),(1.2,1,.5,"wider, in material over the ceiling"),(.5,-.5,2,"through both")]:
        show(f"cavity: post {t} sk={sk}",scene(cav(ro,zo,h),sk))
    # flush in material: post top on the plate's bottom plane etc
    for z,h,t in [(1,.5,"on top"),(.5,.5,"let in from the top"),(0,.5,"let in from the bottom"),(-.5,.5,"hung below"),(0,1,"through flush both"),(-.5,2,"through past both"),(0,1.5,"flush below, past above")]:
        for x in (2,4,4.5,4.6):
            show(f"post {t} at x={x} sk={sk}",scene(lambda d,s:(put(d,ext(d,sq,1),I,(0,0,0),s),put(d,ext(d,C(0,0,.5),h),I,(x,1.5,z),s)),sk))
