# the advice OneRow where no single row can make the two lengths one: M2's diameter and M16's pitch
from lib import *
def go(da,db,ea,eb,written=False):
    doc=Doc("x"); doc.apply(DocEdit.declare_var(THREADS,VarDecl.threads(ThreadTable.iso_metric_coarse())))
    doc.apply(DocEdit.declare_var(VarName("one"),VarDecl.thread_size(THREADS,da))); doc.apply(DocEdit.declare_var(VarName("two"),VarDecl.thread_size(THREADS,db)))
    a=doc.insert(Node.extrude(doc.insert(Node.profile([rectangle((0*mm,0*mm),10*mm,10*mm)])),doc.parse_formula(ea)))
    b=doc.insert(Node.extrude(doc.insert(Node.profile([rectangle((8*mm,0*mm),10*mm,8*mm)])),doc.parse_formula(eb)))
    b=doc.place(b,a); u=doc.insert(Node.union([a,b]))
    doc.set_product(doc.place(u,doc.world))
    ev=evaluate(doc); print(ea,eb,da,db,err(ev,u))
    seen=set()
    for f in run_checks(doc,ev).findings:
        s=str(f)
        if s not in seen: seen.add(s); print("   ",s[:600])
go("M6","M7","one.pitch","two.pitch")
go("M2","M16","one.diameter","two.pitch")
go("M6","M6","one.pitch","two.pitch")
