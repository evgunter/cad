exec(open("p4.py").read().split('print("== plate')[0])
import re
K=re.compile(r"Key|\d+v\d+|\(\d+v")
def tryd(tag,doc,part,walls,z,a):
    try:
        n=draft(doc,part,walls,z,a*deg); v=volume(doc,n); print(tag,"-> ok",v)
    except Exception as e:
        t=str(e); print(tag,"->",type(e).__name__,getattr(e,"inner_kind",None),"KEY!" if K.search(t) else "",t[:700])
doc=Doc(); box=block(doc); ev=evaluate(doc)
vert=[e for e in ev.all_edges(box) if abs(ev.edge_frame(box,e).axis[2])>.5]
f=doc.insert(Node.fillet(box,0.3*m,vert)); w=[x for x in upright(doc,box)]
tryd("filleted box, all four planes",doc,f,w,0.0,2)
tryd("filleted box, one plane",doc,f,w[:1],0.0,2)
top=[e for e in ev.all_edges(box) if abs(ev.edge_frame(box,e).axis[2])<.5 and abs(ev.edge_frame(box,e).origin[2].meters-2)<1e-9]
f2=doc.insert(Node.fillet(box,0.3*m,top[:1])); tryd("top edge filleted",doc,f2,w,0.0,2)
c=doc.insert(Node.chamfer(box,0.3*m,vert)); tryd("chamfered box",doc,c,w,0.0,2)
s=doc.insert(Node.shell(box,0.2*m,[cap(ev,box,1)])); tryd("shelled box outer walls",doc,s,w,0.0,2)
tryd("shelled box all walls",doc,s,upright(doc,s),0.0,2)
tryd("shelled box all walls 8",doc,s,upright(doc,s),0.0,8)
