"""the vertex record of a whole loop moved G*eps along its curve, the knot already standing beside the curve's start: vx.py SRC EDGE EPS U TAG"""
from rot import *
src,e,eps,u,tag=sys.argv[1],int(sys.argv[2]),float(sys.argv[3]),float(sys.argv[4]),sys.argv[5]
for g in (0,.5,.9,.94,.96,.98,.99,.999,1.01,1.03,1.05,1.07,1.1,1.5):
    for s in (1,-1):
        f=F(src); a=args(f.r[e]); c=f.spline(f.curve3(ref(a[3]))); d=cev(c,dom(c)[0])[1][0]; d/=np.linalg.norm(d)
        i=ref(args(f.r[ref(a[1])])[1]); q=f.pt(i) if hasattr(f,'pt') else f.vert(ref(a[1]))
        f.r[i]="CARTESIAN_POINT('', (%s))"%", ".join(repr(float(x)).replace('e','E') for x in q+s*g*eps*d)
        o=f"kn/V{tag}{'+' if s>0 else '-'}{g}.step"
        if u: unc(f,u)
        dump(o,f.h,f.r,f.f)
