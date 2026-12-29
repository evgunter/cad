from lib import *
# side view extruded along y. Upper: flat bottom x in [-2,0] then a quarter round tangent to z=0 rising to the right.
# Lower: flat top x in [g,3], quarter round tangent falling to the left. A tab joins them elsewhere in y.
T=math.tan(math.pi/8); RR=.5
def upper(doc):  # y in [-1,0] side, body: extruded in -y
    a=ext(doc,1,loop([(-2,0),(0,0,T),(RR,RR),(RR,1),(-2,1)]))   # y -1..0
    return a
def lower(doc,g,withtab=True):
    a=ext(doc,2,loop([(g-RR,-1),(3,-1),(3,0),(g,0,T),(g-RR,-RR)]))   # y -2..0
    if not withtab: return a,UP
    t=ext(doc,1,rect(-2,-1,3,0))   # tab y -1..0 in own frame; shift so that y -2..-1
    n=doc.insert(Node.union([a,against(doc,a,t,slid(0,0,1))]))
    return n,UP
def scene(g,dz=0,tab=True,yl=1.5):
    def b(doc):
        # upper spans y in [-1.5,0] : over the tab for y<-1
        u=ext(doc,yl,loop([(-2,0),(0,0,T),(RR,RR),(RR,1),(-2,1)]))
        n,f=lower(doc,g,tab)
        return [(n,f),(u,fmul(slid(0,0,dz),UP))]
    return b
if __name__=='__main__':
    print('eps',EPS)
    for g in [.1,.01,1.4e-3,5e-4,2e-4,5e-5,1e-5,3e-6,0]:
        for dz in (0,-.5*EPS):
            s,x,n=check(scene(g,dz)); print('gap %8.1e dz %8.1e'%(g,dz),s,n,len(x),'mid-gap of the two rounds = %.2g eps'%((g*g/4/RR+dz)/EPS),flush=True)
            for l in sorted({l.split('look: ')[-1][:200] for l in (check.full or x)})[:5]: print('     ',l)
