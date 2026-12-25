import math,sys,re,json,collections,random
from pncad import *
def L(x): return x*m
def at(doc,b,on,x=0,y=0,z=0): return doc.place(b,doc.space(on),Placed.unmated([MateValue(Coord.slide(a),v*m) for a,v in zip("xyz",(x,y,z)) if v] or [MateValue(Coord.slide("z"),0*m)]))
def cyl(doc,r,h,n=None,ph=0.0):
    c=circle((L(0),L(0)),L(r)) if n is None else circle_split((L(0),L(0)),L(r),n,ph*rad)
    return doc.insert(Node.extrude(doc.insert(Node.profile(c)),L(h)))
def poly(doc,pts,h): return doc.insert(Node.extrude(doc.insert(Node.polygon([(Formula.length_in(x,m),Formula.length_in(y,m)) for x,y in pts])),L(h)))
def box(doc,x,y,h): return poly(doc,[(-x,-y),(x,-y),(x,y),(-x,y)],h)
def rev(doc,pts):   # turned about its own y; returned as its body output
    return doc.output(doc.insert(Node.revolve(doc.insert(Node.polygon([(Formula.length_in(x,m),Formula.length_in(y,m)) for x,y in pts])),Pose2Def.moved("y"),Formula.angle_in(2*math.pi,rad))),0)
def stand(doc,b,on,z=0,spin=0.0,x=0,y=0):
    mv=[MateValue(Coord.spin("x"),Formula.turn_over(4))]
    if spin: mv.append(MateValue(Coord.spin("z"),spin*rad)) if False else None
    mv=[q for q in mv if q]
    for a,v in zip("xyz",(x,y,z)):
        if v: mv.append(MateValue(Coord.slide(a),v*m))
    return doc.place(b,doc.space(on),Placed.unmated(mv))
def sub(doc,a,*b): return doc.insert(Node.subtract(a,list(b) if len(b)>1 else b[0]))
# --- parts: each returns body, touch radius, z of the touched circle, centre
def bore(doc,n,ph): p=box(doc,2,2,1); return sub(doc,p,at(doc,cyl(doc,1,3,n,ph),p,z=-1))
def rodp(doc,n,ph): return cyl(doc,1,1,n,ph)
def boss(doc,n,ph): p=box(doc,2,2,1); return doc.insert(Node.union([p,at(doc,cyl(doc,1,1,n,ph),p,z=-1+0.0)]))   # hangs below: foot on z=0
def bossup(doc,n,ph): p=box(doc,2,2,1); return doc.insert(Node.union([p,at(doc,cyl(doc,1,2,n,ph),p)]))       # foot on z=1
def blind(doc,n,ph): p=box(doc,2,2,2); return sub(doc,p,at(doc,cyl(doc,1,2,n,ph),p,z=1))                     # floor on z=1
def cbore(doc,n,ph):
    p=box(doc,2,2,2); a=sub(doc,p,at(doc,cyl(doc,1.5,2,n,ph),p,z=1)); return sub(doc,a,at(doc,cyl(doc,1,4,n,ph),a,z=-1))
def cone(doc,n,ph): p=box(doc,2,2,1); return sub(doc,p,stand(doc,rev(doc,[(0,-1),(1.5,-1),(.5,2-1),(0.0,2-1)]),p,z=0.0))
PARTS={'bore':(bore,1,0),'rod':(rodp,1,0),'boss-':(boss,1,0),'boss+':(bossup,1,1),'blind':(blind,1,1),'cbore':(cbore,1,1),'cbfloor':(cbore,1.5,1)}
sys.path.insert(0,'/home/user/wm/crates/pncad-py/tests')
import placing
def knife(doc,body,c,r,z,psi,phi):
    """The plane touching the circle (c,r) on z at azimuth phi, leaning psi off the upright; psi over a full turn."""
    sp,cp,sf,cf=math.sin(psi),math.cos(psi),math.sin(phi),math.cos(phi)
    fr=placing.axes_at((c[0]+r*cf,c[1]+r*sf,z),(-sf,cf,0),(-sp*cf,-sp*sf,cp))
    d=doc.insert(Node.datum(doc.space(body),Placed.unmated(placing.moves(doc,fr))))
    return RoleRead(doc.output(d,0),"xy")
