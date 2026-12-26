"""sites.py <seed> <n> <jobs> <out>: a pocket's mouth and floor and a boss's foot; the bit a blind hole, a void, or a cube afloat in what a band fills"""
import run,orc,two,genb
from run import *
from two import Ex,outl
from concurrent.futures import ProcessPoolExecutor as X
import cmath,math,random
def num(l): return float(re.search(r'-?[\d.]+(e-?\d+)?',str(l))[0])
def rim(ev,b):
    out=[]
    for e in ev.all_edges(b):
        try: f=ev.edge_frame(b,e)
        except Exception: continue
        o=[num(c) for c in f.origin]; a=f.axis
        if abs(o[2]-1)>1e-9 or max(abs(o[0]),abs(o[1]))>3.9 and f.u_ref is None and (abs(a[0])>.999 or abs(a[1])>.999): continue
        if (abs(a[2])>.5)!=(f.u_ref is not None): continue
        if abs(a[2])<=.5 or f.u_ref is not None: out.append(e)
    return out
def gen(R):
    while True:
        site=R.choice(['mouth','floor','foot']); sg=1 if site=='floor' else -1
        V=[tuple(round(z,6) for z in v) for v in outl(R)]; r=R.uniform(.03,.35); verb=R.choice(['fillet','chamfer']); n=len(V)
        orc.SG[0]=sg
        try:
            S,ch=chain(V,r); T=[abs(cmath.phase(tang(S[i],complex(*V[i][:2]))/tang(S[i-1],complex(*V[i][:2])))) for i in range(n)]
            if max(T)>2.95 or min(T)<.12 or ch[0].area()<.1: continue
            E0=Ex(ch[0])
            for _ in range(200):
                i=R.randrange(n); x=complex(*V[i][:2])+cmath.rect(r*R.uniform(.03,1.8),R.uniform(0,2*math.pi)); d=r*R.uniform(.05,.95); t1=(r-d) if verb=='chamfer' else r-math.sqrt(max(0,r*r-(r-d)**2))
                if sg*E0.dist(x)<.006 or t1<.004: continue
                D=sg*Ex(sect(V,S,ch,d)).dist(x)
                if abs(D)>.05 and R.random()<.8: continue
                a_=R.uniform(0,1.5); foot=[(round(w.real,6),round(w.imag,6)) for w in (x+cmath.rect(.0015,a_+math.pi/2*j) for j in range(4))]
                q=[sg*Ex(sect(V,S,ch,d)).dist(complex(*foot[j])*(1-f)+complex(*foot[(j+1)%4])*f) for j in range(4) for f in (0,.5)]
                lo=min(q); j='clear' if lo>.002 else 'crosses' if lo<-.002 else 'near'
                return dict(k=site,site=site,V=V,r=r,verb=verb,foot=foot,kind='float' if site!='mouth' else R.choice(['blind','blind','void']),t1=t1),j,lo
        except (ValueError,ZeroDivisionError,OverflowError): continue
def body(s,feat):
    doc=Doc(); site=s['site']; host=poly(doc,[(-4,-4),(4,-4),(4,4),(-4,4)],2.0 if site=='floor' else 1.0); t=doc.insert(Node.extrude(prof(doc,s['V']),L(2.0)))
    b=sub(doc,host,at(doc,t,host,z=1.0)) if site=='floor' else sub(doc,host,at(doc,t,host,z=.3)) if site=='mouth' else doc.insert(Node.union([host,at(doc,t,host,z=.5)]))
    if feat:
        f=s['foot']; t1=s['t1']
        if s['kind']=='float': b=doc.insert(Node.union([b,at(doc,poly(doc,f,.003),b,z=1+t1)]))
        elif s['kind']=='blind': b=sub(doc,b,at(doc,poly(doc,f,2-t1),b,z=-1))
        else: b=sub(doc,b,at(doc,poly(doc,f,.003),b,z=1-t1-.003))
    ev=evaluate(doc); B=ev.value(b).body(); B.validate(); return doc,b,ev,B,rim(ev,b)
def go(s,feat):
    doc,b,ev,B,E=body(s,feat)
    if len(E)!=len(s['V']): return 'EDGES%d/%d'%(len(E),len(s['V'])),None,None
    v0=vol(B); n=doc.insert((Node.fillet if s['verb']=='fillet' else Node.chamfer)(b,L(s['r']),E)); ev=evaluate(doc)
    try: O=ev.value(n).body()
    except Exception as e: return 'REF',re.sub(r'^\w+ \w+ failed: ','',str(e)),None
    O.validate(); q=meshcheck(O,.02,''); return 'OK',vol(O)-v0,'ok' if q!='OPEN' and not any(q[1:]) else str(q)
def job(sd):
    R=random.Random(sd); s,j,lo=gen(R); s['seed']=sd; r=s['r']
    try:
        S,ch=chain(s['V'],r); T=taken(s['V'],S,ch,r,s['verb'])*(1 if s['site']!='mouth' else 1)
        base=go(s,False)
        if base[0]!='OK': return s,j,lo,'BASE '+str(base[:2])[:260],T
        if abs(abs(base[1])-abs(T))>1e-6 or base[2]!='ok': return s,j,lo,'BASEVOL %s %s %s'%(base[1],T,base[2]),T
        w=go(s,True)
        if w[0]!='OK': return s,j,lo,w[0]+' '+str(w[1])[:330],T
        return s,j,lo,('OK' if abs(w[1]-base[1])<1e-6 else 'VOL %.8f %.8f'%(w[1],T))+('' if w[2]=='ok' else ' MESH '+w[2]),T
    except Exception as e: return s,'?',0,'EXC '+type(e).__name__+' '+str(e)[:260],0
if __name__=='__main__':
    a,n,j=map(int,sys.argv[1:4])
    with X(j) as x, open(sys.argv[4],'w') as f:
        for q in x.map(job,range(a,a+n)): f.write(repr(q)+'\n'); f.flush()
