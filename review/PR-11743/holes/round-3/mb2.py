"""bumps along the way two surfaces cross most flatly, A u off both, at the middle, beside it, and at the vertex of a loop. usage: mb2.py file:edge ... writes mb/SEED-EDGE-AT-A.step and mb.list (name, worst off a surface, off section, sine)"""
from mut import *
from concurrent.futures import ProcessPoolExecutor as PP
def one(a):
    p,e=a.split(":"); e=int(e); out=[]
    f0=F(p); u=eps(f0); ar=args(f0.r[e]); loop=ar[1]==ar[2]; g=ref(ar[3]); S=[f0.surf(s) for _,s in f0.adj()[e]]
    c,s,tt,_=span(f0,e); lo,hi=min(s,tt),max(s,tt); k=c[0]; U=c[1]; ids=[int(x) for x in re.findall(r"#(\d+)",f0.r[g])]
    x=np.array([np.mean(U[i+1:i+k+1]) for i in range(len(ids))]); X=cev(c,np.clip(x,lo,hi))[0]; n=[grad(q,X) for q in S]; n=[v/np.linalg.norm(v,axis=1)[:,None] for v in n]
    d=(n[0]*n[1]).sum(1); w=(n[0]-np.sign(d)[:,None]*n[1])/(1-abs(d))[:,None]; y=(x-lo)/(hi-lo)
    for at in (.5,.2)+((0.,) if loop else ()):
        for A in (.6,.9,1.3,3,12):
            f=F(p); r=abs(y-at); r=np.minimum(r,1-r) if loop else r; b=np.exp(-(r/.09)**2)
            if not loop: b[(y<.02)|(y>.98)]=0
            elif at: b[(y<.005)|(y>.995)]=0
            for i,pid in enumerate(ids): f.r[pid]="CARTESIAN_POINT('',("+",".join(num(v) for v in f.pt(pid)+A*u*b[i]*w[i])+"))"
            nm=f"mb/{os.path.basename(p)[:-5]}-{e}-{at}-{A}.step"; save(f,nm); h=F(nm); c2,s2,t2,_=span(h,e); Z=cev(c2,np.linspace(s2,t2,1001))[0]
            m=np.argmin(r); out.append(f"{nm}\t{max(sdist(q,Z).max() for q in S)/u:.3f}\t{A*np.linalg.norm(w[m]):.2f}\t{np.sqrt(1-d[m]**2):.2f}\t{'loop' if loop else 'arc'}")
    return out
if __name__=="__main__":
    with PP(3) as x, open("mb.list","w") as o:
        for r in x.map(one,sys.argv[1:]): o.write("\n".join(r)+"\n"); o.flush()
