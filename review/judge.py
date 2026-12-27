"""Judge of pairs written by `d2_rows.rs`: reads the drawn inputs, builds each
span itself, and says from dense points whether the legs part for good.
usage: judge.py FILE [tag,...] [members] [limit]"""
import sys, struct, numpy as np, collections, random
np.seterr(all='ignore')
def h(x): return struct.unpack('>d', bytes.fromhex(x))[0]
def J(u): return np.array([-u[1], u[0]])
def rot(t,u): c,s=np.cos(t),np.sin(t); return np.array([c*u[0]-s*u[1], s*u[0]+c*u[1]])
def hyp(d): return np.hypot(d[...,0],d[...,1])
class Span:
    """a carrier over t in [0,T], in coordinates about `v`; ends are the stored points"""
    def __init__(s, shape, v):
        k,x=shape; s.k=k
        a,b=np.array(x[0:2]),np.array(x[2:4]); s.ends=[a-v,b-v]
        if k=='L':
            d=b-a; s.T=np.hypot(*d); s.u=d/s.T; s.s=a-v; s.size=s.T
        elif k=='A':
            c=np.array(x[4:6]); s.r,w=x[6],x[7]; d=a-c; n=np.hypot(*d); s.u=d/n; s.g=np.sign(w); s.T=abs(w)
            s.s=(a-v)+(s.r-n)*s.u; s.size=s.r
        else:
            c=np.array(x[4:6]); s.phi,s.p,s.q,w=x[6:10]; l=rot(-s.phi,a-c); s.g=np.sign(w); s.T=abs(w)
            vx,vy=l[0]/s.p,l[1]/s.q; n=np.hypot(vx,vy); rise=(n-1)*n; k=s.p/s.q
            # `Ellipse2::phase_at`, one step along the normal; and the carrier is anchored at `a`
            vx,vy=vx*(1-min(rise/(vx**2+(vy*k)**2),.5)),vy*(1-min(rise/(vy**2+(vx/k)**2),.5))
            s.t0=np.arctan2(vy,vx); s.s=a-v; s.c=s.s-rot(s.phi,np.array([s.p*np.cos(s.t0),s.q*np.sin(s.t0)])); s.size=max(s.p,s.q)
            s.cs,s.sn=np.cos(s.phi),np.sin(s.phi)
    def at(s,t):
        t=np.asarray(t,float)
        if s.k=='L': return s.s+t[...,None]*s.u
        if s.k=='A':
            half=s.g*t/2; k=2*s.r*np.sin(half); c,n=np.cos(half),np.sin(half); j=J(s.u)
            return s.s+np.stack([k*(c*j[0]-n*j[1]), k*(n*j[0]+c*j[1])],-1)
        m=s.t0+s.g*t/2; k=2*np.sin(s.g*t/2); x,y=-s.p*np.sin(m)*k, s.q*np.cos(m)*k
        return s.s+np.stack([x*s.cs-y*s.sn, x*s.sn+y*s.cs],-1)
    def d1(s,t):
        e=s.t0+s.g*t; x,y=-s.p*np.sin(e)*s.g, s.q*np.cos(e)*s.g
        return np.stack([x*s.cs-y*s.sn,x*s.sn+y*s.cs],-1)
    def d2(s,t):
        e=s.t0+s.g*t; x,y=-s.p*np.cos(e), -s.q*np.sin(e)
        return np.stack([x*s.cs-y*s.sn,x*s.sn+y*s.cs],-1)
    def height(s,p):
        """signed distance off the carrier (to first order for an ellipse), and the foot's parameter"""
        d=p-s.s
        if s.k=='L': return d@J(s.u), d@s.u
        if s.k=='A':
            m=(d**2).sum(-1)+2*s.r*(d@s.u); q=d+s.r*s.u; H=m/(hyp(q)+s.r)
            t=np.mod(np.arctan2(q@J(s.u),q@s.u)*s.g,2*np.pi); t=np.where(t>2*np.pi-1e-9*0-1e-15,0,t)
            return H,t
        q=p-s.c; x,y=q[...,0]*s.cs+q[...,1]*s.sn, -q[...,0]*s.sn+q[...,1]*s.cs
        # level about the start, which cancels exactly there
        x0,y0=s.p*np.cos(s.t0),s.q*np.sin(s.t0); dx,dy=d[...,0]*s.cs+d[...,1]*s.sn,-d[...,0]*s.sn+d[...,1]*s.cs
        F=dx*(dx+2*x0)/s.p**2+dy*(dy+2*y0)/s.q**2
        G=2*np.hypot(x/s.p**2,y/s.q**2)
        t=np.mod((np.arctan2(y/s.q,x/s.p)-s.t0)*s.g,2*np.pi)
        return F/G,t
    def dist(s,p):
        """distance from the span itself, its stored ends taken in"""
        e=np.minimum(hyp(p-s.at(0.)),hyp(p-s.at(s.T)))
        e=np.minimum(e,np.minimum(hyp(p-s.ends[0]),hyp(p-s.ends[1])))
        if s.k in 'LA':
            H,t=s.height(p); return np.where((t>=0)&(t<=s.T),np.minimum(abs(H),e),e)
        G=grid(s.T,300); Q=s.at(G); d=(p[:,None,0]-Q[None,:,0])**2+(p[:,None,1]-Q[None,:,1])**2
        best=e; idx=np.argmin(d,1); starts=[G[idx]]
        H,t=s.height(p); starts.append(np.clip(t,0,s.T))
        for t in starts:
            for _ in range(12):
                r=s.at(t)-p; a=s.d1(t); f=(r*a).sum(-1); g=(a*a).sum(-1); h2=g+(r*s.d2(t)).sum(-1)
                st=f/np.where(h2>0.2*g,h2,g); t=np.clip(t-st,0,s.T)
            best=np.minimum(best,hyp(s.at(t)-p))
        return best
