"""Is each volume excess over the direct cut one patch of wall above the moved top?"""
import re,glob,sys
import numpy as np
sys.argv=['x','none','none']
exec(open('@S@/topo.py').read().split('out=collections')[0])
def comps(up,W,xe,ye,s,far,z0,z1,n=700,m=900):
    zs=np.linspace(z0,z1,m); Z,A,Bb=W; a,b=np.interp(zs,Z,A),np.interp(zs,Z,Bb)
    # over the end's x, or the top's own reach where the top is steep
    lo=far if s>-1 else xe+(1.7-ye)/s if xe+(1.7-ye)/s<xe else far
    xs=np.linspace(min(lo,xe),max(lo,xe),n)
    G=(a+b)[:,None]/2+(b-a)[:,None]/2*xs-(ye+s*(xs-xe)); P=(G>0) if up else (G<0)
    lab=np.zeros(P.shape,int); k=0; vol=[]
    for i in range(m):
        for j in range(n):
            if P[i,j] and not lab[i,j]:
                k+=1; st=[(i,j)]; lab[i,j]=k; v=0
                while st:
                    p,q=st.pop(); v+=abs(G[p,q])
                    for u,w in((p+1,q),(p-1,q),(p,q+1),(p,q-1)):
                        if 0<=u<m and 0<=w<n and P[u,w] and not lab[u,w]: lab[u,w]=k; st.append((u,w))
                vol.append(v*(xs[1]-xs[0])*(zs[1]-zs[0]))
    return [f'{v:.2e}' for v in vol]
for f in sorted(glob.glob(S+'n-thin-h2-*.txt')+glob.glob(S+'n-twist-h2-*.txt')):
    for l in open(f):
        m=re.match(r'([WN]) (\S+) (.*?) \| (WRONGVOL|CELLS) (\S+) vs (\S+)',l)
        if not m: continue
        h=m[3]; W=wall(eval(re.search(r'st=(\[.*?\]) deg',h)[1]),int(num('deg',h)))
        z0,z1=map(float,re.search(r'z=\((.*?),(.*?)\)',h).groups()); c,d,s=num('c',h),num('d',h),num('s',h)
        if m[1]=='W': y0=num('y0',h); hh=y0+s*c; to=y0+s*(c+d)+num('rise',h); far=-.9
        else: hh,to=map(float,re.search(r' h=(.*?)->(\S+)',h).groups()); far=-.95
        print(m[2],f'excess {float(m[5])-float(m[6]):.2e}','above the top, before',comps(1,W,c,hh,s,far,z0,z1),'after',comps(1,W,c+d,to,s,far,z0,z1),'below, before',comps(0,W,c,hh,s,far,z0,z1),'after',comps(0,W,c+d,to,s,far,z0,z1))
