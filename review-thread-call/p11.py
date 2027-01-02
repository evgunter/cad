import re,sys
from lib import *
g=open("cad/docs/GUIDE.md").read(); i=g.index("**`Doc.thread` cuts a thread from a size"); blk=re.search(r"```python\n(.*?)```",g[i:],re.S).group(1)
ns={}; exec(blk,ns); doc=ns["doc"]
for s in ("M6","M8","M6"):
    resize(doc,s); ev=evaluate(doc); print(s,[err(ev,ns[k].body) for k in("stud","nut")],checks(ev,ns["stud"]),checks(ev,ns["nut"]), "fit",doc.eval(doc.parse_formula("screw_fit")).in_unit(mm))
doc.set_product(doc.assemble([doc.place(ns["stud"].body,doc.world),doc.place(ns["nut"].body,doc.world,Placed.unmated([MateValue(Coord.slide("x"),30*mm)]))])) 
ev=evaluate(doc); 
for f in run_checks(doc,ev).findings: print("  finding",str(f)[:260])
# wrong arguments
b=ns["bar"]; e,r=ns["top"](ns["stud"].body)if False else (None,None)
d2=newdoc(); bar=cyl(d2,6,12); E,R=top(d2,bar)
def tr(l,**k):
    a=dict(body=bar,end=E,rim=R,size=SCREW,length=5*mm,fit=.05*mm,hole=False); a.update(k)
    if a.get("hole")=="omit": a.pop("hole")
    d=load(d2.save())
    try: t=d.thread(a.pop("body"),a.pop("end"),a.pop("rim"),a.pop("size"),**a); ev=evaluate(d); print(l,"ACCEPTED",(err(ev,t.body) or "built")[:250],[c[:40] for c in checks(ev,t)])
    except Exception as x: print(l,type(x).__name__,getattr(x,"variant",""),str(x)[:260])
tr("length float",length=5.0); tr("length int",length=5); tr("length angle",length=1*rad); tr("fit 6g",fit="6g"); tr("fit float",fit=.05); tr("hole omitted",hole="omit"); tr("hole=1",hole=1)
tr("size str",size="M6"); tr("size ThreadSize",size=VarDecl.thread_size(THREADS,"M6")); tr("end rubbish",end="rubbish"); tr("end is the rim",end=R); tr("rim is the end",rim=E); tr("length nan",length=float("nan")*mm); tr("fit inf",fit=float("inf")*mm); tr("unknown size",size=VarName("zzz")); tr("size is a length",size=VarName("threads")); tr("length formula of the size",length=d2.parse_formula("2*screw.diameter"))
tr("end is the side",end=[n for n in evaluate(d2).all_faces(bar) if n not in names(d2,bar)[0]][0])
