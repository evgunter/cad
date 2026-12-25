import sys,json
from lib import *
import lib
def cells(d,n,vol=True,names=False,port=None):
    ev=evaluate(d)
    if not ev.succeeded(n): return {'ERR':1}
    out=[]
    w=n if port is None else d.output(n,port)
    q=lambda s:re.sub(r'(\d+):[0-9a-f]{16}',r'\1',str(s))
    for v in ev.all_vertices(w):
        try: out.append(('V',q(v),[round(c.meters,4)+0. for c in ev.vertex_position(w,v)]))
        except Exception: pass
    for p in NodePick.build_all(ev,n,.002*m):
        if port is not None and p.body!=port: continue
        me=p.mesh; P=[tuple(c.meters for c in x) for x in me.positions]
        for i,nm in enumerate(p.patch_names(ev)):
            s=[0.]*4
            for a,b,c in me.patch(i):
                A,B,C=P[a],P[b],P[c]; u=[B[k]-A[k] for k in range(3)]; z=[C[k]-A[k] for k in range(3)]
                ar=math.sqrt((u[1]*z[2]-u[2]*z[1])**2+(u[2]*z[0]-u[0]*z[2])**2+(u[0]*z[1]-u[1]*z[0])**2)/2
                s[3]+=ar
                for k in range(3): s[k]+=ar*(A[k]+B[k]+C[k])/3
            out.append(('F',q(nm),[s[0]/s[3],s[1]/s[3],s[2]/s[3],s[3]]))
        for nm,bd in zip(p.boundary_names(ev),me.boundaries):
            l_=0;c=[0,0,0]
            for a,b in zip(bd,bd[1:]):
                l=math.dist(P[a],P[b]);l_+=l
                for k in range(3): c[k]+=l*(P[a][k]+P[b][k])/2
            out.append(('E',q(nm),[c[0]/l_,c[1]/l_,c[2]/l_,l_]))
    return {'cells':out}
mod,name=sys.argv[1:]
M=__import__(mod)
for x in list(sys.modules.values()):
    if getattr(x,'sig',None) is lib.sig and x is not lib: x.sig=cells
lib.sig=cells
print('@@'+json.dumps(M.scenes[name]()))
