from cuts import *
# one at a time, and volumes of cuts that build
import itertools
def vol(op,pn,qn,mode):
    doc=Doc(); a,b=pairs[pn]; bl,z,h=poses[qn]
    na=a(doc); nb=b(doc); nbl=doc.insert(Node.extrude(prof(doc,bl),L(h*m))); sp=doc.space(nbl)
    pa=placed(doc,na,slid(0,0,-z),sp); pb=placed(doc,nb,slid(0,0,1-z),sp)
    t=[pa,pb] if mode=='list' else doc.assemble([pa,pb])
    n=doc.insert(Node.subtract(nbl,t))
    from measuring import pinned
    try: return pinned(evaluate(doc).value(n).body()).volume
    except Exception as e: return str(e).split('refused: ')[-1][:150]
for pn,qn in [('plates alike, 4 round corners','below seat'),('plates alike, 4 round corners','through seat'),('post tangent inside edge','part beside')]:
    print(pn,qn,'one at a time in a list:',vol('cut',pn,qn,'list'))
for pn,qn in [('rounded .5 on .3','through seat'),('rounded .5 on .3','seat inside'),('disc on disc inner tangent','seat inside'),('square inscribed on disc','seat inside'),('block over hole','through seat'),('square inscribed on disc','part beside'),('disc on disc inner tangent','part beside')]:
    print(pn,qn,'asm',vol('cut',pn,qn,'asm'),'list',vol('cut',pn,qn,'list'))
