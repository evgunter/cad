from lib import *
import sys
H=30*EPS
SQ=lambda: rect(0,0,4,3)
def two(la,ha,lb,hb,at):
    def b(doc):
        return [(ext(doc,ha,*la()),ID),(ext(doc,hb,*lb()),slid(*at))]
    return b
def rounded(x0,y0,x1,y1,r):
    k=math.tan(math.pi/8)
    return loop([(x0+r,y0),(x1-r,y0,k),(x1,y0+r),(x1,y1-r,k),(x1-r,y1),(x0+r,y1,k),(x0,y1-r),(x0,y0+r,k)])
S={}
R=lambda:[rounded(0,0,4,3,.5)]
for nm,dz in (('flush',0),('sunk hair',-H),('sunk 1e-3',-1e-3),('hair above',H),('5eps above',5*EPS),('0.5eps in',-.5*EPS)):
    S['rounded plates '+nm]=two(R,1,R,.5,(0,0,1+dz))
S['rounded plates shifted']=two(R,1,R,.5,(.3,.2,1))
def rot(doc):
    a=ext(doc,1,*R()); b=ext(doc,.5,*R())
    return [(a,ID),(b,turnframe((0,0,1),.3,(0.5,0,1)))]
S['rounded plates turned .3']=rot
S['post over edge']=two(lambda:[SQ()],1,lambda:[circ(4,1.5,.5)],1,(0,0,1))
S['post at corner']=two(lambda:[SQ()],1,lambda:[circ(4,3,.5)],1,(0,0,1))
S['post at rounded corner']=two(R,1,lambda:[circ(4,3,.5)],1,(0,0,1))
S['disc on disc offset']=two(lambda:[circ(0,0,1)],1,lambda:[circ(.6,0,1)],1,(0,0,1))
S['disc on disc small inner tangent']=two(lambda:[circ(0,0,1)],1,lambda:[circ(.5,0,.5)],1,(0,0,1))
S['disc beside disc tangent rims']=two(lambda:[circ(0,0,1)],1,lambda:[circ(2,0,1)],1,(0,0,1))
S['disc beside disc tangent walls']=two(lambda:[circ(0,0,1)],1,lambda:[circ(2,0,1)],1,(0,0,.5))
# pocket: part flush in pocket / cavity
def pocket(flush,rp,gap=0.1,clear=0.0):
    def b(doc):
        a=ext(doc,2,rect(-3,-3,3,3)); t=ext(doc,1,circ(0,0,1))
        t2=against(doc,a,t,slid(0,0,1)) 
        a=doc.insert(Node.subtract(a,t2))
        c=ext(doc,flush,circ(0,0,rp))
        return [(a,ID),(c,slid(0,0,1))]
    return b
S['part in pocket flush top, loose']=pocket(1,.9)
S['part in pocket flush top, tight']=pocket(1,1)
S['part in pocket flush top, oversize']=pocket(1,1.1)
S['part in pocket proud, loose']=pocket(1.5,.9)
def cavity(r,h,z):
    def b(doc):
        a=ext(doc,4,rect(-3,-3,3,3)); t=ext(doc,2,circ(0,0,1))
        a=doc.insert(Node.subtract(a,against(doc,a,t,slid(0,0,1))))
        return [(a,ID),(ext(doc,h,circ(0,0,r)),slid(0,0,z))]
    return b
S['in cavity on floor']=cavity(.8,1,1)
S['in cavity floor+ceiling']=cavity(.8,2,1)
S['in cavity filling']=cavity(1,2,1)
S['cavity, too tall']=cavity(.8,2.5,1)
S['cavity, wide']=cavity(1.2,2,1)
S['in solid below cavity (top at floor)']=cavity(.8,.5,.5)
S['in solid below cavity (top at floor) r=1']=cavity(1,.5,.5)
S['in solid above cavity']=cavity(.8,.5,3)
S['inside solid']=cavity(.3,.5,.2)
S['same disc twice']=two(lambda:[circ(0,0,1)],1,lambda:[circ(0,0,1)],1,(0,0,0))
S['disc inside disc same base']=two(lambda:[circ(0,0,1)],1,lambda:[circ(0,0,1)],.5,(0,0,0))
S['disc in hollow top flush lower part']=two(lambda:[circ(0,0,1)],1,lambda:[circ(.6,0,1)],1,(0,0,0))
if __name__=='__main__':
    pat=sys.argv[1] if len(sys.argv)>1 else ''
    for k,v in S.items():
        if pat in k: show(k,v)
