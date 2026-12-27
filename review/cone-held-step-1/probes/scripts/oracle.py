import sys,struct,collections
from mpmath import mp,mpf,sqrt,atan2,sin,cos,atan,pi
mp.prec=300
def D(h): return struct.unpack('>d',bytes.fromhex(h))[0]
def V(l): return [mpf(x) for x in l]
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def add(*t): return [sum(x) for x in zip(*t)]
def mul(a,s): return [x*s for x in a]
def nrm(a): return sqrt(dot(a,a))
U=mpf(2)**-52
worst=collections.defaultdict(lambda:(-1,None)); n=collections.Counter(); bad=collections.Counter()
def rec(m,cls,err,scale,l):
    e=float(err/(U*scale)); n[m]+=1
    if e>worst[(m,cls)][0]: worst[(m,cls)]=(e,l)
for line in open(sys.argv[1]):
    m,h,a,r=line.rstrip('\n').split('|'); H=V(map(D,h.split())); A=V(map(D,a.split())); Rr=[D(x) for x in r.split()]; 
    O,ax,ur,vr,rad,k=H[0:3],H[3:6],H[6:9],H[9:12],H[12],H[13]
    al=atan(k); s,c=sin(al),cos(al); cls=('apex' if rad==0 else 'circ')
    if any(x!=x for x in Rr): bad[m,cls,'nan']+=1; continue
    R=V(Rr); 
    def frame(u): return add(mul(ur,cos(u)),mul(vr,sin(u))),add(mul(vr,cos(u)),mul(ur,-sin(u)))
    def ev(u,v,rad=rad,O=O):
        f,_=frame(u); return add(O,mul(ax,v*c),mul(f,rad+v*s))
    def dist(a,b): return nrm([x-y for x,y in zip(a,b)])
    size=2+rad
    if m=='apex': rec(m,cls,dist(R,add(O,mul(ax,-rad/k))),size+rad/k,line)
    elif m=='apex_v': rec(m,cls,abs(R[0]+rad/s),1+rad/s,line) if rad else rec(m,cls,abs(R[0]),1,line)
    elif m=='eval': rec(m,cls,dist(R,ev(*A)),size+abs(A[1]),line)
    elif m=='jet':
        u,v=A; f,t=frame(u); rho=rad+v*s; E=ev(u,v)+mul(t,rho)+add(mul(ax,c),mul(f,s))+mul(f,-rho)+mul(t,s)+[mpf(0)]*3
        rec(m,cls,max(dist(R[i:i+3],E[i:i+3]) for i in range(0,18,3)),size+abs(v),line)
    elif m=='normal':
        u,v=A; f,_=frame(u); rho=rad+v*s
        e=add(mul(f,c),mul(ax,-s)); 
        d1=dist(R,e); d2=dist(R,mul(e,-1)); rec(m,cls,min(d1,d2),(1+size/max(abs(rho),mpf(10)**-6)) if 0 else 1,line)
        if (d1<d2)!=(rho>0) : bad[m,cls,'side']+=1
    else:
        if m in('chart','foot','elev','elevO','elevM','grad','minrad'):
            q=A; w=[x-y for x,y in zip(q,O)]; hh=dot(w,ax)/dot(ax,ax); off=add(w,mul(ax,-hh)); rr=nrm(off); hh=dot(w,ax); rho=rad+k*hh; hs=1 if rho>0 else -1
            qs=2+nrm(q)+rad
            near=abs(rho)<100*U*qs*(1+k)
        if m=='chart':
            x=dot(w,ur); y=dot(w,vr)
            # nearest-nappe foot v
            if near: continue
            u=atan2(y*hs,x*hs); v=hh*c+(hs*rr-rad)*s
            du=abs((R[0]-u+pi)%(2*pi)-pi); e=max(du*rr,abs(R[1]-v)); rec(m,cls,e,qs,line)
            if e>1e-9: bad[m,cls,'off']+=1
        elif m=='foot':
            if near: continue
            f=mul(off,1/rr); g=add(mul(ax,c*hs),mul(f,s)); b=add(O,mul(f,rad*hs)); t=dot([x-y for x,y in zip(q,b)],g); rec(m,cls,dist(R,add(b,mul(g,t))),qs*(1+min(k,1/k)*0),line)
        elif m.startswith('elev'):
            t={'elev':abs(rho),'elevO':rho,'elevM':-rho}[m]; rec(m,cls,abs(R[0]-(rr-t)*c),qs+0*rr,line)
        elif m=='grad':
            if near: continue
            rec(m,cls,dist(R,add(mul(off,c/rr),mul(ax,-s*hs))),1+qs/rr,line)
        elif m=='minrad': rec(m,cls,abs(R[0]-rr/c),qs/c,line)
        elif m=='above': rec(m,cls,abs(R[0]-(A[0]+rad/k)),abs(A[0])+rad/k+mpf(10)**-300,line)
        elif m=='signed':
            rho,h=A; e=max(abs(R[0]-((rho-rad)*c-h*s)),abs(R[1]-((rho+rad)*c+h*s))); rec(m,cls,e,rho+rad+abs(h)*s,line)
        elif m=='offset':
            d,u,v=A; f,_=frame(u); rho=rad+v*s; N=add(mul(f,c),mul(ax,-s)); E=add(ev(u,v),mul(N,d)); rec(m,cls,dist(R,E),size+abs(v)+(abs(d)/s if s<1 else 0)+rad/k,line)
        elif m=='cover':
            p=ev(A[0],A[1])
            sl=0
            ok=all(R[2*i]-sl<=p[i]<=R[2*i+1]+sl for i in range(3)); n[m]+=1
            if not ok: bad[m,cls,'escapes']+=1
        elif m=='ieval':
            p=ev(*A); ok=all(R[2*i]<=p[i]<=R[2*i+1] for i in range(3)); n[m]+=1
            if not ok: bad[m,cls,'escapes']+=1
            rec('ieval-width',cls,max(R[2*i+1]-R[2*i] for i in range(3)),size+abs(A[1]),line)
        elif m=='iabove':
            x=A[0]+rad/k; n[m]+=1
            if not R[0]<=x<=R[1]: bad[m,cls,'escapes']+=1
        elif m=='iapexv':
            x=-rad/s; n[m]+=1
            if not R[0]<=x<=R[1]: bad[m,cls,'escapes']+=1
for (m,c_),(e,l) in sorted(worst.items()):
    H=[D(x) for x in l.split('|')[1].split()] ; print(f"{m:12}{c_:6} worst {e:9.2f} ulp-of-size  r={H[12]:.3g} k={H[13]:.3g} args={[round(D(x),6) for x in l.split('|')[2].split()]}")
print(dict(n)); print(dict(bad))
