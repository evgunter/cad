exec(open("p5.py").read().split('tryd("filleted box, all')[0])
def flat(doc,node):
    ev=evaluate(doc); return [x for x in ev.all_faces(node) if ev.face_carrier_kind(node,x)==SurfaceKind.Plane and abs(normal(ev,node,x)[2])<.5]
top=[e for e in ev.all_edges(box) if abs(ev.edge_frame(box,e).axis[2])<.5 and abs(ev.edge_frame(box,e).origin[2].meters-2)<1e-9]
w=flat(doc,f); tryd("filleted verticals all planes",doc,f,w,0.0,2); tryd("one plane",doc,f,w[:1],0.0,2)
f2=doc.insert(Node.fillet(box,0.3*m,top[:1])); tryd("top edge filleted",doc,f2,flat(doc,f2),0.0,2)
c=doc.insert(Node.chamfer(box,0.3*m,vert)); tryd("chamfered",doc,c,flat(doc,c),0.0,2)
s=doc.insert(Node.shell(box,0.2*m,[cap(ev,box,1)])); tryd("shelled z=1 all",doc,s,flat(doc,s),1.0,2); tryd("shelled z=1 8deg",doc,s,flat(doc,s),1.0,8)
# hole through the wall, and a round boss on the top, and a round hole down
def cyl(doc,r,h): return doc.insert(Node.extrude(doc.insert(Node.profile(circle((0*m,0*m),r*m))),Formula.length_in(h,m)))
hole=cyl(doc,0.3,2.0)
h1=doc.insert(Node.subtract(box,against(doc,box,hole,axes_at((3,1.5,1),(0,1,0),(0,0,1))))); tryd("cross hole in the x=4 wall",doc,h1,flat(doc,h1),0.0,2)
h2=doc.insert(Node.subtract(box,against(doc,box,hole,Frame.translation((2*m,1.5*m,0.5*m))))); tryd("blind hole in top",doc,h2,flat(doc,h2),0.0,2)
h3=doc.insert(Node.subtract(box,against(doc,box,hole,Frame.translation((3.65*m,1.5*m,0.5*m))))); tryd("hole 0.05 from wall",doc,h3,flat(doc,h3),0.0,2)
tryd("hole 0.05 from wall 0.5deg",doc,h3,flat(doc,h3),0.0,.5)
b=doc.insert(Node.union([box,against(doc,box,cyl(doc,0.4,1.0),Frame.translation((2*m,1.5*m,2*m)))])); tryd("round boss",doc,b,flat(doc,b),0.0,2)
curved=[x for x in evaluate(doc).all_faces(b) if evaluate(doc).face_carrier_kind(b,x)==SurfaceKind.Cylinder]; tryd("curved wall selected",doc,b,curved,2.5,2)
# touch: two boxes sharing an edge
t=doc.insert(Node.union([box,against(doc,box,slab(doc,(4,6),(3,5),2),Frame.translation((0*m,0*m,0*m)))])); show("touching union vol",lambda:volume(doc,t)); 
try: tryd("edge-touching union",doc,t,flat(doc,t),0.0,2)
except Exception as e: print("touch",str(e)[:300])
# two disjoint solids that would run into each other
t2=doc.insert(Node.union([box,against(doc,box,slab(doc,(4.05,6),(0,3),2),Frame.translation((0*m,0*m,0*m)))])); tryd("two solids 0.05 apart, leaning out",doc,t2,flat(doc,t2),0.0,-2)
# families
print("== family")
from pncad import *
fam=Doc(); bx=block(fam)
pat=fam.linear_pattern(3,bx,fam.world,[("x",6*m)])
print(type(pat), pat)
idx=[n for n in dir(pat) if n[0]!="_"]; print(idx)
