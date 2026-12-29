"""re-read: cuts by three and more parts at rest, flush, as one Assemble; against one at a time and the union first"""
from p4 import *
def go(name,parts,tgt,zt,ht,order=None):
    r={}
    for how in ("tool","turns","united"):
        doc=Doc("c"); T=ext(doc,tgt,ht); sp=doc.space(T)
        ps=[placed(doc,ext(doc,l,h),slid(x,y,z+zt),sp) for l,h,(x,y,z) in parts]
        if order: ps=[ps[i] for i in order]
        ops=[doc.output(p) for p in ps]
        try:
            tool=ops if how=="turns" else doc.output(doc.insert(Node.assemble(ops) if how=="tool" else Node.union(ops)))
            n=doc.insert(Node.subtract(T,tool)); ev=evaluate(doc); r[how]="%.6f"%vol(ev,n)
        except BaseException as e: r[how]=type(e).__name__[:5]+" "+str(e)[:int(os.environ.get("W","130"))].replace("\n"," ")
    v=set(x for x in r.values() if x[0].isdigit())
    print(name,zt,order or "",r,"<<<<DIFFER" if len(v)>1 else "",flush=True)
big=S(-3,-3,8,7); R=rr(0,0,4,3,.25); sl=lambda a,b:slot(a,0,b,.5)
if __name__=="__main__":
    T3=[(R,1,(0,0,0)),(R,.5,(0,0,1)),(R,.7,(0,0,1.5))]
    TW=[(sq,1,(0,0,0)),(C(1,1.5,.5),.5,(0,0,1)),(C(3.5,1.5,.5),.5,(0,0,1))]
    TA=[(sq,1,(0,0,0)),(rr(0,0,2,3,.25),.5,(0,0,1)),(rr(2,0,4,3,.25),.5,(0,0,1))]     # the uppers touch side to side too
    TB=[(sq,1,(0,0,0)),(rr(0,0,2.5,3,.25),.5,(0,0,1)),(rr(2,0,4,3,.25),.5,(0,0,1))]   # the uppers overlap
    BR=[(R,1,(0,0,0)),(R,1,(0,0,2)),(rr(0,0,2,3,.25),1,(0,0,1))]
    OV=[(R,1,(0,0,0)),(R,.5,(0,0,1)),(C(1,1,.3),2,(0,0,-.2))]                       # a rod through both
    SD=[(S(0,0,2,1),1,(0,0,0)),(loop([(2,0),(4,0),(4,1),(2,1)]),1,(0,0,0)),(sl(.6,3),.5,(0,.5,1))]
    for n,p in (("three like",T3),("two posts",TW),("two uppers side by side",TA),("two uppers overlapping",TB),("a bridge",BR),("a rod through both",OV),("a slot over two bars",SD)):
        for zt,ht in ((-.5,1.2),(.3,4),(-1.2,.25)):
            go(n,p,big,zt,ht)
        go(n,p,big,-.5,1.2,(2,0,1))
