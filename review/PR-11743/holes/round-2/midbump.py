"""A sound print bent by a smooth bump that stays A u off both surfaces, along the way they cross most flatly: centred at the edge's middle, or beside it. usage: midbump.py file:edge A"""
from mut import *
p,e=sys.argv[1].split(":"); e=int(e); A=float(sys.argv[2]); BIN=sys.argv[3] if len(sys.argv)>3 else "rv2-head"
os.environ["CAD_TOLERANCE_EPS"]="1e-9"; os.environ["NOVOL"]="1"
for name,at in (("same",None),("middle",.5),("beside",.2),("beside'",.8)):
    f=F(p); u=eps(f); a=args(f.r[e]); g=ref(a[3]); t=f.r[g]; S=[f.surf(s) for _,s in f.adj()[e]]
    c,s,tt,_=span(f,e); ids=[int(x) for x in re.findall(r"#(\d+)",t)]; k=c[0]; U=c[1]; lo,hi=min(s,tt),max(s,tt)
    for i,pid in enumerate(ids):
        if at is None: break
        x=(np.mean(U[i+1:i+k+1])-lo)/(hi-lo); b=np.exp(-((x-at)/.09)**2)
        X=cev(c,np.array([np.clip(np.mean(U[i+1:i+k+1]),lo,hi)]))[0]; n=[grad(q,X)[0] for q in S]
        n=[v/np.linalg.norm(v) for v in n]; d=n[0]@n[1]; w=(n[0]-np.sign(d)*n[1])/(1-abs(d))
        if x<.02 or x>.98: continue
        f.r[pid]="CARTESIAN_POINT('',("+",".join(num(v) for v in f.pt(pid)+A*u*b*w)+"))"
    o=save(f,os.path.expanduser(f"~/w/scr/mb-{os.path.basename(p)[:-5]}-{e}-{name[:7]}{'2' if name[-1]==chr(39) else ''}.step")); h=F(o); c,s,tt,_=span(h,e); X=cev(c,np.linspace(s,tt,2001))[0]
    print(p,e,name.ljust(8),"off surfaces",[round(float(sdist(q,X).max()/u),3) for q in S],"sine %.2f"%np.sqrt(1-d*d) if at else "",subprocess.run([os.path.expanduser("~/bin/"+BIN),"read",o],capture_output=True,text=True).stdout.replace(o,"")[:150].strip(),flush=True)
