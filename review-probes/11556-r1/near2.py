from near import *
def sc(g,dz=0,over=.3):
    def b(doc):
        u=ext(doc,1.5+over,loop([(-2,0),(0,0,T),(RR,RR),(RR,1),(-2,1)]))
        n,f=lower(doc,g,True)
        return [(n,f),(u,fmul(slid(0,over,dz),UP))]
    return b
for g in [1.4e-3,5e-4,2e-4]:
  for over in (.3,-.2):
    for dz in (0,-.5*EPS):
        for t in (0,1):
            s,x,n=check(sc(g,dz,over),t); print('gap %8.1e dz %8.1e over %.1f t%d'%(g,dz,over,t),s,n,len(x),'mid-gap of the two rounds = %.2g eps'%((g*g/4/RR+dz)/EPS),flush=True)
            for l in sorted({l.split('look: ')[-1][:260] for l in (check.full or x)})[:7]: print('     ',l)
