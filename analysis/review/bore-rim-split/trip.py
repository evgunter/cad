from more_base import *
from kinds import cross,tilted,ellknife,slant
import pncad
def half(psi,phi,n=2,ph=1.4):
    doc=Doc(); b=PARTS['bore'][0](doc,n,ph); t=doc.insert(Node.split(b,knife(doc,b,(0,0),1,0,psi,phi))); return doc,b,t
def chk(tag,B,ds=(.002,.05,.4)):
    r=[]
    for d in ds:
        try: q=meshcheck(B,d,''); r.append(q if q=='OPEN' else 'ok' if not any(q[1:]) else q[1:])
        except Exception as e: r.append('NOMESH '+str(e)[:140])
    print('  ',tag,r,flush=True)
def near_pts(B,p,d=.05):
    P=[tuple(float(c.meters) for c in q) for q in B.tessellate(d*m).positions]; return [q for q in P if max(abs(a-b) for a,b in zip(p,q))<1e-7]
for psi,phi in((.3,.4),(.05,2.2),(1.2,4.0)):
    print(psi,phi); doc,b,t=half(psi,phi); o=doc.output(t,1); ev=evaluate(doc); p=(math.cos(phi),math.sin(phi),0)
    print('   bits at the pinch',len(near_pts(ev.value(t).split()[1],p)),'mesh points',len(set(near_pts(ev.value(t).split()[1],p))),'place(s)')
    # moved, mirrored, cut again, joined
    fr=placing.axes_at((.1,.7,-.3),(1,.3,.2),(-.1,1,.4)); mv=doc.place(o,doc.world,Placed.unmated(placing.moves(doc,fr)))
    mi=doc.insert(Node.mirror(o,knife(doc,b,(0,0),.3,.2,.4,1.0)))
    hole=doc.insert(Node.subtract(o,C(doc,b,.2,5,x=-1.6,y=-1.6,z=-1)))
    slab=doc.insert(Node.subtract(o,C(doc,b,9,5,z=.8)))
    un=doc.insert(Node.union([o,at(doc,box(doc,.5,.5,1),b,x=-3 if False else -2.2,z=0)]))
    ev=evaluate(doc)
    for tag,n in(('moved',mv),('mirrored',mi),('drilled',hole),('cut down',slab),('joined',un)):
        try: B=ev.value(n).body(); chk(tag,B)
        except Exception as e: print('  ',tag,'REF',str(e)[:230],flush=True)
    for tag,n in(('half',o),('drilled',hole),('moved',mv)):
        try:
            s=ev.step(n) if hasattr(ev,'step') else ev.export_step(n)
            R=import_step(s); chk('STEP '+tag,R.body)
            s2=re.sub(r'(CARTESIAN_POINT\s*\(\s*\'[^\']*\'\s*,\s*\()([^)]*)\)',r'\1\2)',s)
        except Exception as e: print('  ','STEP',tag,'REF',type(e).__name__,str(e)[:260],flush=True)
