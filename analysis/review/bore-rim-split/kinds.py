from more_base import *
S=lambda doc,p,pts,z,h: at(doc,poly(doc,pts,h),p,z=z)
def slant(doc):  # a bore whose upper rim is an ellipse: block with a slanted top z=1+.5x
    p=box(doc,2,2,3); c=C(doc,p,1,6,z=-1)
    w=doc.place(box(doc,9,9,9),doc.space(p),Placed.unmated(placing.moves(doc,placing.axes_at((0,0,1.5),(1,0,.5),(0,1,0)))))
    return sub(doc,sub(doc,p,w),c)
def cross(doc):  # two bores that meet at right angles
    p=box(doc,2,2,2); a=C(doc,p,.6,4,z=-1)
    q=doc.place(cyl(doc,.4,9),doc.space(p),Placed.unmated(placing.moves(doc,placing.axes_at((-4,0,1),(0,1,0),(0,0,1)))))
    return sub(doc,p,a,q)
def slot(doc):
    p=box(doc,3,2,1)
    o=Open.at((L(-1),L(-.5))).line_to((L(1),L(-.5))).tangent().tangent_arc_to((L(1),L(.5))).tangent().line(L(2)).tangent().tangent_arc_to(Start.arrives_tangent())
    s=doc.insert(Node.extrude(doc.insert(Node.profile(o)),L(3))); return sub(doc,p,at(doc,s,p,z=-1))
def conebore(doc):
    p=box(doc,2,2,1); return sub(doc,p,stand(doc,rev(doc,[(0,-2),(1.25,-2),(.5,1),(.25,2),(0,2)]),p))
def tilted(doc): # bore not square to the face: rim an ellipse on z=0
    p=box(doc,2,2,1); c=doc.place(cyl(doc,.8,8),doc.space(p),Placed.unmated(placing.moves(doc,placing.axes_at((-1.6,0,-4),(.9284766908852593,0,-.3713906763541037),(0,1,0)))))
    return sub(doc,p,c)
def ellknife(cx,a,b_,phi,psi,zf=lambda x:0,up=0):
    """touches the ellipse x=cx+a cos, y=b sin (z=zf(x)) at parameter phi, leaning psi."""
    def f(doc,body):
        c,s=math.cos(phi),math.sin(phi); P=(cx+a*c,b_*s,zf(cx+a*c)); T=(-a*s,b_*c,zf(cx+a*c-a*s)-zf(cx+a*c)); 
        nrm=(b_*c,a*s); q=math.hypot(*nrm); n=(nrm[0]/q,nrm[1]/q)
        # second direction: up, leaned back across the bore
        V=(-math.sin(psi)*n[0],-math.sin(psi)*n[1],math.cos(psi))
        d=doc.insert(Node.datum(doc.space(body),Placed.unmated(placing.moves(doc,placing.axes_at(P,T,V))))); return RoleRead(doc.output(d,0),"xy")
    return f
if __name__=='__main__':
    for psi in(.3,1.2,-.3):
        run(f'bottom rim under a slanted top {psi}',slant,(0,0),1,0,psi,.4)
        run(f'elliptic rim of a slanted top {psi}',slant,None,ellknife(0,1,1,.4,psi+3.14159,lambda x:1.5+.5*x),0,0,0)
        run(f'crossing bores {psi}',cross,(0,0),.6,0,psi,.4)
        run(f'slot, on an arc {psi}',slot,(1,0),.5,0,psi,.4)
        run(f'slot, at a tangent joint {psi}',slot,(1,0),.5,0,psi,math.pi/2)
        run(f'cone bore {psi}',conebore,(0,0),.75,0,psi,.4)
        run(f'tilted bore {psi}',tilted,None,ellknife(0,.8/.9284766908852593,.8,.7,psi),0,0,0)
