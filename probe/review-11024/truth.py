import sys
from mpmath import mp, mpf, sqrt, atan2, pi, cos, sin
mp.dps=50
def parse(fn):
    L=[l.split() for l in open(fn)]; i=0
    while i<len(L):
        yield L[i][1],L[i+1],L[i+2]; i+=3
def shape(l):
    v=list(map(mpf,l[1:]))
    return ('L',v) if l[0]=='LINE' else ('A',v)
def on_arc(A,p):
    ax,ay,bx,by,cx,cy,r,sw=A
    t0=atan2(ay-cy,ax-cx); t=atan2(p[1]-cy,p[0]-cx)
    d=(t-t0) if sw>0 else (t0-t)
    d=d-2*pi*mp.floor(d/(2*pi)); w=abs(sw)
    # signed arc length inside the span (min to ends); negative outside
    return r*min(d,w-d) if d<=w else -r*min(d-w,2*pi-d)
def on_line(L,p):
    ax,ay,bx,by=L; l=sqrt((bx-ax)**2+(by-ay)**2); t=((p[0]-ax)*(bx-ax)+(p[1]-ay)*(by-ay))/l
    return min(t,l-t)
def pts(s,t):
    if s[0]=='A' and t[0]=='L': s,t=t,s
    if s[0]=='L' and t[0]=='A':
        ax,ay,bx,by=s[1]; cx,cy,r=t[1][4:7]; l=sqrt((bx-ax)**2+(by-ay)**2); u=((bx-ax)/l,(by-ay)/l)
        tc=(cx-ax)*u[0]+(cy-ay)*u[1]; h=u[0]*(cy-ay)-u[1]*(cx-ax); q=r*r-h*h
        if q<0: return [],r-abs(h)
        w=sqrt(q); return [(ax+u[0]*x,ay+u[1]*x) for x in(tc-w,tc+w)],r-abs(h)
    c1x,c1y,r1=s[1][4:7]; c2x,c2y,r2=t[1][4:7]; dx,dy=c2x-c1x,c2y-c1y; d=sqrt(dx*dx+dy*dy)
    a=(d*d+r1*r1-r2*r2)/(2*d); q=r1*r1-a*a
    g=min(r1+r2-d,d-abs(r1-r2))
    if q<0: return [],g
    w=sqrt(q); mx,my=c1x+a*dx/d,c1y+a*dy/d
    return [(mx-dy/d*w*k,my+dx/d*w*k) for k in(1,-1)],g
def inside(s,p): return on_arc(s[1],p) if s[0]=='A' else on_line(s[1],p)
def dist(s,p):
    if s[0]=='A':
        A=s[1]
        if on_arc(A,p)>=0: return abs(sqrt((p[0]-A[4])**2+(p[1]-A[5])**2)-A[6])
        E=[(A[0],A[1]),(A[2],A[3])]
    else:
        L=s[1]
        if on_line(L,p)>=0:
            l=sqrt((L[2]-L[0])**2+(L[3]-L[1])**2); return abs((L[2]-L[0])*(p[1]-L[1])-(L[3]-L[1])*(p[0]-L[0]))/l
        E=[(L[0],L[1]),(L[2],L[3])]
    return min(sqrt((p[0]-e[0])**2+(p[1]-e[1])**2) for e in E)
def ends(s): v=s[1]; return [(v[0],v[1]),(v[2],v[3])]
import collections
fn,eps=sys.argv[1],mpf(sys.argv[2]); c=collections.Counter(); best=[]
for idx,l1,l2 in parse(fn):
    s,t=shape(l1),shape(l2); P,g=pts(s,t)
    deep=max([min(inside(s,p),inside(t,p)) for p in P] or [mpf(-1)])
    dmin=min([dist(t,e) for e in ends(s)]+[dist(s,e) for e in ends(t)])
    if deep>0: dmin=mpf(0)
    k='CROSS deep>Ke' if deep>10*eps else 'cross' if deep>0 else 'apart<=e' if dmin<=eps else 'apart in band' if dmin<10*eps else 'apart>Ke'
    c[k]+=1; best.append((deep,dmin,g,idx,l1,l2))
print(fn,dict(c))
best.sort(key=lambda x:(-x[0],x[1]))
for b in best[:int(sys.argv[3]) if len(sys.argv)>3 else 2]: print('  deep',mp.nstr(b[0],5),'dist',mp.nstr(b[1],5),'clearance',mp.nstr(b[2],5),b[3],b[4],b[5])