def grid(T,n):
    a=np.geomspace(1e-13,1,n)*T/2
    return np.unique(np.concatenate([[0],a,T-a,[T],np.linspace(0,T,n)]))
def refine(f,lo,mid,hi):
    for _ in range(45):
        x=lo+(mid-lo)*.5; y=mid+(hi-mid)*.5
        v=f(np.array([x,mid,y])); k=int(np.argmin(v))
        if k==0: hi,mid=mid,x
        elif k==1: lo,hi=x,y
        else: lo,mid=mid,y
    return float(f(np.array([mid]))[0]), mid
def judge(A,B,ends,eps,n=500):
    """(verdict, number) of the two spans about the first shared end"""
    e=10*eps; res=[]; worst=np.inf
    for S,O,on in ((A,B,0),(B,A,1)):
        G=grid(S.T,n); P=S.at(G); D=O.dist(P)
        corners=[ (0 if x[on]=='0' else len(G)-1) for x in ends ]
        inside=D<=e
        # refine the local minima
        f=lambda t: O.dist(S.at(np.clip(t,0,S.T)))
        mins=[i for i in range(1,len(G)-1) if D[i]<=D[i-1] and D[i]<=D[i+1] and e*0.5<D[i]<max(1e4*e,3*hyp((P[i+1]-P[i-1])[None,:])[0])]
        mins=sorted(mins,key=lambda i:D[i])[:12]
        low=[]
        for i in mins:
            v,t=refine(f,G[i-1],G[i],G[i+1]); low.append((v,i))
        # stretches in the band
        runs=[]; i=0
        while i<len(G):
            if inside[i]:
                j=i
                while j+1<len(G) and inside[j+1]: j+=1
                runs.append((i,j)); i=j+1
            else: i+=1
        own=[r for r in runs if any(r[0]<=c<=r[1] for c in corners)]
        other=[r for r in runs if r not in own]
        # the far ends
        for q,i in ((0,0),(1,len(G)-1)):
            if i not in corners:
                d=min(D[i], O.dist(S.ends[q][None,:])[0])
                if d<=e: res.append(('farend',d/eps))
                worst=min(worst,d/eps)
        if other: res.append(('returns',min(D[r[0]:r[1]+1].min() for r in other)/eps))
        for v,i in low:
            if not any(r[0]-1<=i<=r[1]+1 for r in own):
                worst=min(worst,v/eps)
                if v<=e and not any(r[0]<=i<=r[1] for r in other): res.append(('returns',v/eps))
        for r in own:
            k=[c for c in corners if r[0]<=c<=r[1]]
            if len(k)>1 or (r[0]==0 and r[1]==len(G)-1): res.append(('never',0))
            # a crossing past the escalation of the corner
        H,t=O.height(P); ok=(t>=0)&(t<=O.T)
        tol=2e-15*max(S.size,O.size)+1e-4*eps
        last=None
        near=np.min([hyp(P-P[c]) for c in corners],0) if corners else np.full(len(G),np.inf)
        for i in range(len(G)):
            if not ok[i] or D[i]>e*20: last=None if not ok[i] else (last if last is None else last)
            if ok[i] and abs(H[i])>tol:
                if last is not None and np.sign(H[last])!=np.sign(H[i]) and ok[last:i+1].all() and D[last:i+1].max()<50*e:
                    # where it changes side
                    lo,hi=G[last],G[i]
                    for _ in range(60):
                        m=(lo+hi)/2; Hm=O.height(S.at(np.array([m])))[0][0]
                        if np.sign(Hm)==np.sign(H[last]): lo=m
                        else: hi=m
                    q=S.at(np.array([lo])); w=min([hyp(q-P[c])[0] for c in corners] or [np.inf])/eps
                    if w>10.001:
                        a,b=max(0,last),i
                        res.append(('cross',w))
                last=i
    return res,worst