Q=Settle.resolution(float(__import__('os').environ.get('RES','1e-9'))*m).within(4096.0)
def vol(b): return b.mass_properties(Q).met().volume
def meshcheck(b,d,what):
    M=b.tessellate(d*m); P=[tuple(float(c.meters) for c in p) for p in M.positions]; T=M.triangles
    E=collections.Counter()
    for a,b_,c in T:
        for u,v in((a,b_),(b_,c),(c,a)): E[(u,v)]+=1
    if any(E[(v,u)]!=n or n!=1 for (u,v),n in E.items()): return "OPEN"
    V=0; deg=0; tri=collections.Counter()
    for a,b_,c in T:
        p,q,r=P[a],P[b_],P[c]
        V+=(p[0]*(q[1]*r[2]-q[2]*r[1])-p[1]*(q[0]*r[2]-q[2]*r[0])+p[2]*(q[0]*r[1]-q[1]*r[0]))/6
        tri[tuple(sorted((p,q,r)))]+=1
        if len({p,q,r})<3: deg+=1
    # two triangles on one three points, or an edge at one position used more than once each way
    G=collections.Counter()
    for a,b_,c in T:
        for u,v in((a,b_),(b_,c),(c,a)): G[(P[u],P[v])]+=1
    return V,deg,sum(n>1 for n in tri.values()),sum(n>1 for n in G.values())
def senses(ev,o):
    """The crossings by sense, with ties."""
    c=collections.Counter(); 
    for v in ev.all_vertices(o):
        s=json.dumps(v,sort_keys=True) if not isinstance(v,str) else v
        k=[t for t in('inside','outside','through','on_tool','enters','leaves') if t in s.lower()[:4000]]
        c['+'.join(k) or '-']+=1
    return dict(c)
def scene(part,n,ph,psi,phi,eps_in=0.0,mk=None,mesh=True,deltas=(.05,.4)):
    f,r,z=PARTS[part]; doc=Doc(); b=f(doc,n,ph)
    if mk: b=mk(doc,b)
    t=doc.insert(Node.split(b,knife(doc,b,(0,0),r-eps_in,z,psi,phi))); ev=evaluate(doc)
    v0=vol(ev.value(b).body())
    try: hs=ev.value(t).split()
    except Exception as e: return ('REF',str(e)),None
    out=[]; V=0
    for k,h in enumerate(hs):
        if h is None: out.append('empty'); continue
        o=doc.output(t,k)
        try: h.validate()
        except Exception as e: return ('INVALID',str(e)),None
        v=vol(h); V+=v; ns=ev.all_vertices(o); 
        rec=[len(ns),len(set(ns)),len(ev.all_edges(o)),len(ev.all_faces(o))]
        if mesh:
            for d in deltas:
                try: q=meshcheck(h,d,'')
                except Exception as e: q='NOMESH '+str(e)[:120]
                if isinstance(q,tuple) :
                    bad=[]
                    if abs(q[0]-v)>max(3*d,.02)*6: bad.append(f'vol {q[0]:.4f}/{v:.4f}')
                    if q[1]: bad.append(f'deg{q[1]}')
                    if q[2]: bad.append(f'dup{q[2]}')
                    if q[3]: bad.append(f'geomedge{q[3]}')
                    q=bad or 'ok'
                rec.append(q)
        out.append(rec)
    if abs(V-v0)>float(__import__('os').environ.get('RES','1e-9'))*20*max(1,v0): return ('VOL',f'{V} {v0}'),(doc,t,ev)
    return ('OK',out),(doc,t,ev)
