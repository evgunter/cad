from parts import *
from fractions import Fraction as Fr
from decimal import Decimal as D, getcontext
getcontext().prec=50
W,FAR=map(float,sys.argv[1:3]); ang=(0.6137,-2.1171)
def rot(th,p):
    # corners rounded once from exact values
    c,s=D(math.cos(th)),D(math.sin(th)); n=(c*c+s*s).sqrt(); c/=n; s/=n
    return tuple(float(v) for v in (c*D(p[0])-s*D(p[1]), s*D(p[0])+c*D(p[1])))
def verts(ev,n): return [tuple(c.meters for c in ev.vertex_position(n,v)) for v in ev.all_vertices(n)]
def lay(ev,n): return [(e,tuple(ev.edge_frame(n,e).axis),tuple(c.meters for c in ev.edge_frame(n,e).origin)) for e in ev.all_edges(n)]
worst={}
for sine in map(float,sys.argv[3].split(",")):
  for flip in (0,1):
    d=Doc("near"); pts=[(D(0),D(0)),(D(W),D(0)),(D(W),D(W)/3),(D(0),D(W)/3+D(W)*D(sine))]
    bs=[ext(d,poly([rot(t,q) for q in pts]),W/4) for t in ang]
    A=lambda a: Formula.angle_in(a,deg)
    b=d.place(bs[0],d.world,[MateValue(Coord.slide(k),L(v)) for k,v in zip("xyz",(FAR,FAR*.7,-FAR*.4))]+[MateValue(Coord.spin(k),A(v)) for k,v in zip("xyx",(33.3,41.7,-77.1))])
    ev=evaluate(d)
    pick=[]
    for th,q in zip(ang,bs):
        c,s=math.cos(th),math.sin(th)
        def un(v): return (c*v[0]+s*v[1],-s*v[0]+c*v[1],v[2])
        es=[(e,un(a),un(o)) for e,a,o in lay(ev,q)]
        al=[t for t in es if abs(abs(t[1][0])-1)<.01]
        pick.append((min(al,key=lambda t:(round(t[2][1]*1e6),t[2][2]))[0],max(al,key=lambda t:(round(t[2][1]*1e4),-t[2][2]))[0]))
    idx=[ [e for e,_,_ in lay(ev,q)] for q in bs]
    bn=lay(ev,b); be,te=[bn[idx[0].index(e)] for e in pick[0]]
    qb,qt=pick[1]
    try:
        m=d.finer_mate(Mate(PoseDef.axis(bs[1],qb),PoseDef.axis(b,be[0]),sense=MateSense.Same),Mate(RoleRead(PoseDef.axis(bs[1],qt),"direction"),RoleRead(PoseDef.axis(b,te[0]),"direction"),sense=MateSense.Same))
        c=d.place(bs[1],d.world,[m,MateValue(Coord.slide(),L(0))]); ev=evaluate(d); f=solve_document(d).fault(c)
        if f: print(sine,"FAULT"); break
        ax=be[1]; off=0
        for q,r in zip(verts(ev,b),verts(ev,c)):
            w=[x-y for x,y in zip(q,r)]; off=max(off,math.hypot(w[1]*ax[2]-w[2]*ax[1],w[2]*ax[0]-w[0]*ax[2],w[0]*ax[1]-w[1]*ax[0]))
        print(sine,"off",off,"m"); break
    except Exception as e: print(sine,type(e).__name__,str(e)[:300]); break
