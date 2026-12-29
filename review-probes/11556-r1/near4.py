from near import *
# a round-bottomed puck (flat radius 1, round R=.5) on a plain square-edged plate: a stem of the plate is under it, its side x=g passes it by
def sc(g,dz=0,R=.5):
    def b(doc):
        u=rev(doc,loop([(0,0),(1,0,T),(1+R,R),(1+R,R+.3),(0,R+.3)]))
        n=ext(doc,1,loop([(-2,-2),(3,-2),(3,2),(g,2),(g,-.8),(-2,-.8)]))
        return [(n,ID),(u,fmul(turnframe((0,0,1),.6,(-1,0,1+dz)),UP))]
    return b
if __name__=='__main__':
    print('eps',EPS)
    for k in (map(float,os.environ["K"].split(",")) if "K" in os.environ else (30,3,1,.5,.1)):
      g=k*math.sqrt(EPS)
      for dz in (0,-.5*EPS):
        for t in (0,1):
            s,x,n=check(sc(g,dz),t); print('side is %8.1e off the rim, dz %8.1e t%d'%(g,dz,t),s,n,len(x),'plate edge to round = %.2g eps'%((g*g/2/.5+dz)/EPS),flush=True)
            for l in sorted({l.split('look: ')[-1][:200] for l in (check.full or x)})[:7]: print('     ',l)
    print(check.co)
