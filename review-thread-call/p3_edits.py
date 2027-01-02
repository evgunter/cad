from p2_wrong import *
def V_(ev,b): return round(mvol(*mesh(ev,b,.01)),3)
for hole_ in (False,True):
    print("=== hole" if hole_ else "=== shank")
    doc=newdoc()
    b=plate(doc,"screw.diameter - screw.pitch + 0.05 mm",5,side=20) if hole_ else cyl(doc,"screw.diameter",12)
    end,rim=top(doc,b)
    t=doc.thread(b,end,rim,SCREW,length=6*mm,fit=.05*mm,hole=hole_)
    print("vars",[v.name for v in doc.params],list(doc.definitions), "order",[(str(n),doc.node_kind(n)) for n in doc.order()])
    ev=evaluate(doc); s6=doc.save(); v6=V_(ev,t.body); n6=(ev.all_faces(t.body),ev.all_edges(t.body),ev.all_vertices(t.body))
    # a later feature
    ef=[n for n in ev.all_edges(t.body)]
    print("faces",len(n6[0]),"edges",len(n6[1]),"verts",len(n6[2]))
    for sz in ("M8","M10","M5","M6"):
        resize(doc,sz); e2=evaluate(doc); er=err(e2,t.body)
        n=(e2.all_faces(t.body),e2.all_edges(t.body),e2.all_vertices(t.body)) if not er else None
        print(sz,er and er[:200], n and [ (len(set(a)-set(x)),len(set(x)-set(a))) for a,x in zip(n6,n)], checks(e2,t))
    print("back same text", doc.save()==s6, V_(evaluate(doc),t.body)==v6)
    d2=load(s6); resize(d2,"M8"); e=evaluate(d2); print("loaded M8",err(e,t.body),checks(e,t))
    d3=load(s6); print("loaded M6 same vol",V_(evaluate(d3),t.body)==v6)
    # delete the row / rename the size / replace with written one
    d=load(s6); d.apply(DocEdit.rename_var(SCREW,VarName("bolt"))); e=evaluate(d); print("renamed",err(e,t.body),checks(e,t))
    for lab,ed in (("del size",lambda d:d.apply(DocEdit.delete_var(SCREW))),("del table",lambda d:d.apply(DocEdit.delete_var(THREADS))),
      ("size M99",lambda d:resize(d,"M99")),
      ("size written 6x.75",lambda d:d.apply(DocEdit.define_var(SCREW,VarDecl.thread_size(THREADS,diameter=6*mm,pitch=.75*mm)))),
      ("size becomes length",lambda d:d.apply(DocEdit.define_var(SCREW,FreeVar.length(6*mm)))),
      ("size->other table",lambda d:(d.apply(DocEdit.declare_var(VarName("t2"),VarDecl.threads(ThreadTable.iso_metric_coarse()))),d.apply(DocEdit.define_var(SCREW,VarDecl.thread_size(VarName("t2"),"M8"))))),
      ("fit .2",lambda d:d.apply(DocEdit.set_var_value(VarName("screw_fit"),FreeValue.length(.2*mm)))),
      ("fit 0",lambda d:d.apply(DocEdit.set_var_value(VarName("screw_fit"),FreeValue.length(0*mm)))),
      ("length 4",lambda d:d.apply(DocEdit.set_var_value(VarName("screw_length"),FreeValue.length(4*mm)))),
      ("del checks+body one by one",lambda d:[d.apply(DocEdit.delete_node(n)) for n in list(t.checks)+[t.body,t.placed]]),
      ("spin 90",lambda d:d.set_constraints(t.placed,[m if isinstance(m,Mate) else MateValue(Coord.spin(),d.parse_formula("turn/4")) for _,m in d.bundle(t.placed)])),
      ):
        d=load(s6)
        try: ed(d)
        except Exception as x: print(lab,"RAISED",type(x).__name__,str(x)[:400]); continue
        e=evaluate(d)
        try: er=err(e,t.body)
        except Exception as x: er=x
        try: print(lab,er and str(er)[:400],checks(e,t))
        except Exception as x: print(lab,er and str(er)[:300],"checks:",str(x)[:200])
    # bundle as read
    print("bundle",[repr(m)[:300] for _,m in doc.bundle(t.placed)])
