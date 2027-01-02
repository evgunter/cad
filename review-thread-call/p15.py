from p2_wrong import *
doc=newdoc(); b=cyl(doc,"screw.diameter",12); t=doc.thread(b,*top(doc,b),SCREW,length=13*mm,fit=.05*mm,hole=False); ev=evaluate(doc)
try: ev.value(t.checks[4]).assertion()
except EvaluationError as e: print("whole shank, check 5:",str(e))
doc.set_product(doc.place(t.body,doc.world)); ev=evaluate(doc); print([str(f)[:400] for f in run_checks(doc,ev).findings])
