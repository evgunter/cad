# gap2.py <pairs log>: beside each vertex a refused pair of plane faces shares: the faces' corner angles, the shortest
# edge and nearest other edge at the vertex, the angle between the planes, and the least gap at a distance r from it
import sys,re,numpy as np
from gap import parse
nums=lambda s:{m[0]:np.array([float(x) for x in m[1:]]) for m in re.findall(r'(\w+): (?:Point3|Vec3) \{ x: ([-\d.e+]+), y: ([-\d.e+]+), z: ([-\d.e+]+)',s)}
def arc(a,b,c):
    n=nums(c); o=next(n[k] for k in ('origin','centre','center') if k in n); fr=[n[k] for k in ('axis','u_ref') if k in n]; v=np.cross(fr[0],fr[1])
    r=[float(x) for x in re.findall(r'(?:radius|major|minor|semi_u|semi_v|rx|ry|a|b): (?:Size\()?([-\d.e+]+)',c)]; r=(r*2)[:2]
    th=lambda p:np.arctan2(np.dot(p-o,v)/r[1],np.dot(p-o,fr[1])/r[0]); t0,t1=th(a),th(b); d=(t1-t0+np.pi)%(2*np.pi)-np.pi
    if abs(d)<1e-12: d=2*np.pi
    s=np.concatenate([[0],np.geomspace(1e-9,.5,120),1-np.geomspace(1e-9,.5,120)[::-1][1:],[1]])
    P=[o+r[0]*np.cos(t0+d*x)*fr[1]+r[1]*np.sin(t0+d*x)*v for x in s]; P[0],P[-1]=a,b
    return P
def segs(f):
    L=[];i=0
    for _,n in f['loops']:
        for j in range(n):
            a,b=f['v'][i+j][1],f['v'][i+(j+1)%n][1]; c=f['c'][i+j][1]
            Q=[a,b] if 'Line' in c[:12] else arc(a,b,c)
            L+=list(zip(Q[:-1],Q[1:]))
        i+=n
    return np.array(L)
def frame(f):
    n=nums(f['s']); w,u=n['axis'],n['u_ref']; return n['origin'],u,np.cross(w,u),w
class F:
    def __init__(s,f,v):
        s.o,s.u,s.v,s.w=frame(f); S=segs(f)-v; s.off=np.dot(s.o-v,s.w); s.S=S; s.a=np.stack([S[:,0]@s.u,S[:,0]@s.v],1); s.b=np.stack([S[:,1]@s.u,S[:,1]@s.v],1)
    def inside(s,q):
        a,b=s.a,s.b; c=np.zeros(len(q),bool)
        for (x0,y0),(x1,y1) in zip(a,b):
            if y0==y1: continue
            t=(q[:,1]-y0)/(y1-y0); hit=((y0>q[:,1])!=(y1>q[:,1]))&(q[:,0]<x0+t*(x1-x0)); c^=hit
        return c
    def edge2(s,q):
        d=np.full(len(q),np.inf)
        for a,b in zip(s.a,s.b):
            e=b-a; l=e@e
            t=np.clip(((q-a)@e)/l,0,1) if l>0 else np.zeros(len(q)); d=np.minimum(d,np.linalg.norm(q-(a+t[:,None]*e),axis=1))
        return d
    def dist(s,P):
        q=np.stack([P@s.u,P@s.v],1); h=P@s.w-s.off; return np.where(s.inside(q),abs(h),np.hypot(h,s.edge2(q)))
    def ring(s,r,n=2880):
        t=np.linspace(0,2*np.pi,n,endpoint=False)+1e-4; q=r*np.stack([np.cos(t),np.sin(t)],1)
        cr=[]
        for a,b in zip(s.a,s.b): # where the boundary leaves the ball
            e=b-a;A=e@e;B=2*a@e;C=a@a-r*r;D=B*B-4*A*C
            if A>0 and D>=0:
                for x in ((-B-D**.5)/(2*A),(-B+D**.5)/(2*A)):
                    if 0<=x<=1: cr.append(a+x*e)
        q=q[s.inside(q)]; q=np.concatenate([q]+[np.array(cr)]) if cr else q
        return q@np.stack([s.u,s.v])+0*s.w
def corner(f,k):
    i=0
    for _,n in f['loops']:
        for j in range(n):
            if f['v'][i+j][0]==k:
                L=segs({'loops':[(True,n)],'v':f['v'][i:i+n],'c':f['c'][i:i+n]}); p=f['v'][i+j][1]
                q=[f['v'][i+(j+1)%n][1],f['v'][i+(j-1)%n][1]]
                oth=[f['v'][i+m][1] for m in range(n) if m!=j]
                d=[np.linalg.norm(x-p) for x in q]; e=[(x-p)/y for x,y in zip(q,d)]
                return np.degrees(np.arccos(np.clip(e[0]@e[1],-1,1))),d,min(np.linalg.norm(x-p) for x in oth)
        i+=n
if __name__=='__main__':
    for c in parse(sys.argv[1]):
        f,g=c['f']; print('\n'+c['t'].split('::')[-1][:44],c['body'][:6],c['pair'].replace('FaceKey',''),re.search(r'(shared: \w+\(\w+\(\w+\)\)|stop: \w+)',c['ref'])[0])
        W=dict(g['v']); sh=sorted({k for k,_ in f['v']}&set(W)); wf,wg=frame(f)[3],frame(g)[3]
        print('  planes at %.3g deg'%np.degrees(np.arctan2(np.linalg.norm(np.cross(wf,wg)),abs(wf@wg))))
        if not sh:
            A,B=F(f,np.zeros(3)),F(g,np.zeros(3)); P=np.concatenate([p for p in [np.array([a+(b-a)*t for a,b in A.S for t in np.linspace(0,1,2001)])]]); Q=np.array([a+(b-a)*t for a,b in B.S for t in np.linspace(0,1,2001)])
            print('  share no vertex; least gap from their boundaries %.3g m'%min(B.dist(P).min(),A.dist(Q).min())); continue
        for k in sh:
            v=W[k]; A,B=F(f,v),F(g,v)
            print('  at',k,'corners',*['%.4g deg, edges %.3g and %.3g, nearest other vertex %.3g'%(x[0],*x[1],x[2]) for x in (corner(f,k),corner(g,k))],sep=' | ')
            o=[]
            for r in (1.6e-8,1e-7,1e-6,1e-5,1e-4,1e-3,1e-2,1e-1):
                P,Q=A.ring(r),B.ring(r); m=[x.min() for x in (B.dist(P) if len(P) else np.array([np.inf]),A.dist(Q) if len(Q) else np.array([np.inf]))]; o.append('%.0e: %.2e'%(r,min(m)))
            print('     gap at r  ',', '.join(o))
