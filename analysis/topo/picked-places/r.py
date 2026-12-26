import math,sys,itertools,traceback
sys.path.insert(0,'/root/.local/share/cad-work/topo-picked/cad/crates/pncad-py/tests')
from pncad import *
import pncad
from placing import against, slid, plane_on
def L(x): return Formula.length_in(x,m)
def prism(doc,pts,h):
    return doc.insert(Node.extrude(doc.insert(Node.polygon([(L(x),L(y)) for x,y in pts])),L(h)))
def box(doc,x0,x1,y0,y1,h,start=0):
    p=[(x0,y0),(x1,y0),(x1,y1),(x0,y1)]
    return prism(doc,p[start:]+p[:start],h)
def out(ev,n,f):
    p=ev.face_frame(n,f); return tuple(round(c if p.sense else -c,6)+0.0 for c in p.axis)
def V(c): return tuple(round(x.meters,6)+0.0 for x in c)
def ends(ev,n,e):
    vs=ev.all_vertices(n); return None
def vol(ev,b):
    return b.mass_properties(Settle.resolution(1e-6*m).within(4096.0)).enclosure.volume
def section(t): print('\n=== '+t)
def guard(f):
    try: f()
    except Exception as e: print('  FAILED',type(e).__name__,str(e)[:300])
