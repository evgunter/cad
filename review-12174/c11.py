import math
V=[(0,0),(0.7622670637585798,0),(1.4229693504648984,0.669022734849853),(2.3036672674723584,1.2186630116721813),(2.367880582587864,1.6057561900143773),(0,0.8857682972985685)]
A=[None,(0.8208585486617439,-1.219687424613743),(0.8867931997786155,-1.2505823512838248),(0.8691673004430244,0.4553714042984096),(4.253711125578421,-0.5903626073294127)]
t=.12
def cen(a,b,r,th):
    dx,dy=b[0]-a[0],b[1]-a[1];l=math.hypot(dx,dy);h=l/2/math.tan(th/2)
    print("radius check",l/2/abs(math.sin(th/2))-r); return ((a[0]+b[0])/2-dy/l*h,(a[1]+b[1])/2+dx/l*h)
C=[None]+[cen(V[i],V[i+1],*A[i]) for i in (1,2,3,4)]
R=[None]+[A[i][0]-math.copysign(t,A[i][1]) for i in (1,2,3,4)]
def xx(i,j):
    c,e,r,q=C[i],C[j],R[i],R[j];d=math.dist(c,e)
    if not abs(r-q)<d<r+q:return []
    x=(d*d+r*r-q*q)/2/d;h=math.sqrt(r*r-x*x);u=((e[0]-c[0])/d,(e[1]-c[1])/d)
    return [(c[0]+u[0]*x-s*u[1]*h,c[1]+u[1]*x+s*u[0]*h) for s in(1,-1)]
def tan(i,p):
    s=math.copysign(1,A[i][1]);v=((p[0]-C[i][0]),(p[1]-C[i][1]));n=math.hypot(*v);return (-s*v[1]/n,s*v[0]/n)
def corner(i,j):
    cr=lambda p:(lambda a,b:a[0]*b[1]-a[1]*b[0])(tan(i,p),tan(j,p));w=cr(V[j]);return [p for p in xx(i,j) if cr(p)*w>0]
print("corners 1|2,2|3,3|4",corner(1,2),corner(2,3),corner(3,4)); print("arc2 x arc4",xx(2,4))
ang=lambda i,p:math.atan2(p[1]-C[i][1],p[0]-C[i][0])
for i,(a,b) in {2:(corner(1,2)[0],corner(2,3)[0]),4:(corner(3,4)[0],(0,C[4][1]+math.copysign(math.sqrt(R[4]**2-C[4][0]**2),V[5][1]-C[4][1])))}.items(): print("arc",i,"spans",ang(i,a),ang(i,b),"crossings at",[ang(i,p) for p in xx(2,4)])
