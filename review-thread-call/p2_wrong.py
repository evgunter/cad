from lib import *
def rep(label,doc,t,ev=None,show=False):
    ev=ev or evaluate(doc); e=err(ev,t.body)
    c=checks(ev,t)
    allok=all(x.startswith("OK") for x in c)
    print(f"[{label}] body={'built' if e is None else 'NO'} {'*** ALL ASSERTIONS HOLD' if allok else ''}\n    checks:",*c,sep="\n      ")
    if e: print("    err:",e[:700])
    else:
        V,T=mesh(ev,t.body,.02); print("    vol",round(mvol(V,T),4),"bbox",V.min(0).round(4),V.max(0).round(4))
    sys.stdout.flush(); return ev
def call(label,make,**k):
    try:
        doc,b,end,rim=make()
        kw=dict(length=5*mm,fit=.05*mm,hole=False); kw.update({a:(v(doc) if callable(v) else v) for a,v in k.items()})
        t=doc.thread(b,end,rim,SCREW,**kw)
    except Exception as e:
        print(f"[{label}] RAISED {type(e).__name__}: {str(e)[:500]}",flush=True); return
    return doc,t,rep(label,doc,t)
def bar(d=6,h=12,size="M6",w="End"):
    def m():
        doc=newdoc(size); b=cyl(doc,d,h); return (doc,b,*top(doc,b,w))
    return m
def hole(d=5.05,h=5,size="M6",w="End",side=13):
    def m():
        doc=newdoc(size); b=plate(doc,d,h,side=side); return (doc,b,*top(doc,b,w))
    return m
def mixed():
    doc=newdoc(); b=cyl(doc,6,12); f,e=names(doc,b)
    return doc,b,[n for n in f if "Start" in n][0],[n for n in e if "End" in n][0]
if __name__=="__main__":
    call("bar 6, right",bar())
    call("bar from Start end",bar(w="Start"))
    call("bar thin 5",bar(5)); call("bar thin 5.9",bar(5.9)); call("bar 5.96 (ok, slimmer than D)",bar(5.96)); call("bar thick 6.5",bar(6.5)); call("bar thick 8",bar(8))
    call("bar 5.95 exactly crest",bar(5.95))
    call("whole shank, length 13 > 12 (as documented)",bar(),length=13*mm)
    call("whole shank, length = 12",bar(),length=12*mm)
    call("whole shank, length=12.3",bar(),length=12.3*mm)
    for L in (0,-1,-3,.05,.3,.99,1,11.9): call(f"bar length {L}",bar(),length=L*mm)
    for F in (0,-.05,-.5,.5,2,5): call(f"bar fit {F}",bar(),fit=F*mm)
    call("bar called as a hole",bar(),hole=True)
    call("bar called as a hole, fit -.05",bar(),hole=True,fit=-.05*mm)
    call("bar 5.05 called as a hole",bar(5.05),hole=True)
    call("hole right",hole(),hole=True,length=6*mm)
    call("hole D-P, M6",hole(5.0),hole=True,length=6*mm)
    call("hole narrow 4",hole(4),hole=True,length=6*mm); call("hole 5.9",hole(5.9),hole=True,length=6*mm); call("hole 6.0",hole(6.0),hole=True,length=6*mm); call("hole 6.5",hole(6.5),hole=True,length=6*mm)
    call("hole called as a shank",hole(),hole=False,length=6*mm); call("hole 5.97 called as shank",hole(5.97),hole=False,length=6*mm); call("hole 6 called as shank",hole(6),hole=False,length=3*mm)
    for L in (0,-.3,-1,.3,2,5): call(f"hole length {L}",hole(),hole=True,length=L*mm)
    for F in (0,-.05,-.3,-.9,.3,.9): call(f"hole fit {F}",hole(),hole=True,length=6*mm,fit=F*mm)
    call("rim of the other end",mixed)
