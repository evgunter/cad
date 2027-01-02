from p2_wrong import *
for L in (10,20,30):
    t0=time.time(); doc=newdoc(); b=cyl(doc,"screw.diameter",L+6); t=doc.thread(b,*top(doc,b),SCREW,length=L*mm,fit=.05*mm,hole=False); ev=evaluate(doc); print(L,"mm M6 shank",round(time.time()-t0,1),"s",(err(ev,t.body) or "built")[:400],checks(ev,t),flush=True)
    try:
        t0=time.time(); doc.set_product(t.body if False else doc.place(t.body,doc.world)); ev=evaluate(doc); fs=run_checks(doc,ev).findings; print("   checks",round(time.time()-t0,1),"s",len(fs),[str(f)[:300] for f in fs][:3],flush=True)
    except Exception as x: print("   ",type(x).__name__,str(x)[:300])
t0=time.time(); doc=newdoc(); b=plate(doc,"screw.diameter - screw.pitch + 0.05 mm",12); t=doc.thread(b,*top(doc,b),SCREW,length=13*mm,fit=.05*mm,hole=True); ev=evaluate(doc); print("12 mm nut",round(time.time()-t0,1),(err(ev,t.body) or "built")[:300],checks(ev,t))
