# a tiny seat, walls that come back a hair from the plane far away, leaned within the seat's own band
from lib import *
def scene(s,h,t,dz,sk=False):
    b=.35
    A=loop([(0,-1),(4,-1),(4,-h,b),(s,0),(0,0)]) if False else None
    # lower: top flat 0..s, arc dips to (4,-h)
    lo=loop([(0,-2),(4,-2),(4,-h,-b),(s,0),(0,0)])
    up=loop([(0,0),(s,0,-b),(4,h),(4,2),(0,2)])
    doc=Doc("t"); put(doc,ext(doc,lo,1),UP,(0,0,0),sk)
    put(doc,ext(doc,up,1),mul(rot((0,1,0),t),UP),(0,.2,dz),sk)   # +t about y sinks +x
    return read(doc)[0]
for s in (1e-3,1e-2):
  for lean in (0,.2,.45,.9,3,30):
    for h in (0,100,500,3000):
      t=lean*EPS/s; gap=2*h*EPS-4*t
      for dz in (0,-.5*EPS):
        for sk in (False,True):
          try: o=scene(s,h*EPS,t,dz,sk)
          except Exception as e: print("ERR",str(e)[:100]); continue
          w="quiet" if not o else "OVERLAP" if any(over(x) for x in o) else "loud"
          bad = gap/EPS<-4 and w=="quiet"
          if w=="quiet" or bad or (dz==0 and not sk): print(f"{'!!' if bad else '  '} s={s} lean={lean}e over seat h={h}e dz={dz/EPS:.1f}e skew={sk} far gap={gap/EPS:.0f}e -> {w} {kinds(o)}",flush=True)
