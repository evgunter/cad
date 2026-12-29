import math
from decimal import Decimal as D,getcontext
getcontext().prec=50
V=[(4.344108521415021,-0.6061307776918328),(4.4676736396218555,0.39858664290205936),(3.664601933756714,0.2727511492686294),(3.7123888862802668,-0.4711700614391895)]
T=[0.7754541114113954,2.9217625924324593,0.037691201176603274,2.554547705523586]
f=[((3.175826870295684,0.047507313675591634),1.3387026446633228),((4.073081377870494,0.2913554718382237),0.4089028944404483),((23.423423347515552,1.1684947723068677),19.77911475013552),((4.048644843864777,-0.4431808452513043),0.33741882762212255)]
t=D(0.019694101087559295)
def arc(i,bump=0):
    a,b=[tuple(map(D,V[j%4])) for j in(i,i+1)]; q=math.tan(T[i]/4)
    for _ in range(bump): q=math.nextafter(q,1)
    q=D(q); dx,dy=b[0]-a[0],b[1]-a[1]; l=(dx*dx+dy*dy).sqrt(); k=(1-q*q)/(4*q)
    return ((a[0]+b[0])/2-dy*k,(a[1]+b[1])/2+dx*k),l*(1+q*q)/(4*q)
def corner(A,B,o):
    (c,r),(e,q)=A,B; r-=t;q-=t; ux,uy=e[0]-c[0],e[1]-c[1];d=(ux*ux+uy*uy).sqrt();x=(d*d+r*r-q*q)/2/d;h=(r*r-x*x).sqrt()
    P=[(c[0]+(ux*x-s*uy*h)/d,c[1]+(uy*x+s*ux*h)/d) for s in(1,-1)]
    return min(P,key=lambda p:(p[0]-D(o[0]))**2+(p[1]-D(o[1]))**2)
dd=lambda p,q:float(((p[0]-q[0])**2+(p[1]-q[1])**2).sqrt())
for i in range(4):
    j=(i-1)%4; o=V[i]; ex=corner(arc(j),arc(i),o); mine=corner(((D(f[j][0][0]),D(f[j][0][1])),D(f[j][1])),((D(f[i][0][0]),D(f[i][0][1])),D(f[i][1])),o)
    print("corner",i,"probe's rounded circles vs exact drawn ones",dd(ex,mine),"one ulp of the bulge moves it",dd(ex,corner(arc(j,1),arc(i),o)))
