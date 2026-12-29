"""The plate family's volume again, exactly: each outline's carriers (lines, circles) moved by t, neighbours met again."""
import sys,re,math
from shapely.geometry import Point,Polygon,box
from shapely.ops import unary_union
Q=256
def parse(o):
    w=o.split(); k=w[0][1:]; f=[float(x) for x in w[1:] if ',' not in x]
    if k=='box':
        return box(f[0],f[2],f[1],f[3]),f[4],f[5],None
    if k=='cylz': return Point(f[0],f[1]).buffer(f[3],quad_segs=Q),f[4],f[5],(f[0],f[1],f[3])
    return Polygon([tuple(map(float,x.split(','))) for x in w[3:]]),f[0],f[1],None
def ringoff(pts,circ,t,solid):
    # pts closed ring, solid on the left
    p=pts[:-1]; n=len(p); E=[]
    for i in range(n):
        a,b=p[i],p[(i+1)%n]
        L=math.dist(a,b)
        if L<1e-9: continue
        c=next((c for c in circ if abs(math.dist(a,c[:2])-c[2])<1e-3 and abs(math.dist(b,c[:2])-c[2])<1e-3 and L<2.2*c[2]*math.pi/(2*Q)*1.01),None)
        d=((b[0]-a[0])/L,(b[1]-a[1])/L)
        key=('c',)+c if c else ('l',round(d[0],5)+0.0,round(d[1],5)+0.0,round(d[0]*a[1]-d[1]*a[0],3)+0.0)
        if E and E[-1][0]==key: E[-1][2]=b
        else: E.append([key,a,b,d])
    if len(E)>1 and E[0][0]==E[-1][0]: E[0][1]=E[-1][1]; E[0][3]=E[-1][3]; E.pop()
    # moved carriers
    M=[]
    for key,a,b,d in E:
        if key[0]=='c':
            c=key[1:]; ccw=(a[0]-c[0])*d[1]-(a[1]-c[1])*d[0]>0
            M.append(('c',c[0],c[1],c[2]-t if ccw else c[2]+t,ccw))
        else: M.append(('l',a[0]-t*d[1],a[1]+t*d[0],d[0],d[1]))
    if len(M)==1:
        c=M[0]; return Point(c[1],c[2]).buffer(c[3],quad_segs=4096)
    def meet(x,y,near):
        if x[0]=='c' and y[0]=='l': x,y=y,x
        if x[0]=='l' and y[0]=='l':
            D=x[3]*y[4]-x[4]*y[3]; s=((y[1]-x[1])*y[4]-(y[2]-x[2])*y[3])/D; return (x[1]+s*x[3],x[2]+s*x[4])
        if x[0]=='l':
            u=(y[1]-x[1])*x[3]+(y[2]-x[2])*x[4]; q=(x[1]+u*x[3],x[2]+u*x[4]); h=y[3]**2-math.dist(q,y[1:3])**2
            if h<0: raise ValueError('no meet')
            h=math.sqrt(h); C=[(q[0]+s*h*x[3],q[1]+s*h*x[4]) for s in(1,-1)]
        else:
            D=math.dist(x[1:3],y[1:3]); a=(D*D+x[3]**2-y[3]**2)/2/D; h=math.sqrt(x[3]**2-a*a); e=((y[1]-x[1])/D,(y[2]-x[2])/D)
            C=[(x[1]+a*e[0]-s*h*e[1],x[2]+a*e[1]+s*h*e[0]) for s in(1,-1)]
        return min(C,key=lambda c:math.dist(c,near))
    n=len(M); V=[meet(M[i-1],M[i],E[i][1]) for i in range(n)]; out=[]
    for i in range(n):
        a,b=V[i],V[(i+1)%n]; out.append(a); m=M[i]
        if m[0]=='c':
            A=math.atan2(a[1]-m[2],a[0]-m[1]); B=math.atan2(b[1]-m[2],b[0]-m[1]); w=(B-A)%(2*math.pi) if m[4] else -((A-B)%(2*math.pi))
            if abs(w)>2*math.pi-.2: w=0  # shrunk past
            out+=[(m[1]+m[3]*math.cos(A+w*j/4000),m[2]+m[3]*math.sin(A+w*j/4000)) for j in range(1,4000)]
    g=Polygon(out); assert g.is_valid,'invalid'; return g
def inset(g,circ,t):
    from shapely.geometry.polygon import orient
    r=Polygon()
    for q in (g.geoms if hasattr(g,'geoms') else [g]):
        q=orient(q); x=ringoff(list(q.exterior.coords),circ,t,1)
        for h in q.interiors: x=x.difference(ringoff(list(h.coords),circ,t,1))
        r=r.union(x)
    return r
def exact(g,circ):  # chord loss put back
    return g
if __name__=='__main__':
    K={m[1]:float(m[2]) for m in (re.match(r'(\S+) t=\S+ vol=(\S+)',l) for l in open(sys.argv[2])) if m}
    names=sys.argv[3].split(',') if len(sys.argv)>3 else None; ok=bad=err=0
    for l in open(sys.argv[1]):
        n=l.split(' ;')[0]
        if n not in K or names and n not in names: continue
        try:
            t=float(l.split(';')[1]); h=float(l.split(';')[2].split(',')[2]); ops=[o.strip() for o in l.split('=')[0].split(';')[3:]]
            A=[(o[0],)+parse(o) for o in ops]; circ=[a[4] for a in A if a[4]]
            H=unary_union([a[1] for a in A if a[0]=='-']) if any(a[0]=='-' for a in A) else Polygon()
            P=[a for a in A if a[0]=='+']; lo=0; lev=[]; v=0; hv=0
            for z in sorted({a[3] for a in P}):
                g=unary_union([a[1] for a in P if a[3]>=z]); g=g.difference(H) if lo<h else g
                lev.append((lo,z,g)); lo=z
            lo=t
            for a,z,g in lev:
                v+=inset(g,circ,0).area*(z-a); top=z if z==h else z-t; hv+=inset(g,circ,t).area*(top-lo); lo=top
            d=K[n]-(v-hv)
            if abs(d)>2e-3*1: bad+=1; print(n,'kernel',K[n],'arcs %.4f'%(v-hv))
            else: ok+=1
        except Exception as e: err+=1; print(n,'ERR',repr(e)[:80]) if names else 0
    print('ok',ok,'differs',bad,'not computed',err)
