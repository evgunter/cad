# rough drawings in STEP form: unknowns are numbers in steps, departures tangent by construction, headings DIRECTED.
import numpy as np, sys
from numpy import pi
wrap=lambda a:(a+pi)%(2*pi)-pi
rot=lambda h:np.array([np.cos(h),np.sin(h)])
def arc(p,h,q):          # arc leaving p along h, ending q -> (end heading, phi, chord)
    c=q-p;L=np.hypot(*c);phi=wrap(np.arctan2(c[1],c[0])-h);return h+2*phi,phi,L
def ang(d):return np.arctan2(d[1],d[0])
# each sketch: walk(x)->(angle-type measures, length-type measures, arc phis, lens)
def slot(x):
    p1,p2,p3,l=x[:2],x[2:4],x[4:6],x[6];h=ang(p2-p1);h2,f1,_=arc(p2,h,p3);p4=p3+l*rot(h2);h3,f2,_=arc(p4,h2,p1)
    n=np.array([-np.sin(h),np.cos(h)])
    return [h,h2,h3-h],[p1[0],p1[1],np.dot(p3-p1,n),np.dot(p2-p1,rot(h))],[f1,f2],[l]
slotx=np.array([0,0,60,0,60,12,60.]);slotA=[0,pi,0]
def rrect(x):
    p=[x[0:2],x[2:4],x[4:6],x[6:8],x[8:10]];l=x[10:13]
    h=ang(p[1]-p[0]);A=[h];Lm=[p[0][0],p[0][1],np.dot(p[1]-p[0],rot(h))];F=[];cur=p[1];R=[]
    for i in range(3):
        h2,f,c=arc(cur,h,p[2+i]);A.append(h2);F.append(f);R.append((f,c));cur=p[2+i]+l[i]*rot(h2);h=h2
    he,f,c=arc(cur,h,p[0]);A.append(he-A[0]);F.append(f);R.append((f,c))
    return A,Lm+[l[0]],F,list(l),R
W,H,r=100.,60.,10.
rrx=np.array([0,0,W-2*r,0,W-r,r,W-2*r,H,-r,H-r,H-2*r,W-2*r,H-2*r]);rrA=[0,pi/2,pi,-pi/2,0]
def chain(x):
    p0,p1,p2,p3,l1,l2=x[:2],x[2:4],x[4:6],x[6:8],x[8],x[9]
    h=ang(p1-p0);h2,f1,c1=arc(p1,h,p2);q=p2+l1*rot(h2);h3,f2,c2=arc(q,h2,p3)
    return [h,2*f1,2*f2],[p0[0],p0[1],np.hypot(*(p1-p0)),l1,l2],[f1,f2],[l1,l2],[(f1,c1),(f2,c2)]
def chx():
    p0=np.zeros(2);p1=np.array([30.,0]);s1,s2=1.0,-0.8;R1,R2=20.,15.
    def ae(p,h,s,R):f=s/2;return p+2*R*np.sin(abs(f))*rot(h+f)
    p2=ae(p1,0,s1,R1);q=p2+25*rot(s1);p3=ae(q,s1,s2,R2);return np.concatenate([p0,p1,p2,p3,[25,20]])
def bend(x): # ends kept: S bend between two rails, equal unknown radii: start fixed, end fixed
    p0,p1,p2=x[:2],x[2:4],x[4:6];h2,f1,c1=arc(p0,0.,p1);h3,f2,c2=arc(p1,h2,p2)
    return [h3],[p0[0],p0[1],p2[0],p2[1]],[f1,f2],[],[(f1,c1),(f2,c2)]
SK={'slot':(slot,slotx,None),'rrect':(rrect,rrx,'r'),'chain':(chain,chx(),'r'),'sbend':(bend,np.array([0,0,30,10,60,20.]),'eq')}
EXT={'slot':72,'rrect':100,'chain':88,'sbend':63}
def curv(fc):f,c=fc;return 2*np.sin(f)/max(c,1e-300)
def measures(name,x):
    o=SK[name][0](x);A,Lm,F,ls=o[:4];K=[]
    if SK[name][2]=='r':K=[curv(k) for k in o[4]]
    if SK[name][2]=='eq':K=[curv(o[4][0])+curv(o[4][1])]
    return np.array(A,float),np.array(Lm,float),np.array(K,float)*EXT[name]**2/10,F,ls
def follow(name,x0,signs_from_drawing):
    tA,tL,tK,F,ls=measures(name,SK[name][1]);A,L,K,F0,l0=measures(name,x0)
    if signs_from_drawing and SK[name][2]=='r':tK=np.abs(tK)*np.sign(K)
    eA,eL,eK=wrap(A-tA),L-tL,K-tK
    def G(x,t):
        A,L,K,_,_=measures(name,x);return np.concatenate([wrap(A-tA-(1-t)*eA)*30,L-tL-(1-t)*eL,K-tK-(1-t)*eK])
    def J(x,t):
        n=len(x);M=np.zeros((n,n));
        for i in range(n):e=np.zeros(n);e[i]=1e-6;M[:,i]=(G(x+e,t)-G(x-e,t))/2e-6
        return M
    x=x0.copy();t=0.;h=.1;cnt=0
    while t<1:
        h=min(h,1-t);cnt+=1
        if cnt>250:return None,t
        try:
            M=J(x,t);dt=(G(x,t+1e-6)-G(x,t-1e-6))/2e-6;v=-np.linalg.solve(M,dt);y=x+v*h;ok=np.abs(v*h).max()<.03*EXT[name]
            if ok:
                y0=y.copy()
                for _ in range(4):
                    g=G(y,t+h);y=y-np.linalg.solve(J(y,t+h),g)
                ok=np.abs(G(y,t+h)).max()<1e-7 and np.abs(y-y0).max()<.01*EXT[name] and np.linalg.det(J(y,t+h))*np.linalg.det(M)>0
        except np.linalg.LinAlgError:ok=False
        if ok:x=y;t+=h;h*=1.6
        else:
            h/=2
            if h<1e-5:return None,t
    return x,1.
rng=np.random.default_rng(1)
N=int(sys.argv[1])
for name in SK:
    xs=SK[name][1]
    assert follow(name,xs,False)[0] is not None and np.abs(follow(name,xs,False)[0]-xs).max()<1e-5
    for share in(.05,.10,.20):
        res=dict(meant=0,other=0,wall=0);same=0;mend=0;wd=0;drawn_wrong=0
        for _ in range(N):
            x0=xs+rng.uniform(-1,1,len(xs))*share*EXT[name]
            y,t=follow(name,x0,True)
            sg=lambda x:tuple(np.sign(np.concatenate([measures(name,x)[3],measures(name,x)[4]])))
            bad=sg(x0)!=sg(xs)   # drawing itself turns an arc the other way or runs a line backwards
            if y is None:res['wall']+=1;wd+=bad;continue
            if np.abs(y-xs).max()<1e-4*EXT[name]:res['meant']+=1;mend+=bad
            else:
                res['other']+=1;drawn_wrong+=bad;same+=(sg(y)==sg(x0))
        print(f"{name:6} {share:.0%} {res} | of other: drawing itself has an arc/line the wrong way {drawn_wrong}, figure keeps the drawing's turns {same} | walls with wrong drawing {wd} | mended {mend}",flush=True)
