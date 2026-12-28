import math
way=lambda a,r:(r*math.cos(a),r*math.sin(a))
T=lambda k: way(math.radians(80)+math.pi/4*(2*k+5),1.0)
below=[(-1.5,-1.0),(1.5,-1.0),(1.5,1.0),(-1.5,1.0)]; above=[T(i) for i in range(4)]
mid=lambda a,b:(0.5*(a[0]+b[0]),0.5*(a[1]+b[1]))
rings=[[below[0],mid(below[0],below[1]),below[1],below[2],below[3]],[above[0],above[1],mid(above[1],above[2]),above[2],above[3]]]
def ang(i,v):
    P=[tuple((1-v)*a+v*b for a,b in zip(p,q)) for p,q in zip(*rings)]
    a,b,c=P[(i-1)%5],P[i],P[(i+1)%5]
    u=(a[0]-b[0],a[1]-b[1]); w=(c[0]-b[0],c[1]-b[1])
    return math.degrees(math.atan2(u[0]*w[1]-u[1]*w[0],u[0]*w[0]+u[1]*w[1])), math.hypot(*u), math.hypot(*w)
for i in range(5):
    print('strut',i)
    for v in (0,.3,.6,.65,.6557,.655755,.6557553708,.65576,.66,.7,.7128,.71284,.72,.9,1): print('  ',v,'angle %.7f deg, widths %.3f %.3f'%ang(i,v))
