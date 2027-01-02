from lib import *
for L in (20,40,60,80):
    t0=time.time(); doc=newdoc(); b=cyl(doc,"screw.diameter",L+6); t=doc.thread(b,*top(doc,b),SCREW,length=L*mm,fit=.05*mm,hole=False); ev=evaluate(doc); print(L,round(time.time()-t0,1),err(ev,t.body) or "built",[c[:3] for c in checks(ev,t)],flush=True)
