import numpy as np,sys
# volume of a run less/plus crossing rods square to z axis, by z-interval length over an (x,y) grid... rods perpendicular to z: per (x,y) each cross is a z-interval
def vol(line,t,n=6000):
    toks=line.split(); R=.010-t; Z=.03-t
    ops=[]
    for k in toks[1:]:
        f=k.split(':')
        if f[0] in '+-': ops.append((f[0],)+tuple(map(float,f[1:7])))
    L=.031; ext=.031 if any(o[0]=='+' for o in ops) else R
    h=2*ext/n; xs=-ext+h*(np.arange(n)+.5); tot=0.
    for x in xs:
        y=xs; r2=x*x+y*y
        # list of intervals per y as boolean on sorted breakpoints: do union algebra with small arrays
        lo=[np.where(r2<R*R,-Z,0.)]; hi=[np.where(r2<R*R,Z,0.)]; seq=[('+',lo[0],hi[0])]
        for (s,r,z,turn,off,near,far) in ops:
            a=np.radians(turn); u=x*np.cos(a)+y*np.sin(a); v=-x*np.sin(a)+y*np.cos(a)
            if s=='+': rr=r-t; ne=near if near>=0 else near+t; fa=far-t
            else: rr=r+t; ne=near-t; fa=far+t
            q=rr*rr-(v-off)**2; ok=(q>0)&(u>ne)&(u<fa); w=np.where(ok,np.sqrt(np.maximum(q,0)),0.)
            seq.append((s,z-w,z+w))
        pts=np.sort(np.stack([p for q in seq for p in q[1:]]),axis=0)
        mid=(pts[1:]+pts[:-1])/2; ln=pts[1:]-pts[:-1]; inside=np.zeros(mid.shape,bool)
        for s,a,b in seq:
            m=(mid>a)&(mid<b); inside=(inside|m) if s=='+' else (inside&~m)
        tot+=(ln*inside).sum()*h*h
    return tot
if __name__=="__main__":
    name,t=sys.argv[2],float(sys.argv[3])
    line=[l for l in open(sys.argv[1]) if l.startswith(name+" ")][0]
    a,b=vol(line,0.),vol(line,t); print(name,a,b,a-b)
