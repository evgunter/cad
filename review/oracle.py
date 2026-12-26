"""Judges review_probe's draws in 80-bit arithmetic: where the leg passes the host."""
import os, sys, numpy as np, collections
FULL=os.environ.get('FULL')
L=np.longdouble
PI=L('3.14159265358979323846264338327950288')
def f(x): return L(x)
def curve(s,w,starts):
    k=s[0]; q=[f(x) for x in s[1:]]
    w = w if starts else 1-w
    if k=='L':
        return q[0]+(q[2]-q[0])*w, q[1]+(q[3]-q[1])*w
    if k=='A':
        t=q[3]+q[4]*w; return q[0]+q[2]*np.cos(t), q[1]+q[2]*np.sin(t)
    t=q[5]+(q[6]-q[5])*w; x=q[2]*np.cos(t); y=q[3]*np.sin(t); c,si=np.cos(q[4]),np.sin(q[4])
    return q[0]+x*c-y*si, q[1]+x*si+y*c
def height(s,x,y):
    k=s[0]; q=[f(v) for v in s[1:]]
    if k=='L':
        dx,dy=q[2]-q[0],q[3]-q[1]; l=np.hypot(dx,dy); dx/=l; dy/=l
        a=(x-q[0])*dx+(y-q[1])*dy
        return (y-q[1])*dx-(x-q[0])*dy, (a>=0)&(a<=l)
    if k=='A':
        X,Y=x-q[0],y-q[1]; r=np.hypot(X,Y)
        a=((np.arctan2(Y,X)-q[3])*np.sign(q[4]))%(2*PI)
        return (X*X+Y*Y-q[2]**2)/(r+q[2]), a<=abs(q[4])
    c,si=np.cos(q[4]),np.sin(q[4]); X,Y=x-q[0],y-q[1]
    X,Y=X*c+Y*si,Y*c-X*si
    F=(X/q[2])**2+(Y/q[3])**2-1; g=2*np.hypot(X/q[2]**2,Y/q[3]**2)
    a=(np.arctan2(Y/q[3],X/q[2])-q[5])%(2*PI)
    return F/g, a<=(q[6]-q[5])
W=np.concatenate([[L(0)],np.exp(np.linspace(np.log(L('1e-11')),L(0),1500))])
def size(s):
    q=[abs(float(v)) for v in s[1:]]
    return max(q[:4]) if s[0]=='L' else max(q[:4] if s[0]=='E' else q[:3])
def judge(host,leg,hs,ls,v,eps):
    """[(place, depth before, depth after)], and how far the leg stays within eps"""
    x,y=curve(leg,W,ls); h,on=height(host,x,y)
    d=np.hypot(x-v[0],y-v[1])
    # beside the vertex the leg's foot can lie past the host's end: only what is on it counts
    noise=2e-18*max(size(host),size(leg),1e-3)*20
    out=[]; lastk=None; best=0.0; prev=0.0
    # deepest on the current side since the last crossing
    side=0; deep=0.0; crosses=[]; run=0
    hh=np.where(on,h,0).astype(float); dd=d.astype(float)
    # A stretch of the leg that is not beside the host parts what is before from after.
    for i in np.nonzero((np.abs(hh)>noise)|~on)[0]:
        if not on[i]:
            if i>1: side=0; deep=0.0; run+=1
            continue
        s=1 if hh[i]>0 else -1
        if side and s!=side:
            crosses.append([dd[i],deep,0.0,run]); deep=0.0
        side=s; deep=max(deep,abs(hh[i]))
        if crosses and crosses[-1][3]==run: crosses[-1][2]=deep
    far=np.nonzero(on&(np.abs(h)>eps))[0]
    stays=dd[far[0]] if len(far) else dd[-1]
    x1,y1=x[-1],y[-1]
    end=bool(on[-1]) and abs(hh[-1])<=eps
    return crosses,stays,end
if __name__=='__main__':
    tally=collections.defaultdict(collections.Counter); worst=[]
    for path in sys.argv[1:]:
        for line in open(path):
            p=line.strip().split(',')
            fam=int(p[0]); eps=float(p[1]); v=(f(p[2]),f(p[3])); hs,ls=p[4]=='1',p[5]=='1'
            host,leg=p[6:14],p[14:22]; said=p[22:]
            cr,stays,end=judge(host,leg,hs,ls,v,eps)
            big=max(size(host),size(leg),abs(float(p[2])),abs(float(p[3])),1.0)
            rnd=8*2.3e-16*big
            real=[c for c in cr if c[0]>10*eps and min(c[1],c[2])>rnd]
            tiny=[c for c in cr if c[0]>10*eps and min(c[1],c[2])<=rnd]
            what='crosses' if real else 'crosses-in-rounding' if tiny else 'end-on' if end else 'sound'
            key=(fam,host[0]+leg[0],what)
            for w in set(said):
                if w!='-': tally[key][w]+=1
            tally[key]['n']+=1
            if real and any(s.startswith('excused') for s in said):
                c=max(real,key=lambda c:min(c[1],c[2])); worst.append((min(c[1],c[2])/eps,c[0]/eps,said,line.strip()))
            if len(set(s for s in said if s!='-'))>1: tally[key]['orders/doors differ']+=1
    if FULL:
        for k in sorted(tally): print(k,dict(tally[k]))
    by=collections.defaultdict(collections.Counter)
    for (fam,kinds,what),t in tally.items(): by[(fam,what)].update(t)
    for k in sorted(by): print(k,dict(by[k]))
    worst.sort(key=lambda w:-w[0]); print('SILENT',len(worst))
    for w in worst[:int(os.environ.get('W','6'))]: print('%.3g eps deep at %.3g eps'%w[:2],w[2],w[3])
    worst.sort(key=lambda w:-w[1])
    for w in worst[:int(os.environ.get('W','6'))]: print('FAR %.3g eps deep at %.3g eps'%w[:2],w[2],w[3])
