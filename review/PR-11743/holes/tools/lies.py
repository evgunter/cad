"""False statements on a round-wall edge of each file; prints what the import says and what it built."""
from mut import *
src=sys.argv[1:]; out=os.path.expanduser("~/w/lies"); os.makedirs(out,exist_ok=True)
jobs=[]
def smooth_s(kind):
    """share of the edge as a function of the print's own share"""
    x=np.linspace(0,1,1601)
    if kind=="back": return x-0.0+0.12*np.sin(2*np.pi*(x-.15)/.2)*np.where((x>.15)&(x<.35),1,0)
    if kind=="backmid": return x+0.12*np.sin(2*np.pi*(x-.4)/.2)*np.where((x>.4)&(x<.6),1,0)*-1
    if kind=="thrice":  # goes to the end, back to the start and to the end again
        return .5-.5*np.cos(3*np.pi*x)
    if kind=="same": return x
for p in src:
    b=os.path.basename(p)[:-5]; f0=F(p); E=eps(f0); es=wall_edges(f0)
    if not es: continue
    ln=lambda e:(lambda c,s,t,cl:np.linalg.norm(np.diff(cev(c,np.linspace(s,t,200))[0],axis=0),axis=1).sum())(*span(f0,e))
    e=max(es,key=ln); A=f0.adj(); c,s,t,cl=span(f0,e)
    if t<=s: continue
    S1,S2=[f0.surf(x) for _,x in A[e]]
    ts=np.linspace(s,t,1601); X=cev(c,ts)[0]; n1,n2=grad(S1,X),grad(S2,X)
    dt=(n1*n2).sum(1,keepdims=True); T=np.cross(n1,n2); T/=np.linalg.norm(T,axis=1)[:,None]
    # unit step that leaves both surfaces by one: d.n1=1,d.n2=1
    d=(n1+n2)/(1+dt)
    x=np.linspace(0,1,1601); bump=np.where(abs(x-.4)<.1,np.cos(np.pi*(x-.4)/.2)**2,0); wave=np.sin(9*np.pi*x)
    def add(tag,Y,mv=None,verts=()):
        f=F(p)
        if Y is not None: putcurve(f,e,fitc(Y[::4] if len(Y)>900 else Y))
        for v,q in verts: movev(f,v,q)
        jobs.append((b,tag,save(f,f"{out}/{b}-{tag}.step")))
    add("same",X)
    for k in (.5,.9,1.5,3,10,30):
        add(f"bump{k}",X+(k*E*bump)[:,None]*d); add(f"wave{k}",X+(k*E*wave)[:,None]*d)
    for kd in ("back","backmid","thrice"):
        sh=smooth_s(kd); add(kd,cev(c,s+(t-s)*np.clip(sh,0,1))[0])
    # skip: the chord across a tenth
    i,j=700,860; Y=X.copy(); w=np.linspace(0,1,j-i+1)[:,None]; Y[i:j+1]=X[i]*(1-w)+X[j]*w; add("skip",Y)
    a=args(f0.r[e]); v=ref(a[1])
    tang=cev(c,s)[1][0]; tang/=np.linalg.norm(tang); L=ln(e)
    for k in (.5,1.5,3,30,1000):
        add(f"valong{k}",None,verts=[(v,f0.vert(v)+k*E*tang)]); add(f"voff{k}",None,verts=[(v,f0.vert(v)+k*E*d[0])])
    add("valongbig",None,verts=[(v,cev(c,s+.03*(t-s))[0][0])])
res=read([j[2] for j in jobs])
tab={}
for (b,tag,p),r in zip(jobs,res):
    q=r.split("\t"); j=""
    if q[0]=="OK":
        z=judge(p+".back",os.path.join(os.path.dirname(src[0]),b+".step")); j=f"pol={z['pol']:.1e} vert={z['vert']:.1e} offsurf={z['offsurf']:.1e} n={z['edges']}"
    print(b,tag,q[0],q[2] if q[0]=="OK" else "",j or " ".join(q[3:])[:230],flush=True)
