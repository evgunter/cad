import sys; sys.path.insert(0,"cad/crates/pncad-py/tests")
from p2_wrong import *
from placing import axes_at, placed
def edges_at(doc,b,ev,r,z,c=(0,0),tol=1e-4):
    """round edges whose mesh boundary lies at radius r (mm), height z"""
    pk=NodePick.build(doc,ev,b,0,0.02*mm) if hasattr(NodePick,"build") else None
    raise SystemExit("unused")
def lathe(doc,pts):
    """revolve a closed polygon (r,z) about y"""
    return doc.output(doc.insert(Node.revolve(doc.insert(Node.polygon([(a*mm,b*mm) for a,b in pts])),Pose2Def.moved("y"),doc.parse_formula("turn"))),0)
def faces_edges(doc,b,tag=""):
    ev=evaluate(doc); f,e=names(doc,b,ev); return ev,f,e
def try_all(label,doc,b,want_r,hole_,L,fit=.05):
    """call with each (flat face, round edge) pair whose edge has diameter want_r*2 and lies on that face; report those that hold"""
    ev,f,e=faces_edges(doc,b)
    seen=set()
    for a in f:
        for g in e:
            d=load(doc.save())
            try: t=d.thread(b,a,g,SCREW,length=L*mm,fit=fit*mm,hole=hole_)
            except Exception as x: print(label,"RAISED",str(x)[:200]); continue
            ev2=evaluate(d); c=checks(ev2,t)
            if c[0].startswith("ERR") : continue
            dia=float(c[0].split("(")[1].split(" ")[0])
            if abs(dia-2*want_r)>1e-6: continue
            er=err(ev2,t.body)
            key=(str(er),str(c),None if er else round(mvol(*mesh(ev2,t.body,.02)),2))
            if key in seen: continue
            seen.add(key)
            c=[x if len(x)<60 else x[:22] for x in c]
            print(f"[{label}] face {a[-30:]} edge {g[-30:]} dia {dia} {'built' if not er else 'NO '+er[:250]}",c, "*** ALL HOLD" if all(x.startswith("OK") for x in c) else "")
            if not er:
                V,T=mesh(ev2,t.body,.02); print("     vol",round(mvol(V,T),3),"bbox",V.min(0).round(3),V.max(0).round(3))
            sys.stdout.flush()
which=sys.argv[1:] or ["none"] 
def on(n): return not which or n in which
if on("chamfer"):   # the ordinary bolt: a chamfered end
    doc=newdoc(); b=lathe(doc,[(0,0),(3,0),(3,11.4),(2.4,12),(0,12)])
    try_all("chamfered bolt end, rim = end's edge",doc,b,2.4,False,5)
    try_all("chamfered bolt end, rim = shank's big edge",doc,b,3,False,5)
if on("cone"):
    doc=newdoc(); b=lathe(doc,[(0,0),(2.2,0),(3,12),(0,12)]); try_all("cone narrowing away",doc,b,3,False,5)
    doc=newdoc(); b=lathe(doc,[(0,0),(4,0),(3,12),(0,12)]); try_all("cone widening away",doc,b,3,False,5)
if on("neck"):
    doc=newdoc(); b=lathe(doc,[(0,0),(3,0),(3,4),(2,4),(2,11),(3,11),(3,12),(0,12)]); try_all("necked bar, 1 mm of land",doc,b,3,False,10)
    doc=newdoc(); b=lathe(doc,[(0,0),(3.5,0),(3.5,9),(3,9),(3,12),(0,12)]); try_all("shoulder of 7 inside the length",doc,b,3,False,5)
    doc=newdoc(); b=lathe(doc,[(0,0),(5,0),(5,9),(3,9),(3,12),(0,12)]); try_all("head of 10 inside the length",doc,b,3,False,5)
    doc=newdoc(); b=lathe(doc,[(0,0),(5,0),(5,9),(3,9),(3,12),(0,12)]); try_all("fully threaded to the head (3 = length)",doc,b,3,False,3)
    doc=newdoc(); b=lathe(doc,[(0,0),(5,0),(5,9),(3,9),(3,12),(0,12)]); try_all("to just short of the head",doc,b,3,False,2.9)
if on("holes"):
    R=5.05/2
    doc=newdoc(); b=lathe(doc,[(0,0),(8,0),(8,12),(R,12),(R,4),(0,4)]); try_all("blind hole 8 deep, tap 5",doc,b,R,True,5)
    doc=newdoc(); b=lathe(doc,[(0,0),(8,0),(8,12),(R,12),(R,4),(0,4)]); try_all("blind hole 8 deep, tap 10",doc,b,R,True,10)
    doc=newdoc(); b=lathe(doc,[(0,0),(8,0),(8,12),(R,12),(R,11),(4,11),(4,2),(0,2)]); try_all("hole widened to 8 below 1 mm of land",doc,b,R,True,8)
