from t1 import *
from s2 import splitter
"""Splits whose plane touches an edge or passes a corner; names head against base."""
import n4
scenes={}
def sp(name,mk,a,b,c):
    def g():
        d=Doc(); t=mk(d); n=splitter(d,t,a,b,c)
        ev=evaluate(d)
        if not ev.succeeded(n):
            try: ev.value(n)
            except Exception as e: return {'ERR':tidy(e)}
        out={}
        whole=mesh_of(ev,t)
        for port in (0,1):
            w=d.output(n,port)
            if ev.value(n).split()[port] is None: out[port]='empty'; continue
            ns=sorted([re.sub(r'\d+:[0-9a-f]{16}','H',str(x)) for x in ev.all_faces(w)+ev.all_edges(w)+ev.all_vertices(w)])
            tied=0; hv=mesh_half(ev,n,port); sh,sb=whole_names(whole,hv)
            for x in ev.all_faces(w)+ev.all_edges(w)+ev.all_vertices(w):
                try: tied+='nique' not in repr(ev.denotation(w,x))
                except Exception: tied+=1000
            out[port]=(len(ev.all_faces(w)),len(ev.all_edges(w)),len(ev.all_vertices(w)),tied,hashlib.md5('|'.join(ns).encode()).hexdigest()[:8],repr(ev.value(n).split()[port].mass_properties(Settle.resolution(1e-5*m).within(65536.)).met().volume)[:44])
            if sh or sb: out[f'w{port}']=(sh,sb)
            if os.environ.get('NAMES'): out[f'n{port}']=ns
        return out
    scenes[name]=g
def mesh_half(ev,n,port):
    """mesh_of, one half"""
    out={}
    for p in NodePick.build_all(ev,n,TOLM*m):
        if p.body!=port: continue
        me=p.mesh; P=[tuple(c.meters for c in x) for x in me.positions]
        for nm,bd in zip(p.boundary_names(ev),me.boundaries): out.setdefault(str(nm),[]).append(sum(math.dist(P[a],P[b]) for a,b in zip(bd,bd[1:])))
        for nm in p.patch_names(ev): out.setdefault(str(nm),[]).append(0)
    return out
r2=math.sqrt(.5)
Y=(0,1,0);Z=(0,0,1);X_=(1,0,0)
bod={'cyl':lambda d:cyl(d,1,2),'cup':lambda d:S(d,cyl(d,1,2),cyl(d,.8,3,slid(0,0,.3))),'brick':lambda d:box(d,(-1,1),(-1,1),(0,2)),'ring':lambda d:ring(d),
 'slot':lambda d:S(d,cyl(d,1,2),box(d,(-2,-.4),(-.2,.3),(1.2,3))),'peg':lambda d:U(d,box(d,(-1,1),(-1,1),(0,1)),cyl(d,.5,1,slid(0,0,1)))}
pl={'tan':((0,0,1),(1,0,0),(0,r2,r2)),'rim':((0,-1,2),(1,0,0),(0,r2,-r2)),'rim2':((0,-1,2),(1,0,0),(0,r2,r2)),'corner':((1,1,2),(r2,-r2,0),(r2*r2,r2*r2,-r2)),'corner2':((1,-1,2),(r2,r2,0),(-.5,.5,-r2)),'axis':((0,0,0),(1,0,0),(0,0,1)),'axis2':((0,0,0),(0,1,0),(0,0,1)),'diag':((0,0,0),(r2,r2,0),(0,0,1)),
 'top':((0,0,1.999),(1,0,0),(0,1,0)),'one':((0,0,1),(1,0,0),(0,1,0)),'in7':((.7,0,0),(0,1,0),(0,0,1)),'slot':((0,.3,0),(1,0,0),(0,0,1)),'eq':((0,0,0),(1,0,0),(0,1,0)),'flank':((.5,0,0),(0,1,0),(0,0,1)),'tilt':((0,0,.9),(.98,0,.19899748742132398),(0,1,0))}
for b in bod:
    for p in pl: sp(f'{b}_{p}',bod[b],*pl[p])
