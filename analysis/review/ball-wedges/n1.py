from lib import *
from itertools import permutations
from pncad import DocEdit
scenes={}
r2=math.sqrt(.5)
def az(a):
    a=math.radians(a); return (round(math.cos(a),15)+0.,0.,round(math.sin(a),15)+0.)
def col(d,a,y0,h=2,ri=0,r=1): return rev(d,[(ri,0),(r,0),(r,h),(ri,h)],axes_at((0,y0,0),az(a),(0,1,0)))
def con(d,a,y0,r0,r1,h=2,ri=0): return rev(d,[(ri,0),(r0,0),(r1,h),(ri,h)],axes_at((0,y0,0),az(a),(0,1,0)))
def where(d,n):
    """name (ordinals kept, digests dropped) -> place: vertices by position, faces by patch centroid and area, ties by sorted lists"""
    if os.environ.get("EPS"): d.apply(DocEdit.set_tolerance(float(os.environ["EPS"])))
    ev=evaluate(d)
    if not ev.succeeded(n):
        try: ev.value(n)
        except Exception as e: return None,re.sub(r'\s+',' ',str(e))
    out={}
    q=lambda s:re.sub(r'(\d+):[0-9a-f]{16}',r'\1',s)
    for v in ev.all_vertices(n):
        try: out[q(v)]=[tuple(round(c.meters,5)+0. for c in ev.vertex_position(n,v))]
        except Exception as e: out[q(v)]=['tie']
    np=NodePick.build_all(ev,n,.003*m)
    for p in np:
        me=p.mesh; P=[tuple(c.meters for c in x) for x in me.positions]
        for i,nm in enumerate(p.patch_names(ev)):
            s=[0.,0.,0.,0.]
            for a,b,c in me.patch(i):
                A,B,C=P[a],P[b],P[c]; u=[B[k]-A[k] for k in range(3)]; w=[C[k]-A[k] for k in range(3)]
                x=(u[1]*w[2]-u[2]*w[1],u[2]*w[0]-u[0]*w[2],u[0]*w[1]-u[1]*w[0]); ar=math.sqrt(sum(t*t for t in x))/2
                s[3]+=ar
                for k in range(3): s[k]+=ar*(A[k]+B[k]+C[k])/3
            out.setdefault(q(str(nm)),[]).append(tuple(round(s[k]/s[3],2)+0. for k in range(3))+(round(s[3],2),))
        for nm,bd in zip(p.boundary_names(ev),me.boundaries):
            L_=0;c=[0,0,0]
            for a,b in zip(bd,bd[1:]):
                l=math.dist(P[a],P[b]);L_+=l
                for k in range(3): c[k]+=l*(P[a][k]+P[b][k])/2
            out.setdefault(q(str(nm)),[]).append(tuple(round(c[k]/L_,2)+0. for k in range(3))+(round(L_,2),))
    return {k:sorted(v) for k,v in out.items()},None
def near(a,b): return len(a)==len(b) and all(x==y or (x!='tie' and y!='tie' and len(x)==len(y) and all(abs(s-t)<.035 for s,t in zip(x,y))) for x,y in zip(a,b))
def perm(name,mk,op='union',tools=False,limit=24):
    def g():
        res=[];errs={}
        k=len(mk(Doc()))
        for o in list(permutations(range(k)))[:limit]:
            d=Doc(); ms=mk(d); 
            if tools:
                if o[0]!=0: continue
                n=d.insert(Node.subtract(ms[0],[ms[i] for i in o[1:]]))
            else: n=d.insert(getattr(Node,op)([ms[i] for i in o]))
            w,e=where(d,n)
            if e: errs[''.join(map(str,o))]=e[e.find('failed'):][:170]
            else: res.append((o,w))
        out={'n':len(res)+len(errs),'built':len(res),'errs':len(errs)}
        if errs: out['e']=sorted(set(re.sub(r'\d+v\d+|[0-9a-f]{12}','#',x) for x in errs.values()))[:3]; out['eo']=list(errs)[:8]
        if res:
            w0=res[0][1]; bad=[];mv=[]
            for o,w in res[1:]:
                if set(w)!=set(w0): bad.append((o,len(set(w)^set(w0))))
                else:
                    z=[k for k in w0 if not near(w0[k],w[k])]
                    if z: mv.append((o,len(z),z[0][:200],w0[z[0]],w[z[0]]))
            out['cells']=sum(map(len,w0.values())); out['tied']=sum(len(v)>1 for v in w0.values()); out['ORDER_NAMES']=bad[:6]; out['ORDER_PLACES']=mv[:2]
        return out
    scenes[name]=g
