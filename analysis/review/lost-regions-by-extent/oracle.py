"""Exact oracle for N2 Borders on voxel bodies. Members = unions of integer boxes.
Independent of the kernel: finished body from voxels, member faces = connected coplanar squares."""
from collections import defaultdict
def comps(sq, corner):
    sq=set(sq); out=[]
    while sq:
        st=[sq.pop()]; c=set(st)
        while st:
            a,b=st.pop()
            for da in(-1,0,1):
                for db in(-1,0,1):
                    if (da,db)==(0,0) or (not corner and da and db): continue
                    q=(a+da,b+db)
                    if q in sq: sq.remove(q); c.add(q); st.append(q)
        out.append(frozenset(c))
    return out
AX=[(1,2),(0,2),(0,1)]
def faces(vox):
    """(axis,sign,coord)-> list of components of squares; sign + outward."""
    pl=defaultdict(set)
    for v in vox:
        for ax in range(3):
            for s in(1,-1):
                w=list(v); w[ax]+=s
                if tuple(w) not in vox:
                    pl[(ax,s,v[ax]+(s>0))].add(tuple(v[i] for i in AX[ax]))
    return {k:comps(v,False) for k,v in pl.items()}
def boxvox(bs):
    out=set()
    for x0,x1,y0,y1,z0,z1 in bs:
        out|={(x,y,z) for x in range(x0,x1) for y in range(y0,y1) for z in range(z0,z1)}
    return frozenset(out)
def manifold(vox):
    # no edge shared by exactly two diagonal voxels, no vertex pinch
    pts={(x+dx,y+dy,z+dz) for x,y,z in vox for dx in(0,1) for dy in(0,1) for dz in(0,1)}
    for (x,y,z) in pts:
        occ=[(a,b,c) for a in(0,1) for b in(0,1) for c in(0,1) if (x-a,y-b,z-c) in vox]
        if len(occ) in(0,8): continue
        def conn(s):
            s=set(s); st=[s.pop()]
            while st:
                p=st.pop()
                for i in range(3):
                    q=list(p); q[i]^=1; q=tuple(q)
                    if q in s: s.remove(q); st.append(q)
            return not s
        if not conn(occ) or not conn({(a,b,c) for a in(0,1) for b in(0,1) for c in(0,1)}-set(occ)): return False
    return True
CROSS=[0]
PLAN=None  # (a,b,c,d): (x,y)->(a x+b y, c x+d y)
def tmap(x,y,z):
    if PLAN is None: return (x,y,z)
    a,b,c,d=PLAN; return (a*x+b*y,c*x+d*y,z)
def plab(ax,c):
    if PLAN is None or ax==2: return f"{'xyz'[ax]}={c:.3f}"
    import math
    p=[tmap(*(c if i==ax else t if i==1-ax else 0 for i in range(3))) for t in (0,1)]
    dx,dy=p[1][0]-p[0][0],p[1][1]-p[0][1]; n=math.hypot(dx,dy); nx,ny=-dy/n,dx/n; d=nx*p[0][0]+ny*p[0][1]
    if abs(abs(nx)-1)<1e-9: return f"x={p[0][0]:.3f}"
    if abs(abs(ny)-1)<1e-9: return f"y={p[0][1]:.3f}"
    if nx<0: nx,ny,d=-nx,-ny,-d
    return "s[%.3f %.3f %.3f]"%(nx+0.0,ny+0.0,d+0.0)
def table(members,e):
    V={k:boxvox(b) for k,b in members.items()}
    r=node(e,V)
    if r is None: return None
    rows=[]
    for (k,q),n in r[1]:
        ax,sg,c=k; i,j=AX[ax]; pts=[]
        for u,v in q:
            for du in (0,1):
                for dv in (0,1):
                    t=[0]*3; t[ax]=c; t[i]=u+du; t[j]=v+dv; pts.append(tmap(*t))
        f=lambda v:(lambda r:'%g'%(r+0.0))(round(v,2))
        rows.append("  [%s %s %s..%s %s %s] %s"%(*(f(min(p[k] for p in pts)) for k in range(3)),*(f(max(p[k] for p in pts)) for k in range(3)),'+'.join(n)))
    return sorted(rows)
