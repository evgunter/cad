#!/usr/bin/env python3
"""refit.py in out EDGES WALK
Print edges of a STEP file as cubic splines through points of their own curve.
EDGES: 'all' or comma list of indices among the CIRCLE/ELLIPSE/LINE edges, or
'circle'/'ellipse'/'line'. WALK: stops in arc of the edge, ';'-separated, each
'<fraction>+<offset>' (radians on a conic, metres on a line)."""
import sys,re,numpy as np,math,os
ST=float(os.environ.get("STEP","0.012"))
src,dst,which,walk=sys.argv[1:5]
t=open(src).read(); lines=t.split('\n')
ent={}
for i,l in enumerate(lines):
    m=re.match(r'#(\d+)\s*=\s*(\w+)\s*\((.*)\);\s*$',l)
    if m: ent[int(m[1])]=(m[2],m[3],i)
refs=lambda s:[int(x) for x in re.findall(r'#(\d+)',s)]
def nums(i): return np.array([float(x) for x in re.search(r'\(([^()]*)\)\s*$',ent[i][1])[1].split(',')])
def place(i):
    r=refs(ent[i][1]); o,z=nums(r[0]),nums(r[1]); x=nums(r[2]) if len(r)>2 else np.array([1.,0,0])
    z/=np.linalg.norm(z); x=x-z*(x@z); x/=np.linalg.norm(x); return o,x,np.cross(z,x)
def vert(i): return nums(refs(ent[i][1])[0])
stops=[]
for s in walk.split(';'):
    m=re.match(r'^([\d.]+)(.*)$',s.strip()); stops.append((float(m[1]),float(m[2] or 0)))
def dense(st,step):
    ts=[st[0]]
    for a,b in zip(st,st[1:]):
        L=abs(b-a); d=[]; x=min(L/4,2e-6 if len(st)>2 else step); at=0.
        while at+x<L/2: at+=x; d.append(at); x=min(x*1.4,step)
        s=math.copysign(1,b-a)
        ts+= [a+s*q for q in d]+[(a+b)/2]+[b-s*q for q in d[::-1]]+[b]
    o=[ts[0]]
    for v in ts[1:]:
        if abs(v-o[-1])>1e-9: o.append(v)
    return np.array(o)
def spline(P):
    d=np.r_[0,np.cumsum(np.linalg.norm(np.diff(P,axis=0),axis=1))]; d/=d[-1]
    n=len(P); k=np.r_[[0]*4,d[2:-2],[1]*4]
    A=np.zeros((n,n))
    for r,u in enumerate(d):
        s=min(max(np.searchsorted(k,u,'right')-1,3),n-1)
        N=[1.]
        for p in range(1,4):
            M=[0.]*(p+1)
            for j in range(p):
                i=s-p+1+j; w=N[j]/(k[i+p]-k[i]); M[j]+=w*(k[i+p]-u); M[j+1]+=w*(u-k[i])
            N=M
        A[r,s-3:s+1]=N
    C=np.linalg.solve(A,P); C[0]=P[0]; C[-1]=P[-1]; return k,C
nid=max(ent)+1000; add={}; idx=-1; done=0
for i,(k,a,ln) in sorted(ent.items()):
    if k!='EDGE_CURVE': continue
    r=refs(a); c=r[2]; cur=c
    ck,ca,cl=ent[cur]
    if ck in('SURFACE_CURVE','SEAM_CURVE'): cur=refs(ca)[0]; ck,ca,cl=ent[cur]
    if ck not in('CIRCLE','ELLIPSE','LINE') and not(ck=='B_SPLINE_CURVE_WITH_KNOTS' and 'SPL' in os.environ): continue
    idx+=1
    kind='spline' if ck.startswith('B_SPL') else ck.lower()
    if '--list' in sys.argv: print(idx,i,kind,'closed' if r[0]==r[1] else 'open',ca)
    if not(which=='all' or which==kind or str(idx) in which.split(',')): continue
    A,B=vert(r[0]),vert(r[1]); fwd=a.rstrip().endswith('.T.')
    if ck.startswith('B_SPL'):
        mm=re.match(r"'', (\d+), \(([^)]*)\), [^(]*\(([^)]*)\), \(([^)]*)\)",ca); dg=int(mm[1]); C0=np.array([nums(j) for j in refs(mm[2])]); mu=[int(v) for v in mm[3].split(',')]; kv=np.repeat([float(v) for v in mm[4].split(',')],mu)
        def ev(u):
            s=min(max(np.searchsorted(kv,u,'right')-1,dg),len(C0)-1); d=[C0[j+s-dg].copy() for j in range(dg+1)]
            for r_ in range(1,dg+1):
                for j in range(dg,r_-1,-1):
                    a_=(u-kv[j+s-dg])/(kv[j+1+s-r_]-kv[j+s-dg]); d[j]=(1-a_)*d[j-1]+a_*d[j]
            return d[dg]
        us=np.linspace(kv[0],kv[-1],4001); Q=np.array([ev(u) for u in us]); cl=np.r_[0,np.cumsum(np.linalg.norm(np.diff(Q,axis=0),axis=1))]; L=cl[-1]
        f=lambda q:np.array([ev(np.interp(v,cl,us)) for v in q]); step=ST
    elif ck=='LINE':
        L=np.linalg.norm(B-A); D=(B-A)/L; f=lambda s:A+np.outer(s,D); step=L/60
        if not fwd: continue
    else:
        o,x,y=place(refs(ca)[0]); R=[float(q) for q in re.findall(r',\s*([-\d.eE+]+)',ca[ca.rindex('#'):])]
        R=(R[0],R[-1])
        ang=lambda p: math.atan2((p-o)@y/R[1],(p-o)@x/R[0])
        a0,a1=ang(A),ang(B); s=1 if fwd else -1
        L=(s*(a1-a0))%(2*math.pi)
        if r[0]==r[1] or L<1e-9: L=2*math.pi
        f=lambda q:o+np.outer(R[0]*np.cos(a0+s*q),x)+np.outer(R[1]*np.sin(a0+s*q),y); step=ST
    q=dense([u*L+v for u,v in stops],step)
    kn,C=spline(f(q)); pts=[]
    out=[]
    for p in C: out.append("#%d = CARTESIAN_POINT('', (%r, %r, %r));"%((nid,)+tuple(float(v) for v in p))); pts.append('#%d'%nid); nid+=1
    vs=[0.0]+[float(v) for v in kn[4:-4]]+[1.0]; ms=[4]+[1]*(len(vs)-2)+[4]
    out.append("#%d = B_SPLINE_CURVE_WITH_KNOTS('', 3, (%s), .UNSPECIFIED., .U., .U., (%s), (%s), .UNSPECIFIED.);"%(nid,', '.join(pts),', '.join(map(str,ms)),', '.join(repr(v) for v in vs)))
    add.setdefault(ln,[]).extend(out)
    new=a[:a.rindex('#')]+'#%d, .T.'%nid; nid+=1
    lines[ln]='#%d = EDGE_CURVE(%s);'%(i,new); done+=1
out=[]
for i,l in enumerate(lines): out+=add.get(i,[]); out.append(l)
if '--list' not in sys.argv: open(dst,'w').write('\n'.join(out))
print('refit',done)
