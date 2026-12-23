import sys,random; D='/tmp/selection-form-A/'; sys.path.insert(0,D); import ref, numpy as np
from multiprocessing import Pool
from mpmath import mp,mpf,matrix
mp.dps=40
def V(x): return np.array([mpf(t) for t in x],dtype=object)
def setup(P,F):
    c,a,u,R,o,d,al,r=P; c,a,u,o,d=[np.array([F(t) for t in x],dtype=object if F is mpf else float) for x in (c,a,u,o,d)]; R=F(R);al=F(al);r=F(r[0])
    q=(lambda x: mp.sqrt(x)) if F is mpf else np.sqrt; n=lambda x:x/q((x*x).sum())
    a=n(a);u=n(u-a*(u*a).sum());v=np.array([a[1]*u[2]-a[2]*u[1],a[2]*u[0]-a[0]*u[2],a[0]*u[1]-a[1]*u[0]]);d=n(d); w=c-o
    k=lambda x,y:(x*y).sum(); return dict(w2=k(w,w),wu=k(w,u),wv=k(w,v),wd=k(w,d),ud=k(u,d),vd=k(v,d),R=R,ca=(mp.cos if F is mpf else np.cos)(al),sa=(mp.sin if F is mpf else np.sin)(al),r=r,q=q,F=F)
def s_at(g,phi,far):
    m=mp if g['F'] is mpf else np; c,s=m.cos(phi),m.sin(phi); R=g['R']
    h=g['wd']+R*(c*g['ud']+s*g['vd']);h1=R*(c*g['vd']-s*g['ud']); n=g['w2']+R*R+2*R*(c*g['wu']+s*g['wv']); wp=R*(c*g['wv']-s*g['wu'])
    S=n-h*h; rho=g['q'](S if g['F'] is mpf else np.maximum(S,1e-300)); r1=(wp-h*h1)/rho; t=-g['sa'] if far else g['sa']
    x=rho*g['ca']-h*t; x1=r1*g['ca']-h1*t; ac=R*R-h1*h1-r1*r1; ac=ac if g['F'] is mpf else np.maximum(ac,0)
    a2=x1*x1/(1+g['ca']**2*ac/S); return g['q'](a2+(abs(x)-g['r'])**2),rho,g['q'](a2)
def smin(P):
    f=setup(P,float); g=setup(P,mpf); best=None; N=20000; ph=np.linspace(0,2*np.pi,N,endpoint=False)
    rr=s_at(f,ph,0)[1]; base=[mpf(x) for x in ph]
    for i in [i for i in range(N) if rr[i]<=rr[i-1] and rr[i]<=rr[(i+1)%N]]:
        lo,hi=base[i]-mpf(2)*mp.pi/N,base[i]+mpf(2)*mp.pi/N
        for _ in range(110):
            m1,m2=lo+(hi-lo)/3,hi-(hi-lo)/3
            if s_at(g,m1,0)[1]<s_at(g,m2,0)[1]: hi=m2
            else: lo=m1
        base+=[lo]+[lo+sg*mpf(10)**(-mpf(e)/12) for e in range(36,170) for sg in (1,-1)]
    base=sorted(base); M=len(base); extra=[i for i in range(M)]
    yy={}
    for far in (0,1):
        y=s_at(f,np.array([float(x) for x in base]),far)[0]
        near=[i for i in range(M) if base[(i+1)%M]-base[i]<mpf(1)/5000 or base[i]-base[i-1]<mpf(1)/5000]
        for i in near:
            y[i]=float(s_at(g,base[i],far)[0])
        idx=[i for i in range(M) if y[i]<=y[i-1] and y[i]<=y[(i+1)%M]]; idx=sorted(idx,key=lambda i:y[i])[:3]
        for i in idx:
            lo,hi=(base[i-1] if i else base[0]-mpf(1)/1000),(base[i+1] if i+1<M else base[-1]+mpf(1)/1000); k=(mp.sqrt(5)-1)/2; A=hi-k*(hi-lo);B=lo+k*(hi-lo);fa,fb=s_at(g,A,far)[0],s_at(g,B,far)[0]
            for _ in range(75):
                if fa<fb: hi,B,fb=B,A,fa;A=hi-k*(hi-lo);fa=s_at(g,A,far)[0]
                else: lo,A,fa=A,B,fb;B=lo+k*(hi-lo);fb=s_at(g,B,far)[0]
            v=s_at(g,A,far)
            if best is None or v[0]<best[0]: best=v
    return best
def one(l):
    e,fam,k,B,P=ref.parse(l); c,a,u,R,o,d,z,rad=P; size=max(abs(x) for x in list(c)+list(o))+R; q=random.Random(5); s0=smin(P); m=0; h=mpf(10)**-11
    for _ in range(4):
        j=lambda x,s:mpf(x)+h*s*mpf(q.uniform(-1,1))
        Q=([j(x,size) for x in c],[j(x,1) for x in a],[j(x,1) for x in u],j(R,size),[j(x,size) for x in o],[j(x,1) for x in d],j(z,1),[j(rad[0],size)])
        m=max(m,float(abs(smin(Q)[0]-s0[0])/(h*size)))
    return m,fam,e,float(s0[0])/e,float(ref.shift(P,2))/e,float(s0[1]),float(s0[2]),P[3],size,rad[0]
if __name__=='__main__':
    L=[l for l in open(D+'w14.txt') if l.startswith('POSE')]
    import json
    W=[l for l in L if ref.parse(l)[2]==2]; random.seed(2); 
    pri=[l for l in W if l.split(' | ')[0].split()[2] in('2','4','5')]
    with Pool(3) as p: A=sorted(p.map(one,pri[:150]+[l for l in W if l.split(' | ')[0].split()[3]=='4'][:0],chunksize=5),key=lambda x:-x[0])
    A=[a for a in A if a[3]<1000]
    print('within 1000 eps, n',len(A),'amplification of the true least: top',[round(a[0],2) for a in A[:12]])
    print('m, fam, eps, true s/eps, reference s/eps, rho, lean, R, size, r')
    for a in A[:7]: print(['%.4g'%x for x in a])
    d=[(a[4]/a[3],a) for a in A if a[4]>1.01*a[3]]; print('reference above the true least on',len(d),'poses; within 100 eps:',[('%.3g'%a[3],'%.3g'%a[4]) for _,a in d if a[3]<100][:8])
