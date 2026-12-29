from lib import *
from p1shapes import *
import json
def vol(ev,n):
    b=ev.value(n).body()
    return b.mass_properties(Settle.resolution(1e-6*m).within(4096.0)).met().volume
def shot(op,a,b,at,tgt,zt,ht,one=False):
    doc=Doc("c")
    T=ext(doc,tgt,ht); A=ext(doc,a,1); B=ext(doc,b,.5)
    sp=doc.space(T)
    qa=placed(doc,A,slid(0,0,zt),sp); qb=placed(doc,B,slid(at[0],at[1],zt+1),sp)
    if one: tool=[doc.output(qa),doc.output(qb)]
    else: tool=doc.output(doc.insert(Node.assemble([doc.output(qa),doc.output(qb)])))
    n=doc.insert(Node.subtract(T,tool) if op=="cut" else Node.union([doc.output(T),tool] if not one else [doc.output(T)]+tool))
    ev=evaluate(doc)
    try: return "%.6f"%vol(ev,n)
    except Exception as e: return type(e).__name__+": "+str(e)[:int(os.environ.get("W","90"))].replace("\n"," ")
if __name__=="__main__":
    big=S(-3,-3,7,6)
    for n,a,b,at in SCENES:
        for pose,zt,ht in [("seat in, through",-.5,1.0-.2),("wholly in",.5,3),("seat out above",-.7,.25),("upper only",-1.2,.25)]:
            for op in ("cut","union"):
                print(json.dumps([n,pose,op,shot(op,a,b,at,big,zt,ht)]),flush=True)
