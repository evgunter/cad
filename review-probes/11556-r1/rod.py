from lib import *
th=math.acos(.75)
def rod(delta,phase=.5):
    def b(doc):
        c=circle_split(P((2,1.5)),1*m,2,phase*rad)
        a=ext(doc,1,rect(0,0,4,3),c)
        r=doc.insert(Node.extrude(prof(doc,circle_split(P((0,0)),.9*m,2,phase*rad)),L(5*m)))
        k=ext(doc,3,rect(-4,-4,4,4))   # cutter, top face at z=0 of the foot frame
        # rod axis tilted: in the foot frame axis=(sin,0,cos); rod's own frame: turn foot by -th about y
        f=turnframe((0,1,0),-th,(0,0,2.0))   # foot plane through rod axis at z=2, normal tilted
        n=[c for c in f.columns[2]]
        f2=turnframe((0,1,0),-th,(-3*n[0],-3*n[1],2-3*n[2]))
        cut=doc.insert(Node.subtract(r,against(doc,r,k,f2)))
        inv=turnframe((0,1,0),th,(0,0,0))  # brings foot normal to z
        # foot centre (0,0,2) -> inv*(0,0,2)
        c0=[inv.columns[2][i]*2 for i in range(3)]
        at=turnframe((0,1,0),th,(2.2+delta-c0[0],1.5-c0[1],1-c0[2]))
        return [(a,ID),(cut,at)]
    return b
if __name__=='__main__':
    for d in [0,.5*EPS,2*EPS,3*EPS,5*EPS,8*EPS,12*EPS,40*EPS,1e-3,-.5*EPS,-2*EPS,-3*EPS,-5*EPS,-8*EPS,-12*EPS,-40*EPS,-1e-3]:
        s,x,n=check(rod(d)); print('%9.2e'%d,s,n,len(x),flush=True)
        for l in sorted({l.split('look: ')[-1][:170] for l in check.full}): print('     ',l)
