"""lean.py <seed> <n> <jobs> <out>: two straight walls that lean, meeting at a corner; whole-mesh oracle"""
import run
from run import *
import cmath,random
from concurrent.futures import ProcessPoolExecutor as X
C=lambda z:(z.real,z.imag)
dot=lambda a,b:(a.conjugate()*b).real
def prism(doc,on,n,k,far):
    """{ n.x <= k t } (far<0) or >= (far>0), t from -.5 to 1.5 under z=1"""
    u=-1j*n                                       # n x up
    fr=placing.axes_at((-5*u.real,-5*u.imag,1.0),(n.real,n.imag,0),(0,0,1))
    P=[(-.5*k,.5),(far,.5),(far,-1.5),(1.5*k,-1.5)]
    if far>0: P=P[::-1]
    return doc.place(poly(doc,P,10),doc.space(on),Placed.unmated(placing.moves(doc,fr)))
def body(s,feat):
    doc=Doc(); host=box(doc,2,2,1.0); nA,nB=s['nA'],s['nB']
    if s['refl']:     # the air is the wedge outside both walls
        T=prism(doc,host,nB,s['kB'],-6); T=sub(doc,T,prism(doc,T,nA,s['kA'],8)) if 0 else sub(doc,poly_(doc,host,nB,s['kB']),poly_2(doc,nA,s['kA'])); b=sub(doc,host,doc.place(T,doc.space(host),Placed.unmated([MateValue(Coord.slide("z"),0*m)])))
    else: b=sub(doc,host,prism(doc,host,nA,s['kA'],-6)); b=sub(doc,b,prism(doc,b,nB,s['kB'],-6))
    for d_ in(s['a'],s['b']):
        u=-1j*d_; fr=placing.axes_at((-5*u.real+1.2*d_.real,-5*u.imag+1.2*d_.imag,1.0),(d_.real,d_.imag,0),(0,0,1)); b=sub(doc,b,doc.place(poly(doc,[(0,-1.5),(6,-1.5),(6,.5),(0,.5)],10),doc.space(b),Placed.unmated(placing.moves(doc,fr))))
    if feat:
        x,y,t1=s['bit']; h=.0015; f=[(x-h,y-h),(x+h,y-h),(x+h,y+h),(x-h,y+h)]
        b=sub(doc,b,at(doc,poly(doc,f,2-t1),b,z=-1))
    ev=evaluate(doc); B=ev.value(b).body(); B.validate(); E=[]
    num=lambda l: float(re.search(r'-?[\d.]+(e-?\d+)?',str(l))[0])
    for e in ev.all_edges(b):
        try: f=ev.edge_frame(b,e)
        except Exception: continue
        o=[num(c) for c in f.origin]; a=f.axis
        if abs(o[2]-1)<1e-9 and abs(a[2])<1e-9 and abs(o[0]*a[1]-o[1]*a[0])<1e-7: E.append(e)
    return doc,b,B,E
def poly_(doc,host,n,k):   # in its own space, as a body placed in the world
    u=-1j*n; fr=placing.axes_at((-5*u.real,-5*u.imag,1.0),(n.real,n.imag,0),(0,0,1)); base=box(doc,9,9,.001)
    P=[(-.5*k,.5),(-6,.5),(-6,-1.5),(1.5*k,-1.5)]
    return doc.place(poly(doc,P,10),doc.world,Placed.unmated(placing.moves(doc,fr)))
def poly_2(doc,n,k):
    u=-1j*n; fr=placing.axes_at((-7*u.real,-7*u.imag,1.0),(n.real,n.imag,0),(0,0,1)); q=.7
    P=[(-(q)*k,q),(8,q),(8,-1.7),(1.7*k,-1.7)][::-1]
    return doc.place(poly(doc,P,14),doc.world,Placed.unmated(placing.moves(doc,fr)))
def tri(B):
    M=B.tessellate(.0005*m); return [tuple(float(c.meters) for c in p) for p in M.positions],M.triangles
