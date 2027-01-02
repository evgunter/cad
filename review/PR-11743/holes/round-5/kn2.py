"""the same file, its printed loop run a hair faster over its first quarter, so that the middle of its parameter, and with it
the knots of the curve import fits, stand SHIFT metres along: kn2.py SRC EDGE OFF0 TAG OFFSETS...  (OFF0: the knot's signed offset in the file as it is)"""
from rot import *
def write(src,dst,e,shift,pre={}):
    f=F(src); a=args(f.r[e]); ci=f.curve3(ref(a[3])); key=(src,e)
    if key not in pre:
        c=f.spline(ci); lo,hi=dom(c); m=lo+.25*(hi-lo); m=c[1][np.argmin(abs(c[1]-m))]; q=insert(c,m,c[0]-int((c[1]==m).sum())); pre[key]=(c,q,m,np.linalg.norm(cev(c,(lo+hi)/2)[1][0]))
    c,(p,U,P,w),m,v=pre[key]; lo,hi=dom(c)
    # the first part's width by 1+k: the middle falls (m-lo)k/2 earlier
    k=-2*(shift/v)/(m-lo); U=np.where(U<=m,m-(m-U)*(1+k),U)
    new=max(f.r)+1; ids=[]
    g=lambda x:repr(float(x)).replace('e','E') if '.' in repr(float(x)) else repr(float(x)).replace('e','.E')
    for x in P: f.r[new]="CARTESIAN_POINT('', (%s))"%", ".join(map(g,x)); ids.append(new); new+=1
    u,mu=np.unique(U,return_counts=True)
    f.r[ci]="( BOUNDED_CURVE() B_SPLINE_CURVE(%d, (%s), .UNSPECIFIED., .F., .F.) B_SPLINE_CURVE_WITH_KNOTS((%s), (%s), .UNSPECIFIED.) CURVE() GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE((%s)) REPRESENTATION_ITEM('') )"%(p,", ".join("#%d"%i for i in ids),", ".join(map(str,mu)),", ".join(map(g,u)),", ".join(map(g,w)))
    dump(dst,f.h,f.r,f.f)
if __name__=="__main__":
    src,e,o,tag=sys.argv[1],int(sys.argv[2]),float(sys.argv[3]),sys.argv[4]
    for x in map(float,sys.argv[5:]): write(src,f"kn/{tag}{x:+g}.step",e,x-o)
