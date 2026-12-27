from decimal import Decimal as D, getcontext
import math
try:
    from mpmath import mp, mpf, findroot, sin, cos, atan2, sqrt
    mp.dps=50
except ImportError:
    raise SystemExit("no mpmath")
def case(u,v,c,e,eps,t1):
    u,v,cx,cy,ex,ey=[mpf(x) for x in (u,v,*c,*e)]
    dx,dy=ex-cx,ey-cy
    A=(dx/u)**2+(dy/v)**2;B=2*(cx*dx/u**2+cy*dy/v**2);C=(cx/u)**2+(cy/v)**2-1
    q=sqrt(B*B-4*A*C); L=sqrt(dx*dx+dy*dy)
    r=sorted([(-B-q)/(2*A),(-B+q)/(2*A)])
    print("roots at",[mp.nstr(x*L/eps,8) for x in r],"eps along; L",mp.nstr(L/eps,6))
    # deepest distance of line point to ellipse between 0 and the far root
    def dist(s):
        x,y=cx+s*dx,cy+s*dy; t=atan2(y/v,x/u)
        t=findroot(lambda t:(u*cos(t)-x)*-u*sin(t)+(v*sin(t)-y)*v*cos(t),t)
        return sqrt((u*cos(t)-x)**2+(v*sin(t)-y)**2)
    s=max(r); print("off",mp.nstr(dist(mpf(0))/eps,8),"max",mp.nstr(max(dist(s*k/200) for k in range(200))/eps,8))
case(8.903101037893085,4.114301976244786,(8.843401703128697,0.47565529417933927),(9.502065440231531,-2.1454845191214003),1e-6,0)
case(0.5224618929151434,3.3543350717571596,(-0.24050077061074313,-2.9778175227778125),(-0.2463914385013015,-2.9582059042831936),1e-9,0)
print("--- the excused place, and points along the leg to it")
u,v=mpf(8.903101037893085),mpf(4.114301976244786)
def dist(x,y):
    t=atan2(y/v,x/u); t=findroot(lambda t:(u*cos(t)-x)*-u*sin(t)+(v*sin(t)-y)*v*cos(t),t)
    return sqrt((u*cos(t)-x)**2+(v*sin(t)-y)**2)
c=(mpf(8.843401703128697),mpf(0.47565529417933927))
for q in [(mpf(8.843670217361872),mpf(0.47458674689584734)),(mpf(8.843670505495483),mpf(0.47458681930066865))]:
    print("place off the arc",mp.nstr(dist(*q)/mpf(1e-6),8),"eps; from the corner",mp.nstr(sqrt((q[0]-c[0])**2+(q[1]-c[1])**2)/mpf(1e-6),8))
