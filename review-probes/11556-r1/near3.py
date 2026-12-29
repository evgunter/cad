from near import *
SPIN=.6
def sc(g,dz=0,R=.5):
    def b(doc):
        u=rev(doc,loop([(0,0),(1,0,T),(1+R,R),(1+R,R+.3),(0,R+.3)]))   # flat bottom radius 1, round tangent to it
        a=ext(doc,2.8,loop([(g-R,-1),(3,-1),(3,0),(g,0,T),(g-R,-R)]))  # y -2.8..0 own; shift +2 => -.8..2
        t=ext(doc,1.2,rect(-2,-1,3,0)) # y -1.2..0 
        n=doc.insert(Node.union([a,against(doc,a,t,slid(0,0,2.8))]))    # own z 2.8..4.0 -> y -2.8..-4.0
        return [(n,fmul(slid(0,2,0),UP)),(u,fmul(turnframe((0,0,1),SPIN,(-1,0,dz)),UP))]
    return b
if __name__=='__main__':
  for R in (.5,):
    for g in [k*math.sqrt(EPS) for k in (5,2,1,.5,.2,.05)]:
      for dz in (0,-.5*EPS):
        for t in (0,1):
            s,x,n=check(sc(g,dz,R),t); print('rim gap %8.1e dz %8.1e t%d'%(g,dz,t),s,n,len(x),'gap of the two rounds = %.2g eps'%((g*g/4/R+dz)/EPS),flush=True)
            for l in sorted({l.split('look: ')[-1][:200] for l in (check.full or x)})[:7]: print('     ',l)
