from lib import *
import hashlib
from collections import Counter
"""Third look: poses the lane was not asked about. Each cell reads volume by
inclusion-exclusion, the names' ties, and pieces that carry a whole name."""
scenes={}
UP=lambda x,z,a=0,s=1:axes_at((x,0,z),(math.cos(math.radians(a))*s,0,math.sin(math.radians(a))),(-math.sin(math.radians(a))*s,0,math.cos(math.radians(a))))
def tidy(e): return re.sub(r'\s+',' ',str(e))[:300]
def mesh_of(ev,n):
    """name -> [measure, ...] for faces (area) and edges (length)"""
    out={}
    for p in NodePick.build_all(ev,n,TOLM*m):
        me=p.mesh; P=[tuple(c.meters for c in x) for x in me.positions]
        for i,nm in enumerate(p.patch_names(ev)):
            s=0
            for a,b,c in me.patch(i):
                A,B,C=P[a],P[b],P[c]; u=[B[k]-A[k] for k in range(3)]; w=[C[k]-A[k] for k in range(3)]
                s+=math.sqrt((u[1]*w[2]-u[2]*w[1])**2+(u[2]*w[0]-u[0]*w[2])**2+(u[0]*w[1]-u[1]*w[0])**2)/2
            out.setdefault(str(nm),[]).append(s)
        for nm,bd in zip(p.boundary_names(ev),me.boundaries):
            out.setdefault(str(nm),[]).append(sum(math.dist(P[a],P[b]) for a,b in zip(bd,bd[1:])))
    return out
TOLM=.002
import json as J
def whole_names(up,ns):
    """edges and faces whose name says 'the whole of that one' and are not:
    short (an edge of another length than it names), sib (beside a qualified piece)"""
    short=[];sib=[];bare={};qual=set()
    for k,xs in ns.items():
        n=J.loads(k); p=n['path']; f=p[0]
        if 'From' in f:
            of=J.dumps(f['From']['of'],separators=(',',':'))
            if len(p)==1:
                bare[(n['kind'],of)]=k
                if n['kind']=='Edge' and of in up and abs(sum(up[of])-xs[0])>.01*max(xs[0],.05): short.append((round(sum(up[of]),3),[round(x,3) for x in xs],re.sub(r'\d+:[0-9a-f]{16}','H',of)[-160:]))
            else: qual.add((n['kind'],of))
        elif 'SplitFragment' in f: qual.add((n['kind'],J.dumps(f['SplitFragment']['parent'],separators=(',',':'))))
    for q in bare:
        if q in qual: sib.append(re.sub(r'\d+:[0-9a-f]{16}','H',q[1])[-160:])
    return short,sib
def case(name,mk,k,op='U',seq=None):
    """mk(d)->(A,B); all of U,S,X and the reversed subtract; k scale"""
    def g():
        if os.environ.get('EPS') : pass
        d=Doc(); a,b=mk(d)
        if os.environ.get('EPS'): d.apply(DocEdit.set_tolerance(float(os.environ['EPS'])))
        ops={'A':a,'B':b,'U':U(d,a,b),'V':U(d,b,a),'S':S(d,a,b),'R':S(d,b,a),'X':X(d,a,b)}
        ev=evaluate(d); out={}; vol={}
        for q,n in ops.items():
            if not ev.succeeded(n):
                try: ev.value(n)
                except Exception as e: out[q]='ERR '+tidy(e)[-210:]
                continue
            v=ev.value(n)
            try: body=v.body()
            except Exception as e: out[q]='NOBODY '+tidy(e); continue
            if body is None: vol[q]=0.; out[q]='empty'; continue
            try: body.validate(); ok=''
            except Exception as e: ok='INVALID '+tidy(e)
            mp=body.mass_properties(Settle.resolution(1e-5*k**3*m).within(65536.)).met()
            vol[q]=float(repr(mp.volume).split('[')[-1].split(',')[0].strip(' ()]')) if '[' in repr(mp.volume) else mp.volume
            ns=mesh_of(ev,n); sh,sb=whole_names({} if q in 'AB' else {**mesh_of(ev,a),**mesh_of(ev,b)},ns)
            out[q]=dict(f=len(ev.all_faces(n)),e=len(ev.all_edges(n)),v=len(ev.all_vertices(n)),tied=sum(len(x)>1 for x in ns.values()),**({'bad':ok} if ok else {}),**({'short':sh} if sh else {}),**({'sib':sb} if sb else {}))
        out['vol']={q:repr(x)[:40] for q,x in vol.items()}
        return out
    scenes[name]=g