if on("placed"):
    doc=newdoc(); b=cyl(doc,"screw.diameter",12); p=placed(doc,b,axes_at((.01,.02,.03),(1,2,.3),(-.4,1,2)))
    c=doc.output(p,0); ev=evaluate(doc); end,rim=top(doc,c,ev=ev)
    t=doc.thread(c,end,rim,SCREW,length=5*mm,fit=.05*mm,hole=False); ev=rep("tilted and placed bar",doc,t)
    print("vol upright",round(mvol(*mesh(ev,t.body,.005)),4))
if on("two"):
    doc=newdoc(); b=cyl(doc,"screw.diameter",12); ev=evaluate(doc); a=top(doc,b,"End",ev); z=top(doc,b,"Start",ev)
    t=doc.thread(b,*a,SCREW,length=4*mm,fit=.05*mm,hole=False)
    ev=evaluate(doc); f,e=names(doc,t.body,ev); print(a[0] in f, a[1] in e, z[0] in f, z[1] in e)
    fe=ev.all_faces(t.body); ee=ev.all_edges(t.body)
    print("first thread's ends persist as names:", a[0] in fe,a[1] in ee,z[0] in fe,z[1] in ee)
    u=doc.thread(t.body,*z,SCREW,length=4*mm,fit=.05*mm,hole=False); rep("second thread at the other end",doc,u); print(checks(evaluate(doc),t))
    resize(doc,"M8"); rep("both as M8",doc,u); print(checks(evaluate(doc),t))
    # again over the first
    doc=newdoc(); b=cyl(doc,"screw.diameter",12); a=top(doc,b); t=doc.thread(b,*a,SCREW,length=4*mm,fit=.05*mm,hole=False); u=doc.thread(t.body,*a,SCREW,length=4*mm,fit=.05*mm,hole=False); rep("the same again over it",doc,u)
if on("twoholes"):
    doc=newdoc(); r=5.05/2*mm
    b=doc.insert(Node.extrude(doc.insert(Node.profile([rectangle(ZERO,40*mm,16*mm),circle((-10*mm,0*mm),r),circle((10*mm,0*mm),r)])),5*mm))
    ev=evaluate(doc); f,e=names(doc,b,ev); end=[x for x in f if "End" in x][0]; rims=[x for x in e if "End" in x]; print(len(rims),"rims")
    t=doc.thread(b,end,rims[0],SCREW,length=6*mm,fit=.05*mm,hole=True); ev=evaluate(doc); print(err(ev,t.body),checks(ev,t), "face name kept",end in ev.all_faces(t.body))
    oth=[x for x in rims[1:]]
    for o in oth:
        d=load(doc.save()); u=d.thread(t.body,end,o,SCREW,length=6*mm,fit=.05*mm,hole=True); rep("second hole/rim "+o[-40:],d,u)
if on("split"):
    doc=newdoc(); b=cyl(doc,"screw.diameter",12); t=doc.thread(b,*top(doc,b),SCREW,length=5*mm,fit=.05*mm,hole=False)
    doc.set_product(doc.place(t.body,doc.world)); ev=evaluate(doc); v=mvol(*mesh(ev,t.body,.01))
    ws=Workspace.in_memory(); ws.create(doc,missing="refuse")
    host=Doc(); i=host.insert(Node.instantiate_part(DocRef(doc.id,content_pin(doc)),host.world)); host.set_product(i)
    he=evaluate(host,resolver=ws); print("pinned host vol",mvol(*mesh(he,i,.01)),v)
    was=content_pin(doc); resize(doc,"M8"); ws.resave(doc,replaces=was,missing="refuse")
    he=evaluate(host,resolver=ws); print("pin unmoved",mvol(*mesh(he,i,.01)))
    host.apply(DocEdit.update_reference(i,content_pin(doc))); he=evaluate(host,resolver=ws); print("pin moved to M8",mvol(*mesh(he,i,.01)),mvol(*mesh(evaluate(doc),t.body,.01)))
    resize(doc,"M6")
    try:
        cut=[n for n in doc.order() if doc.node_kind(n) not in ("space",) and n not in (doc.world,)]
        o=split(doc,cut,random_document_id()); print("split:",[x for x in dir(o) if x[0]!="_"])
        part=o.part; print("part vars",[x.name for x in part.params],list(part.definitions)); pe=evaluate(part); print("part nodes",len(part.order())); 
        for n in part.order():
            if part.node_kind(n)=="subtract": print("   sub",err(pe,n), None if err(pe,n) else round(mvol(*mesh(pe,n,.01)),4))
            if part.node_kind(n)=="assertion": print("   assertion",checks(pe,[n]))
        ps=part; ps.apply(DocEdit.define_var(SCREW,VarDecl.thread_size(THREADS,"M8"))); pe=evaluate(ps); print("M8 in the part",[checks(pe,[n]) for n in ps.order() if ps.node_kind(n)=="assertion"])
    except Exception as x: print("split RAISED",type(x).__name__,str(x)[:600])
