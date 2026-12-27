"""Independent volume of the meeting of two sheared posts on parallel axes: chords along the axis,
integrated over the common plane section by Gauss-Legendre strips cut at every kink."""
import numpy as np
from math import pi,acos,sqrt
A=[np.array(v,float) for v in ([-0.9062710600555619,-0.6406691159160962,0.6190278518553297],[0.6454372006784409,0.41055660038305636,0.644091684360453],[0.7396917329802926,-0.1257256722626851,-0.6610969637615256],[-0.13766813601126343,0.9258143323894756,-0.08512037243429615])];ra=1.0545702270701767
B=[np.array(v,float) for v in ([0.13766813601126343,-0.9258143323894756,0.08512037243429615],[0.6454372006784409,0.41055660038305636,0.644091684360453],[0.7396917329802926,-0.1257256722626851,-0.6610969637615256],[-0.27533627202252686,1.8516286647789513,-0.1702407448685923])];rb=1.0
C=[np.array(v,float) for v in ([0.30192408310249247,-0.2827335903898701,-0.6547196251778582],[0.9100720471731426,0.012550741790170114,0.4142600002831577],[0.14062842945887863,0.9308906539323051,-0.33714423508257507],[-0.39408087312719825,0.36903283440759693,0.8545607852554652])];rc=0.9069902228386353
D=[np.array(v,float) for v in ([0.39408087312719825,-0.36903283440759693,-0.8545607852554652],[-0.8561412886271487,-0.24188166814492607,-0.45663481308729953],[-0.10412588596349262,-0.7848011154925031,0.610937811069212],[-0.7881617462543965,0.7380656688151939,1.7091215705109304])];rd=1.0
def run(P,rp,Q,rq,N):
    # coordinates of P: point = o + r(x s + y t) + v w ; dV = r^2 |x×y·v| ds dt dw
    M=np.column_stack([P[1]*rp,P[2]*rp,P[3]]); Mq=np.linalg.inv(np.column_stack([Q[1]*rq,Q[2]*rq,Q[3]])); L=Mq@M; k=Mq@(P[0]-Q[0]); det=abs(np.linalg.det(M))
    print("  v parallel residual",abs(L[0,2])+abs(L[1,2]),"base planes parallel residual",abs(L[2,0])+abs(L[2,1]))
    out=[]
    for n in (N,2*N):
        # polar in P's unit disk: r^2=u gives equal weights; fine grid midpoint
        th=(np.arange(n)+.5)*2*pi/n; u=(np.arange(n)+.5)/n; tot=0
        for a in th:
            r=np.sqrt(u); s=r*np.cos(a); t=r*np.sin(a)
            i=(L[0,0]*s+L[0,1]*t+k[0])**2+(L[1,0]*s+L[1,1]*t+k[1])**2<1
            z=L[2,0]*s+L[2,1]*t+k[2]; c=L[2,2]  # z + c w in [0,1]
            w0=np.minimum(-z/c,(1-z)/c); w1=np.maximum(-z/c,(1-z)/c)
            tot+=(np.clip(np.minimum(w1,1)-np.maximum(w0,0),0,None)*i).sum()
        out.append(tot/n/n*pi*det)
    return out
for name,P,rp,Q,rq in (("4",A,ra,B,rb),("18",C,rc,D,rd)): print(name,[f"{v:.8f}" for v in run(P,rp,Q,rq,6000)])
# case 4 closed form: a lens of two circles in one plane times the overlap of the heights
P,Q=A,B; n=np.cross(P[1],P[2]); d=P[0]-Q[0]; w=d@n/(Q[3]@n); off=d-Q[3]*w; e=np.linalg.norm(off); r,R=ra,rb
lens=r*r*acos((e*e+r*r-R*R)/(2*e*r))+R*R*acos((e*e+R*R-r*r)/(2*e*R))-.5*sqrt((-e+r+R)*(e+r-R)*(e-r+R)*(e+r+R))
h=lambda p:sorted((p@n,)) ; a0,a1=sorted(((P[0]-Q[0])@n,(P[0]+P[3]-Q[0])@n)); b0,b1=sorted((0,Q[3]@n))
print("closed 4",lens*max(0,min(a1,b1)-max(a0,b0)))