# a ring lying in, and just off, the plane of a cylinder's end
for s in (0,40,180):
    case(f'endflat_s{s}',lambda d,s=s:(cyl(d,1,2),ring(d,.6,.2,0,axes_at((1,0,2),(math.cos(math.radians(s)),math.sin(math.radians(s)),0),(-math.sin(math.radians(s)),math.cos(math.radians(s)),0)))),1)
    case(f'enddown_s{s}',lambda d,s=s:(cyl(d,1,2),ring(d,.6,.2,0,axes_at((1,0,1.8),(math.cos(math.radians(s)),math.sin(math.radians(s)),0),(-math.sin(math.radians(s)),math.cos(math.radians(s)),0)))),1)
    case(f'endup_s{s}',lambda d,s=s:(cyl(d,1,2),ring(d,.6,.2,0,UP(1,2,s))),1)
    case(f'enduptop_s{s}',lambda d,s=s:(cyl(d,1,2),ring(d,.6,.2,0,UP(1,1.4,s))),1)
    # tangent to the wall from inside: lying flat (a whole circle), and upright (two points, one point)
    case(f'inflat_s{s}',lambda d,s=s:(cyl(d,1,2),ring(d,.7,.3,0,axes_at((0,0,1),(math.cos(math.radians(s)),math.sin(math.radians(s)),0),(-math.sin(math.radians(s)),math.cos(math.radians(s)),0)))),1)
    case(f'inup_s{s}',lambda d,s=s:(cyl(d,1,2),ring(d,.5,.2,0,UP(.3,1,s))),1)
    case(f'nearup_s{s}',lambda d,s=s:(cyl(d,1,2),ring(d,.5,.2,0,UP(.301,1,s))),1)
    # through both walls, and a big ring round
    case(f'both_s{s}',lambda d,s=s:(cyl(d,1,2),ring(d,1.1,.2,0,UP(0,1,s))),1)
    case(f'tilt_s{s}',lambda d,s=s:(cyl(d,1,2),ring(d,.6,.2,0,axes_at((1,.13,1),(math.cos(math.radians(s)),math.sin(math.radians(s))*.6,math.sin(math.radians(s))*.8),(-math.sin(math.radians(s)),math.cos(math.radians(s))*.6,math.cos(math.radians(s))*.8)))),1)
    case(f'tube_s{s}',lambda d,s=s:(S(d,cyl(d,1,2),cyl(d,.8,3,slid(0,0,.3))),ring(d,.6,.12,0,UP(1,1.1,s))),1)
    case(f'sph_s{s}',lambda d,s=s:(placed(d,d.insert(Node.sphere(L(1)))) if hasattr(Node,'sphere') else cyl(d,1,1),ring(d,.6,.12,0,UP(1,0,s))),1)
# two rings
for s,q in ((0,0),(0,180),(40,75)):
    two=lambda d,s,q,z=1.45:(ring(d,.5,.12,0,UP(1,.7,s)),ring(d,.5,.12,0,UP(1,z,q)))
    case(f'2rings_apart_{s}_{q}',lambda d,s=s,q=q:((lambda r:(U(d,cyl(d,1,2.4),r[0]),r[1]))(two(d,s,q,1.95))),1)
    case(f'2rings_cross_{s}_{q}',lambda d,s=s,q=q:((lambda r:(U(d,cyl(d,1,2.4),r[0]),r[1]))(two(d,s,q))),1)
    case(f'2rings_same_{s}_{q}',lambda d,s=s,q=q:((lambda r:(U(d,cyl(d,1,2.4),r[0]),r[1]))(two(d,s,q,.7))),1)
    case(f'2rings_opp_{s}_{q}',lambda d,s=s,q=q:(U(d,cyl(d,1,2.4),ring(d,.5,.12,0,UP(1,1.1,s))),ring(d,.5,.12,0,UP(-1,1.1,q))),1)
    case(f'2rings_link_{s}_{q}',lambda d,s=s,q=q:(U(d,cyl(d,1,2.4),ring(d,.5,.12,0,UP(1,1.1,s))),ring(d,.5,.12,0,rot(q,(1.6,0,1.1)))),1)
# cut, split, union after the merge
for s in (0,30,180):
    mug_=lambda d,s=s:U(d,cyl(d,1,2),ring(d,.6,.2,0,UP(1,1,s)))
    for nm,t in {'seamcut':lambda d:box(d,(1.2,1.5),(-.5,.5),(1.3,2.5)),'halfz':lambda d:box(d,(-3,3),(-3,3),(1.,4)),'halfz2':lambda d:box(d,(-3,3),(-3,3),(1.07,4)),'halfy':lambda d:box(d,(-3,3),(.05,3),(-1,4)),'bead':lambda d:box(d,(1.45,1.9),(-.12,.13),(.9,1.12)),
                 'slab':lambda d:box(d,(1.3,3),(-.1,.09),(-1,4)),'bore':lambda d:cyl(d,.5,4,slid(0,0,-1)),'ringoff':lambda d:box(d,(1.05,3),(-1,1),(-1,4)),'core':lambda d:cyl(d,1.3,4,slid(0,0,-1))}.items():
        case(f'then_{nm}_s{s}',lambda d,t=t,m_=mug_:(m_(d),t(d)),1)
