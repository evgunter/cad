"""ops.py: what comes after the patch: a cut, a drill, a shell, STEP out and in, a second blend, over seeds"""
from rp import *
import pncad
SH={'half':([(1,0,1.0),(-1,0,0)],.2),'lens':([(1,0,.5),(-1,0,.5)],.1),'pie':([(0,0,0),(1,0,.35),(math.cos(4*math.atan(.35)),math.sin(4*math.atan(.35)),0)],.12),'cres':([(1,0,1.4),(-1,0,-.4)],.12)}
def start(nm):
    V,r=SH[nm]; up=[i for i in range(len(V))]; s=dict(site='plate',V=V,r=r,up=up,mask=[True]*len(V),seed=1,pose=None,foot=[],t1=0,kind='x')
    x=[]; w=go(s,False,x); doc,n,ev,O=x[0]; orc.SG[0]=1; S,ch=chain(V,r); return doc,n,ev,O,ch,r
def stat(doc,n,mesh=True):
    ev=evaluate(doc)
    try: O=ev.value(n).body()
    except Exception as e: return None,re.sub(r'(refused )?at .*?: ','',str(e))[:170]
    try: O.validate_geometric(); v=vol(O)
    except Exception as e: return None,'INVALID '+str(e)[:150]
    try: q=meshcheck(O,.04,''); q='ok' if q!='OPEN' and not any(q[1:]) else 'MESH'+str(q)
    except Exception as e: q='NOMESH '+str(e)[:80]
    try: O.validate_pseudomanifold()
    except Exception as e: q+=' PM '+str(e)[:100]
    return v,q
def cutters(R,C,r):
    """a frame near the patch, whose z is any way"""
    g=lambda:tuple(R.gauss(0,1) for _ in range(3)); o=(C.real+R.uniform(-.8,.8)*r,C.imag+R.uniform(-.8,.8)*r,1-r+R.uniform(-.7,.7)*r)
    return placing.axes_at(o,g(),g())
def job(a):
    nm,sd=a; R=random.Random(sd); out=[]
    try:
        doc,n,ev,O,ch,r=start(nm); v0=vol(O); C=ch[-1].P[0]; mv=lambda t,fr,on: doc.place(t,doc.space(on),Placed.unmated(placing.moves(doc,fr)))
        for what in('slab','drill','small ball bore'):
            fr=cutters(R,C,r); 
            def tool():
                if what=='slab': return doc.insert(Node.extrude(doc.insert(Node.polygon([(Formula.length_in(x,m),Formula.length_in(y,m)) for x,y in((-9,-9),(9,-9),(9,9),(-9,9))])),L(9)))
                return cyl(doc,(.25 if what=='drill' else .6)*r,3)
            t1=mv(tool(),fr,n); a_=sub(doc,n,t1); b_=doc.insert(Node.intersect([n,mv(tool(),fr,n)])); va,qa=stat(doc,a_); vb,qb=stat(doc,b_)
            res='ok' if va is not None and vb is not None and abs(va+vb-v0)<2e-6 else 'SUM %s %s %s'%(va,vb,v0) if va is not None and vb is not None else 'REF '+str(qa if va is None else qb)
            out.append((nm,sd,what,res,qa,qb))
    except Exception as e: out.append((nm,sd,'?','EXC '+type(e).__name__+str(e)[:150],'',''))
    return out
if __name__=='__main__':
    with X(1) as x:
        c=collections.Counter(); ex={}
        for q in x.map(job,[(k,s) for s in range(int(sys.argv[1]),int(sys.argv[2])) for k in SH]):
            print([(z[2],z[3][:60],str(z[4])[:60],str(z[5])[:60]) for z in q],flush=True)
            for nm,sd,w,res,qa,qb in q: k=(w,re.sub(r'-?\d[\d.e-]*','#',res)[:150],re.sub(r'-?\d[\d.e-]*','#',str(qa))[:90] if res=='ok' else '',re.sub(r'-?\d[\d.e-]*','#',str(qb))[:90] if res=='ok' else ''); c[k]+=1; ex.setdefault(k,[]).append((nm,sd))
    for k,n in sorted(c.items()): print(n,*k,ex[k][:3])
