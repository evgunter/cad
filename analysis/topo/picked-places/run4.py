from r import *
import re
section('RUN 8 angle between two edges at one corner of a wedge, by recipe')
def drawn(doc): return prism(doc,[(0,0),(2,0),(1,1),(0,1)],1)
def cut(doc):
    b=box(doc,0,2,0,1,1); w=prism(doc,[(2,0),(2.5,1.5),(0.5,1.5)],2); return doc.insert(Node.subtract(b,against(doc,b,w,slid(0,0,-0.5))))
def inter(sw):
    def f(doc):
        b=box(doc,0,2,0,1,1); w=prism(doc,[(2,0),(0,2),(-3,-1)],2); p=against(doc,b,w,slid(0,0,-0.5)); return doc.insert(Node.intersect([p,b] if sw else [b,p]))
    return f
def twocut(doc):
    b=box(doc,0,3,-1,1,1); w=prism(doc,[(3,-1),(3.5,1.5),(0.5,1.5)],2); t=box(doc,-1,4,-2,0,2)
    w=prism(doc,[(3,-1),(3.5,1.5),(0.5,1.5)],2)
    return doc.insert(Node.subtract(b,[against(doc,b,w,slid(0,0,-0.5)),against(doc,b,t,slid(0,0,-0.5))]))
for nm,mk in (('drawn',drawn),('cut',cut),('intersect',inter(0)),('intersect swapped',inter(1)),('two cuts',twocut)):
    def f():
        doc=Doc();n=mk(doc);ev=evaluate(doc); L0=[];S=[]
        for e in ev.all_edges(n):
            p=ev.edge_frame(n,e);a=p.axis;o=V(p.origin)
            if abs(a[2])<1e-9 and abs(o[2]-1)<1e-9:
                if abs(a[1])<1e-9 and abs(o[1])<1e-9: L0.append(e)
                if abs(abs(a[0])-math.sqrt(.5))<1e-6: S.append(e)
        k=doc.insert(Node.measure(MeasurePrimitive.angle((n,L0[0]),(n,S[0]))))
        pr=[(ev.face_frame(n,f).sense) for f in ev.all_faces(n)]
        print(' ',nm,'vol',round(vol(ev,ev.value(n).body()),6),'angle deg',round(math.degrees(evaluate(doc).value(k).measure().value),6),'dirs',tuple(round(x,3) for x in ev.edge_frame(n,L0[0]).axis),tuple(round(x,3) for x in ev.edge_frame(n,S[0]).axis),'plane senses all outward',all(pr))
    guard(f)
section('RUN 9 one solid, two STEP spellings of one plane: angle between floor and slant')
doc=Doc();n=drawn(doc);ev=evaluate(doc)
txt=ev.step_string(n) 
def readang(t,nm):
    r=import_step(t); d=Doc()
    print(' ',nm,[x for x in dir(r) if not x.startswith('_')][:30])
    return r
guard(lambda:readang(txt,'as exported'))
print(re.findall(r'#\d+ ?= ?(?:PLANE|ADVANCED_FACE).*',txt)[:14])
print([x for x in dir(Node) if 'import' in x.lower()],[x for x in dir(DocEdit) if 'import' in x.lower()],[x for x in dir(Doc) if 'import' in x.lower()])
section('mirror')
def mir():
    doc=Doc();n=drawn(doc);ev=evaluate(doc)
    f0=[f for f in ev.all_faces(n) if out(ev,n,f)==(-1.0,0.0,0.0)][0]
    k=doc.insert(Node.mirror(n,PoseDef.plane(n,f0)));ev=evaluate(doc)
    print([ev.face_frame(k,f).sense for f in ev.all_faces(k)])
guard(mir)
section('RUN 10 opposite-facing coplanar faces in one body: senses')
def step():
    doc=Doc();a=box(doc,0,1,0,1,1);b=box(doc,1,2,-1,0,1)
    c=box(doc,0,2,0,2,1)
    n=prism(doc,[(0,0),(1,0),(1,-1),(2,-1),(2,1),(3,1),(3,2),(-1,2),(-1,1),(0,1)],1);ev=evaluate(doc)
    print([(out(ev,n,f),ev.face_frame(n,f).sense) for f in ev.all_faces(n)])
guard(step)
