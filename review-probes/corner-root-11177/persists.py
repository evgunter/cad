"""For every refused two-plane pose: does each corner of the wall persist, by an
independent model of the lofted wall, all through the move?"""
import re,sys,glob,collections
import numpy as np
S='@S@/out/'
def wall(st,p):
    st=np.array(st); z,a,b=st.T; n=len(z)
    d=(np.hypot(np.diff(z),np.diff(a))+np.hypot(np.diff(z),np.diff(b)))/2
    u=np.r_[0,np.cumsum(d)]/d.sum()
    U=np.r_[[0]*(p+1),[u[i:i+p].mean() for i in range(1,n-p)],[1]*(p+1)]
    def B(i,k,t):
        if k==0: return ((U[i]<=t)&((t<U[i+1])|((U[i+1]==1)&(t<=1)))).astype(float) if U[i+1]>U[i] else 0*t
        r=0*t
        if U[i+k]>U[i]: r=r+(t-U[i])/(U[i+k]-U[i])*B(i,k-1,t)
        if U[i+k+1]>U[i+1]: r=r+(U[i+k+1]-t)/(U[i+k+1]-U[i+1])*B(i+1,k-1,t)
        return r
    C=np.linalg.solve(np.array([B(i,p,u) for i in range(n)]).T,st)
    t=np.linspace(0,1,3001)
    return (np.array([B(i,p,t) for i in range(n)]).T@C).T
def pattern(W,x,y,z0,z1):
    Z,A,Bb=W; g=(A+Bb)/2+(Bb-A)/2*x-y; zz=np.linspace(z0,z1,801); g=np.interp(zz,Z,g)
    s=np.sign(g); s=s[s!=0]; return tuple(s[np.r_[True,s[1:]!=s[:-1]]])
def num(k,h): return float(re.search(r'(?:^| )'+k+r'=(-?[0-9.e-]+)',h)[1])
out=collections.Counter(); rows=[]
for f in sorted(glob.glob(S+f'n-{sys.argv[1]}-{sys.argv[2]}-*.txt')):
    for l in open(f):
        m=re.match(r'([WN]) (\S+) (.*?) \| (.*)',l)
        if not m or 'BOTHREF' in m[4]: continue
        h=m[3]; st=eval(re.search(r'st=(\[.*?\]) deg',h)[1]); W=wall(st,int(num('deg',h)))
        z0,z1=map(float,re.search(r'z=\((.*?),(.*?)\)',h).groups()); c,d,s=num('c',h),num('d',h),num('s',h)
        if m[1]=='W': y0=num('y0',h); hh=y0+s*c; to=y0+s*(c+d)+num('rise',h); far=-.9
        else: hh,to=map(float,re.search(r' h=(.*?)->(\S+)',h).groups()); far=-.95
        ps=set()
        for t in np.linspace(0,1,41):
            x,y=c+t*d,hh+t*(to-hh)
            ends=pattern(W,x,y,z0,z1); 
            if m[1]=='N' and s<-1: # the top rises to the left past the wall: its other end is off the body
                top=()
            else: top=pattern(W,far,y+s*(far-x),z0,z1)
            # the top's own piece: signs along both long sides of the prism
            zs=[]
            for q in (z0,z1):
                Z,A,Bb=W; xs=np.linspace(far,x,401); a,b=np.interp(q,Z,A),np.interp(q,Z,Bb)
                g=np.sign((a+b)/2+(b-a)/2*xs-(y+s*(xs-x))); g=g[g!=0]; zs.append(tuple(g[np.r_[True,g[1:]!=g[:-1]]]))
            ps.add((ends,top,*zs))
        same=len(ps)==1
        v=m[4]; k='OK' if v.startswith('OK') else ' '.join(re.sub(r'REFUSED\(.*?\)\) ','REFUSED ',v).split()[:2])
        out[('persists' if same else 'changes',k)]+=1
        if same and not v.startswith('OK'): rows.append(m[2]+' '+re.sub(r'st=.*? deg','deg',h)+' | '+v[:230])
for k,n in sorted(out.items()): print(n,k)
print(*rows,sep='\n')
