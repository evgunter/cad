# near-level walls: rims a hair apart, seat elsewhere
from lib import *
def show(n,o):
    print(f"{n:70s} {len(o)} {kinds(o)}",flush=True)
    if "-v" in sys.argv:
        for s in o: print("     >",s)
B=math.tan(math.pi/8)
# 2D: extruded along y. lower plate's top ends at x=b with a rolled edge R; upper's bottom ends at a<b, rolled edge R
def low(b,R): return loop([(-3,-1),(b+R,-1),(b+R,-R,B),(b,0),(-3,0)])
def upp(a,R): return loop([(-2,0),(a,0,B),(a+R,R),(a+R,1),(-2,1)])
def main():
    if '-c' not in sys.argv: print("== rolled edges, seat reaches x=0, lower rim at d")
    for d in [] if '-c' in sys.argv else [0,.3*EPS,3*EPS,30*EPS,1e2*EPS,1e3*EPS,math.sqrt(EPS)*.1,math.sqrt(EPS)*.5,math.sqrt(EPS)*2,.05]:
        for z in (0,-.8*EPS):
            show(f"d={d:.3g} z={z:.2g}",two(low(d,.1),1,upp(0,.1),1,(0,.2,z),Ma=UP,Mb=UP))
    print("== cone-shallow, disconnected from the seat")
    # lower: plate with crater cone from r=1+g falling inward slope s to r=.5 then hole. upper: disc r<1 w/ cone rising slope s, union bar
    s=1e-3
    def lowrev(g,off=0): return loop([(.5,-1),(3,-1),(3,0),(1+g,0),(.5,-s*(.5+g))])
    def upprev(): return loop([(0,0),(1,0),(2,s*1),(2,1),(0,1)])
    def scene(g,z,bar=True,skew=False,h=0):
        doc=Doc("r2"); a=rev(doc,lowrev(g)); bn=revn(doc,upprev()); b=doc.output(bn,0)
        # b in its own coords, axis y. bar along x: box in own coords y in[0,.5]
        if bar:
            br=ext(doc,loop([(0,0),(2.8,0),(2.8,.5),(0,.5)]),.4)
            from placing import against
            q=against(doc,bn,br,Frame.translation((0*m,0*m,-.2*m)))
            b=doc.insert(Node.union([b,doc.output(q)]))
        put(doc,a,UP,(0,0,0),skew); put(doc,b,UP,(0,0,z),skew)
        return read(doc)[0]
    for bar in (True,):
      for g in [0,100*EPS,400*EPS,900*EPS,1500*EPS,4000*EPS,.01]:
        for z in (0,-.9*EPS):
            try: show(f"bar={bar} rims {g:.3g} apart (walls {s*g/EPS:.2f}e apart) z={z:.2g}",scene(g,z,bar))
            except Exception as e: print("ERR",bar,g,z,type(e).__name__,str(e)[:300])
if __name__=="__main__": main()
