from r import *
def one(doc): return box(doc,0,2,0,1,1)
def cut(doc):
    a=box(doc,0,3,0,1,1);b=box(doc,2,4,-1,2,3); return doc.insert(Node.subtract(a,against(doc,a,b,slid(0,0,-1))))
def cut2(doc):
    a=box(doc,0,3,0,1,1);b=box(doc,2,4,-1,2,3)
    pb=doc.place(b,doc.space(a),Placed.unmated([MateValue(Coord.slide('z'),L(-1))])); return doc.insert(Node.subtract(a,pb))
def pocket(doc):
    a=box(doc,0,3,0,3,1);b=box(doc,1,2,1,2,1); return doc.insert(Node.subtract(a,against(doc,a,b,slid(0,0,.5))))
def inter(doc):
    a=box(doc,-1,3,0,1,1);b=box(doc,0,2,-1,2,3); return doc.insert(Node.intersect([a,against(doc,a,b,slid(0,0,-1))]))
for mk in (one,cut,pocket,inter):
    doc=Doc();n=mk(doc);ev=evaluate(doc)
    print(mk.__name__,[(ev.face_frame(n,f).axis,ev.face_frame(n,f).sense) for f in ev.all_faces(n)])
