"""rings that come back to their corner: a true teardrop, one with two tips, both verbs, the tip's upright asked for or not"""
from rp import *
def tear(L_=1.2,rho=.5,bend=0):
    """tip at (L,0), lines tangent to the circle of radius rho about 0"""
    a=math.acos(rho/L_); p=cmath.rect(rho,a); sw=2*math.pi-2*a; V=[(L_,0,0),(p.real,p.imag,math.tan(sw/4),'t'),(p.real,-p.imag,0,'t')]; return V
def eye(L_=1.2,rho=.5):
    a=math.acos(rho/L_); p=cmath.rect(rho,a); b=math.tan((math.pi-2*a)/4)
    return [(L_,0,0),(p.real,p.imag,b,'t'),(-p.real,p.imag,0,'t'),(-L_,0,0),(-p.real,-p.imag,b,'t'),(p.real,-p.imag,0,'t')]
def chsec(q,t):
    """chamfer with the three feet's plane at the asked corners: the inset r-t, cut by a line that goes from the trims' crossing to the upright's strip"""
    V,S,ch,sg,up,r=q; f=sect(V,S,ch,max(0,r-t)); A=f.area(); 
    for i in up:
        p=complex(*V[i][:2]); C=ch[-1].P[i]; ta,tb=-tang(S[i-1],p),tang(S[i],p); a,b=p+ta*r,p+tb*r; k=min(1,t/r); P=f.P[i]; a1,b1=C+(a-C)*k,C+(b-C)*k; n_=(b-a)*1j
        # triangle between the corner of the inset and the cutting line, both sides straight
        x=lambda u: P+u*((a1-P).conjugate()*n_).real/(u.conjugate()*n_).real
        u,v=x(ta),x(tb); A-=abs(((u-P).conjugate()*(v-P)).imag)/2
    return A
def cham(q,H):
    V,S,ch,sg,up,r=q; A0=ch[0].area(); x,w=np.polynomial.legendre.leggauss(24); v=sum(wi*r/2*(A0-chsec(q,r*(xi+1)/2)) for xi,wi in zip(x,w)); return float(v+(H-r)*(A0-chsec(q,r)))
def req(V,site,r,up,verb,pose,seed,bit=None):
    s=dict(site=site,V=V,r=r,up=up,mask=[True]*len(V),seed=seed,pose=pose,foot=[],t1=0,kind='x')
    if bit: s.update(bit)
    orc.SG[0]=1; orc.MASK[0]=None; S,ch=chain(V,r); q=(V,S,ch,1,up,r); T=(goes(q,1.0) if verb=='fillet' else cham(q,1.0))*(-1 if site=='plate' else 1)
    keep=Node.fillet
    if verb=='chamfer':
        class N2: pass
    w=gov(s,verb,bit is not None)
    if w[0]!='OK': return w[0]+' '+re.sub(r'(refused )?at .*?: ','',str(w[1]))[:170],q
    return 'OK vol %s mesh %s'%('ok' if abs(w[1]-T)<1e-6 else 'OFF %.7f %.7f'%(w[1],T),w[2]),q
def gov(s,verb,feat):
    import rp
    f=Node.fillet
    if verb=='fillet': return go(s,feat)
    src=rp.Node
    class P:
        def __getattr__(o,k): return Node.chamfer if k=='fillet' else getattr(Node,k)
    rp.Node=P(); 
    try: return go2(s,feat)
    finally: rp.Node=src
def go2(s,feat):
    import rp; return rp.go(s,feat)
if __name__=='__main__':
    bad=0
    for nm,V,ups in(('teardrop',tear(),([0],[])),('blunt teardrop',tear(.8,.6),([0],[])),('eye',eye(),([0],[3],[0,3],[]))):
        for site in('plate','floor'):
            for verb in('fillet','chamfer'):
                for up in ups:
                    for r in(.05,.2,.35):
                        for pose in(None,True):
                            try: o,_=req(V,site,r,up,verb,pose,int(r*100))
                            except Exception as e: o='EXC '+type(e).__name__+str(e)[:120]
                            if o!='OK vol ok mesh ok': print(nm,site,verb,up,r,'turned' if pose else 'upright',o,flush=True)
                            else: bad+=1
    print('fine:',bad)
