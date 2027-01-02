from lib import *
def go(h):
    doc=newdoc(); b=plate(doc,"screw.diameter - screw.pitch + 0.05 mm",5) if h else cyl(doc,"screw.diameter",12)
    t=doc.thread(b,*top(doc,b),SCREW,length=(6 if h else 5)*mm,fit=.05*mm,hole=h)
    t0=time.time(); ev=evaluate(doc); a=time.time()-t0; resize(doc,"M8"); t0=time.time(); e2=evaluate(doc,ev) if False else evaluate(doc); return round(a,2),round(time.time()-t0,2),err(ev,t.body),err(e2,t.body),checks(ev,t)
for h in(False,True):
    for _ in range(2): print("hole" if h else "rod",*go(h))
