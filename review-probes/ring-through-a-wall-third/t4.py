from t1 import *
from n1 import col,az
"""A second operation inside a patch of wall whose pieces met round a vertex:
the first operation takes a patch off two stacked collars at the joint, where the
seams end. The torus's such cap is held back; the cylinder's glues."""
scenes={}
def one(name,mk):
    def g():
        d=Doc(); s0=mk(d); 
        if os.environ.get('EPS'): d.apply(DocEdit.set_tolerance(float(os.environ['EPS'])))
        ev=evaluate(d); out={}
        for q,n in s0.items():
            if not ev.succeeded(n):
                try: ev.value(n)
                except Exception as e: out[q]='ERR '+tidy(e)[-230:]
                continue
            b=ev.value(n).body()
            if b is None: out[q]='empty'; continue
            try: b.validate(); ok=''
            except Exception as e: ok='INVALID '+tidy(e)
            ns=mesh_of(ev,n)
            out[q]=dict(f=len(ev.all_faces(n)),e=len(ev.all_edges(n)),v=len(ev.all_vertices(n)),tied=sum(len(x)>1 for x in ns.values()),vol=repr(b.mass_properties(Settle.resolution(1e-5*m).within(65536.)).met().volume)[:14],ok=ok)
        return out
    scenes[name]=g
for a,b in ((0,0),(0,90),(0,40),(90,90)):
    st=lambda d,a=a,b=b:U(d,col(d,a,0),col(d,b,2))
    peg=lambda d,r=.4,x0=.2,l=2:cyl(d,r,l,axes_at((x0,2,0),(0,1,0),(0,0,1)))   # along +x at the joint
    def mk(d,st=st):
        s=st(d); p=X(d,s,peg(d)); k=S(d,s,peg(d)); blk=X(d,s,box(d,(.5,3),(1.6,2.5),(-.4,.45)))
        r={'patch':p,'hole':k,'bpatch':blk}
        T={'rod':cyl(d,.1,4,axes_at((-1,2,0),(0,1,0),(0,0,1))),'sq':box(d,(-1,3),(1.93,2.08),(-.06,.09)),'dent':box(d,(.95,3),(1.93,2.08),(-.06,.09)),'half':box(d,(-1,3),(1.98,5),(-2,2)),'shave':box(d,(.99,3),(0,5),(-2,2)),
           'ring':ring(d,.12,.04,0,axes_at((1,2,0),(1,0,0),(0,1,0))),'flatring':ring(d,.12,.04,0,axes_at((1,2,0),(0,1,0),(0,0,1))),'off':cyl(d,.1,4,axes_at((-1,2.15,.1),(0,1,0),(0,0,1)))}
        for q,t in T.items():
            for pn,pp in (('p',p),('b',blk)):
                r[f'{pn}_{q}_S']=S(d,pp,t); r[f'{pn}_{q}_U']=U(d,pp,t); r[f'{pn}_{q}_X']=X(d,pp,t)
        return r
    one(f'stack_{a}_{b}',mk)