R=lambda d,s=0,c=(0,0,0),R_=1.,r=.3: ring(d,R_,r,0,rot(s,c))
W1=lambda d:box(d,(-1.6,-.5),(-.45,.35),(-.5,.5))
W2=lambda d:box(d,(.5,1.6),(-.41,.37),(-.52,.47))
BE=lambda d:box(d,(.95,1.08),(-.1,.13),(.2,.42))
for s in (0,25):
    perm(f'P_RBW_s{s}',lambda d,s=s:[R(d,s),BE(d),W1(d)])
    perm(f'P_RBWW_s{s}',lambda d,s=s:[R(d,s),BE(d),W1(d),W2(d)])
    perm(f'P_sub_RBW_s{s}',lambda d,s=s:[R(d,s),BE(d),W1(d)],tools=True)
    perm(f'P_sub_RBWW_s{s}',lambda d,s=s:[R(d,s),BE(d),W1(d),W2(d)],tools=True)
    perm(f'P_2beads_s{s}',lambda d,s=s:[R(d,s),BE(d),box(d,(1.18,1.4),(-.08,.11),(-.1,.09)),W1(d)])
    perm(f'P_int_s{s}',lambda d,s=s:[R(d,s),box(d,(-2,.9),(-2,2),(-1,1)),box(d,(-.6,2),(-2,2),(-1,1))],op='intersect')
# two and three rings on one wall
WL=lambda d:box(d,(-1.6,-.5),(-.45,.35),(-.5,2.9))
perm('P_2rings_wall',lambda d:[R(d,0),R(d,40,(0,0,.9)),WL(d)])
perm('P_3rings_wall',lambda d:[R(d,0),R(d,40,(0,0,.9)),R(d,300,(0,0,1.9)),WL(d)],limit=12)
perm('P_linked',lambda d:[R(d,0),ring(d,1.,.3,0,axes_at((1.2,0,0),(0,0,1),(1,0,0))),W1(d)])
# collars, posts, slots, every order
K=lambda d,x0,y0,y1,z0=-.2,z1=.3:box(d,(x0,-.4) if x0<0 else (.4,x0),(y0,y1),(z0,z1))
for a,b in ((0,90),(90,0),(0,0),(0,180),(180,60)):
    perm(f'P_col_post_{a}_{b}',lambda d,a=a,b=b:[col(d,a,0),col(d,b,2),K(d,-2,1.5,5)])
    perm(f'P_col_2post_{a}_{b}',lambda d,a=a,b=b:[col(d,a,0),col(d,b,2),K(d,-2,1.5,5),K(d,2,-1,2.5)])
    perm(f'P_col3_{a}_{b}',lambda d,a=a,b=b:[col(d,a,0),col(d,b,2),col(d,30,4),K(d,-2,1.5,7)],limit=12)
    perm(f'P_cone_post_{a}_{b}',lambda d,a=a,b=b:[con(d,a,0,1.2,1.),con(d,b,2,1.,.8),box(d,(-2,0),(1.5,5),(0,2))])
    perm(f'P_conesub_{a}_{b}',lambda d,a=a,b=b:[con(d,a,0,1.2,1.),box(d,(-2,0),(1.5,5),(0,2)),box(d,(.3,2),(-1,.6),(-2,0))],tools=True)