def inside(mesh,p):
    P,T=mesh; w=0.0
    for a,b,c in T:
        A,B_,C_=[[P[i][j]-p[j] for j in range(3)] for i in(a,b,c)]; la,lb,lc=[math.sqrt(sum(x*x for x in v)) for v in(A,B_,C_)]
        dt=A[0]*(B_[1]*C_[2]-B_[2]*C_[1])-A[1]*(B_[0]*C_[2]-B_[2]*C_[0])+A[2]*(B_[0]*C_[1]-B_[1]*C_[0]); d=lambda u,v:sum(x*y for x,y in zip(u,v))
        w+=2*math.atan2(dt,la*lb*lc+d(A,B_)*lc+d(B_,C_)*la+d(C_,A)*lb)
    return w>2*math.pi
def gen(R):
    refl=R.random()<.85; ph=R.uniform(.2,2.7); a=1+0j; b=cmath.rect(1,math.pi+ph) if refl else cmath.rect(1,math.pi-ph); rot=cmath.rect(1,R.uniform(0,6.28)); a*=rot; b*=rot
    KA=R.uniform(-1,.6); KB=KA if R.random()<.7 else R.uniform(-1,.6)
    return dict(refl=refl,ph=ph,a=a,b=b,nA=a*1j,nB=-b*1j,kA=KA,kB=KB,r=R.uniform(.05,.35),verb=R.choice(['fillet','chamfer']))
def solid(s,x,t):
    A,B=dot(x,s['nA'])>s['kA']*t,dot(x,s['nB'])>s['kB']*t
    return (A or B) if s['refl'] else (A and B)
def blend1(s,feat):
    doc,b,B,E=body(s,feat)
    if len(E)!=2: return 'EDGES%d'%len(E),None,None
    v0=vol(B); n=doc.insert((Node.fillet if s['verb']=='fillet' else Node.chamfer)(b,L(s['r']),E)); ev=evaluate(doc)
    try: O=ev.value(n).body()
    except Exception as e: return 'REF',re.sub(r'^\w+ \w+ failed: ','',str(e)),None
    O.validate(); return 'OK',vol(O)-v0,O
def job(sd):
    R=random.Random(sd); s=gen(R); s['seed']=sd; r=s['r']; out=[]
    try:
        w=blend1(s,False)
        if w[0]!='OK': return [(s,'?',0,'BASE '+w[0]+' '+str(w[1])[:260],0)]
        ms=tri(w[2]); tries=0
        while len(out)<4 and tries<400:
            tries+=1; x=cmath.rect(r*R.uniform(.02,1.6),R.uniform(0,6.283)); t=r*R.uniform(.05,1.1)
            pts=[x+cmath.rect(.005,k*math.pi/3) for k in range(6)]
            if not all(solid(s,p,q) for p in pts for q in (t,(t+1)/2,.999)): continue
            A,B=dot(x,s['nA'])>s['kA']*t,dot(x,s['nB'])>s['kB']*t; oa,ob=dot(x,s['a'])>0,dot(x,s['b'])>0
            odd=(oa and not A and not ob) or (ob and not B and not oa) or (oa and ob and not(A and B))
            if not odd and R.random()<.98: continue
            tip=[inside(ms,(p.real,p.imag,1-q)) for p in [x]+[x+complex(a,b)*.0035 for a in(-1,1) for b in(-1,1)] for q in(t-.002,t+.002)]
            j='crosses' if not any(tip) else 'clear' if all(tip) else None
            if j is None: continue
            q=dict(s,bit=(x.real,x.imag,t)); f=blend1(q,True)
            res=f[0]+(' '+str(f[1])[:300] if f[0]!='OK' else '')
            out.append((q,j,1 if odd else 0,res,0))
        return out or [(s,'?',0,'NOBIT',0)]
    except Exception as e: return [(s,'?',0,'EXC '+type(e).__name__+' '+str(e)[:200],0)]
if __name__=='__main__':
    a,n,j=map(int,sys.argv[1:4])
    with X(j) as x, open(sys.argv[4],'w') as f:
        for qs in x.map(job,range(a,a+n)):
            for q in qs: f.write(repr(q)+'\n')
            f.flush()
