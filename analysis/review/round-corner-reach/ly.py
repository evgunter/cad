import sys; from lean import *
def chamf(s,x,t,n,k):
    r=s['r']; w=math.hypot(1,k); P0=(r,0.0); P1=(k*r/w,r/w); dx,dt=P1[0]-P0[0],P1[1]-P0[1]; L_=math.hypot(dx,dt); q=(dot(x,n)-P0[0],t-P0[1]); return (q[0]*dt-q[1]*dx)/L_
def body2(s,h):
    import lean
    o=lean.poly
    return o
def tryit(k,ph,r,verb):
    a=1+0j; b=cmath.rect(1,math.pi+ph); s=dict(refl=True,ph=ph,a=a,b=b,nA=a*1j,nB=-b*1j,kA=k,kB=k,r=r,verb=verb); best=(0,)
    R=random.Random(1); w=math.hypot(1,k)
    for _ in range(200000):
        x=complex(R.uniform(-1,1)*r,R.uniform(-1,1)*r); t=R.uniform(0,r/w)
        d=min(chamf(s,x,t,s['nA'],k),dot(x,b),-chamf(s,x,t,s['nB'],k),(dot(x,s['nB'])-k*t)/w)
        if d>best[0]: best=(d,x,t)
    return s,best
if __name__=='__main__':
    for k,ph,r,verb in((-.3,math.pi/2,.3,'chamfer'),(-.1,math.pi/2,.3,'chamfer'),(-.6,math.pi/2,.3,'chamfer'),(-.6,math.pi/2,.3,'fillet'),(-.3,math.pi/2,.3,'fillet'),(-.3,2.4,.3,'chamfer'),(-.3,2.4,.3,'fillet')):
        s,b=tryit(k,ph,r,verb)
        if len(b)<2: print(k,ph,'none'); continue
        if b[0]<.0022: print(k,round(ph,2),verb,'region only',b[0]); continue
        w0=blend1(s,False); 
        if w0[0]!='OK': print(k,ph,verb,w0[:2]); continue
        ms=tri(w0[2]); x,t=b[1],b[2]
        tip=[inside(ms,(x.real+i,x.imag+j,1-t+l)) for i in(-.0025,.0025) for j in(-.0025,.0025) for l in(-.004,0,.002)]
        w=blend1(dict(s,bit=(x.real,x.imag,t)),True); print(k,round(ph,2),verb,'room %.4f'%b[0],'bit',[round(v,4) for v in(x.real,x.imag,t)],'kept in mesh',sum(tip),'/',len(tip),w[0],re.sub(r'refused at .*?: ','',str(w[1]))[:190])