def parse(l):
    f=l.rstrip('\n').split('|'); sh=[]
    for s in f[5:7]:
        w=s.split(); sh.append((w[0],[h(x) for x in w[1:]]))
    return dict(tag=f[0],label=f[1],eps=h(f[2]),half=h(f[3]),ends=[x for x in f[4].split(',') if x],sh=sh,old=f[7],new=f[8],raw=l.rstrip('\n'))
def spans(c,rng=None,box=None):
    sh=[(k,list(x)) for k,x in c['sh']]
    if rng:
        for k,x in sh:
            idx=range(len(x)) if k=='L' else (range(7) if k=='A' else [0,1,2,3,4,5,7,8])
            for i in idx:
                hw=c['half'] if box!='ulp' else 4.4e-16*abs(x[i])
                x[i]+=hw*rng.choice([-1,-1,1,1,rng.uniform(-1,1)])
    for e in c['ends']:
        i=2 if e[0]=='1' else 0; j=2 if e[1]=='1' else 0
        sh[1][1][j:j+2]=sh[0][1][i:i+2]
    v=np.array(sh[0][1][2:4] if (c['ends'] and c['ends'][0][0]=='1') else sh[0][1][0:2])
    return [Span(s,v) for s in sh]
if __name__=='__main__':
    tags=(sys.argv[2] if len(sys.argv)>2 else 'N').split(','); mem=int(sys.argv[3]) if len(sys.argv)>3 else 0; lim=int(sys.argv[4]) if len(sys.argv)>4 else 10**9
    ulp='ulp' if len(sys.argv)>5 else None
    T=collections.Counter(); shown=collections.Counter(); k=0
    for l in open(sys.argv[1]):
        c=parse(l)
        if c['tag'] not in tags: continue
        if max(abs(x) for _,y in c['sh'] for x in y)>1e4: T['too large to judge']+=1; continue
        k+=1
        if k>lim: break
        kinds=''.join(sorted(s[0] for s in c['sh'])); new=c['new'].split()[0]
        rng=random.Random(k); worst=np.inf; allr=[]
        for m in range(max(1,mem)):
            A,B=spans(c,rng if mem and m else None,ulp)
            r,w=judge(A,B,c['ends'],c['eps']); worst=min(worst,w); allr+=r
        what='+'.join(sorted({x[0] for x in allr})) or 'parts'
        key=(c['tag'],c['label'],new,what); T[key]+=1
        bad=(new=='clear' and what!='parts') or (new!='clear' and c['tag']!='C' and what=='parts')
        if bad:
            sk=(c['tag'],c['label'],what); shown[sk]+=1
            if shown[sk]<=6: print('BAD' if new=='clear' else 'REF',what,kinds,'worst %.4f'%worst,[(a,round(float(b),4)) for a,b in allr][:4],c['old'][:60],'->',c['new'][:75],'\n   ',c['raw'][:0]+c['raw'])
    for a,b in sorted(T.items(),key=str): print(b,a)