def node(e,V):
    """(voxels, [((plane,squares),[constituent names])]) of a recipe node: each op reads its direct operands."""
    if isinstance(e,str):
        return V[e],[((k,q),[f"{e}:{plab(k[0],k[2])}"]) for k,cs in faces(V[e]).items() for q in cs]
    op,*k=e
    if op=='D' and len(k)>2: return node(('D',('D',*k[:-1]),k[-1]),V)
    r=[node(x,V) for x in k]
    if None in r: return None
    body=r[0][0]
    for w,_ in r[1:]: body=body|w if op=='U' else body&w if op=='I' else body-w
    if not body or not manifold(body): return None
    mf=[]; nm=[]
    for i,(_,fs) in enumerate(r):
        sg=-1 if op in 'DM' and i else 1
        for (kk,q),n in fs: mf.append((i,(kk[0],sg*kk[1],kk[2]),q)); nm.append(n)
    F=faces(body); pieces=[(k,q) for k,cs in F.items() for q in cs]
    holds=[[i for i,(m,k2,rr) in enumerate(mf) if k2==k and rr&q] for k,q in pieces]
    base=lambda p: sorted(x for i in holds[p] for x in nm[i]) if len(holds[p])>1 else nm[holds[p][0]]
    par=list(range(len(mf)))
    def root(i):
        while par[i]!=i: i=par[i]
        return i
    grp=defaultdict(list)
    for h in holds:
        assert h
        for i in h[1:]: par[root(i)]=root(h[0])
    for p,h in enumerate(holds): grp[root(h[0])].append(p)
    where={(k,s):p for p,(k,q) in enumerate(pieces) for s in q}
    walls=defaultdict(set)
    for g,ps in grp.items():
        if len(ps)<2: continue
        k=pieces[ps[0]][0]
        region=set().union(*(mf[i][2] for i in range(len(mf)) if root(i)==g))
        obs=comps(region-set().union(*(pieces[p][1] for p in ps)),True); of={s:i for i,o in enumerate(obs) for s in o}
        met=defaultdict(list)
        for p in ps:
            for a,b in pieces[p][1]:
                for d in((1,0),(-1,0),(0,1),(0,-1)):
                    n=(a+d[0],b+d[1])
                    if n in of: met[of[n]].append((p,across(body,k,(a,b),d,where)))
        for ob,l in met.items():
            if len({p for p,_ in l})>=2:
                for p in ps:
                    for a,b in pieces[p][1]:
                        for d in((1,0),(-1,0),(0,1),(0,-1)):
                            nn=(a+d[0],b+d[1])
                            if of.get(nn)==ob and not any((a,b) in mf[i][2] and nn in mf[i][2] for i in range(len(mf)) if root(i)==g): CROSS[0]+=1
                for p,w in l: walls[p].add(w)
    out=[]
    for p in range(len(pieces)):
        n=base(p)
        if walls[p]: n=['+'.join(n)+'{'+' '.join(sorted('+'.join(base(w)) for w in {tuple(holds[w]):w for w in walls[p]}.values()))+'}']
        out.append((pieces[p],n))
    return body,out
def across(body,k,s,d,where):
    ax,sg,c=k; i,j=AX[ax]
    v=[0]*3; v[ax]=c-(sg>0); v[i],v[j]=s   # solid voxel under the square
    n=[0]*3; n[i],n[j]=d
    da=i if d[0] else j; dd=d[0]+d[1]
    up=[0]*3; up[ax]=sg
    side=tuple(v[t]+n[t] for t in range(3)); above=tuple(side[t]+up[t] for t in range(3))
    if above in body: # concave: wall is face of `above` looking back
        kk=(da,-dd,(above[da] if dd>0 else above[da]+1)); w=above
    else:
        assert side not in body
        kk=(da,dd,(v[da]+1 if dd>0 else v[da])); w=tuple(v)
    return where[(kk,tuple(w[t] for t in AX[da]))]
