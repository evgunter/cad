from lib import *
import sys,time
def mug(R=.025,r=.005,wall=.003,floor=.004,solid_handle=True,seam=0.):
    d=Doc(); t=time.time()
    outer=cyl(d,.04,.09); inner=cyl(d,.04-wall,.09,slid(0,0,floor))
    cup=S(d,outer,inner)
    h=ring(d,R,r,f=axes_at((.04,0,.045),(1,0,0),(0,0,1)))
    # ring united with the solid outer cylinder, then hollowed; and ring united with the hollow cup
    a=U(d,outer,h); a2=S(d,a,inner)
    b=U(d,cup,h)
    return d,dict(cup=cup,solid=a,hollowed=a2,cup_ring=b)
d,n=mug()
if __name__=="__main__":
 for k,v in n.items():
     t=time.time(); print(k,sig(d,v,vol=(k!='x')),round(time.time()-t,1),flush=True)
