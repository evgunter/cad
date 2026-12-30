from parts import *
def shape(d,by):
    s,c=math.sin(math.radians(by)),math.cos(math.radians(by))
    return ext(d,poly([(-20,-10),(30,-10),(30-40*s,-10+40*c),(-20,60)]),30),(c,s,0)
def go(on,to,label=""):
    d=Doc("lean"); p,n=shape(d,on); q,m=shape(d,to); b=d.place(q,d.world); ev=evaluate(d)
    ax=lambda x:[e for e in ev.all_edges(x) if abs(ev.edge_frame(x,e).axis[0])>1-1e-12 and abs(ev.edge_frame(x,e).origin[1].meters+.01)<1e-9 and abs(ev.edge_frame(x,e).origin[2].meters)<1e-9][0]
    fc=lambda x,n:[f for f in ev.all_faces(x) if ev.face_carrier_kind(x,f)==SurfaceKind.Plane and sum((u-v)**2 for u,v in zip(norm(ev,x,f)[0],n))<1e-20][0]
    A=Mate(PoseDef.axis(p,ax(p)),PoseDef.axis(b,ax(q)),sense=MateSense.Same)
    P=Mate(PoseDef.plane(p,fc(p,n)),PoseDef.plane(b,fc(q,m)),sense=MateSense.Same)
    try: r=d.finer_mate(A,P); print(on,to,"OK" if r else None); return
    except pncad.NoFinerMate as e: print(on,to,e.variant,"angle",None if e.angle is None else math.degrees(e.angle),"distance",e.distance,"one",bool(e.one),"|",str(e)[:330]); one=e.one
    if one:
        for spin in (0,60,90,180):
            c=d.place(p,d.world,[one,MateValue(Coord.spin(),Formula.angle_in(spin,deg))]); ev2=evaluate(d); f=solve_document(d).fault(c)
            if f: print("  fault",f); break
            i=ev.all_faces(p).index(fc(p,n)); g=ev2.all_faces(c)[i]
            a=norm(ev2,c,g)[0]; print("   spin",spin,"the two faces stand",round(math.degrees(math.acos(max(-1,min(1,sum(u*v for u,v in zip(a,m)))))),3),"deg apart")

import itertools
for a in [45,1,5,30,45.0000001,60,80]+[45+k*1e-15*7 for k in range(-3,4)]:
    try: go(a,a)
    except IndexError: print(a,"no edge")
go(45,45+1e-7); go(10,10.0000001); go(10,10.00001)
