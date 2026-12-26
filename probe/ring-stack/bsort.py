import numpy as np,collections
def rd(f):
    d={}
    for l in open(f):
        if not l.startswith('DUMP'): continue
        q=l.rstrip('\n').split(' | '); r=collections.defaultdict(list)
        for e in q[3:]:
            n,same,p=e.split(' ',2); r[n].append((same=='true',np.array([[float(x) for x in t.split(',')] for t in p.split(' ')])))
        d[q[0][5:]]=(q[1],int(q[2]),r)
    return d
T=2e-7
def same(p,q): return min(np.abs(p-q).max(),np.abs(p-q[::-1]).max())<T
def off(x,p):
    "distance of a point from a sampled edge, by the circle or line through the three samples about it"
    j=int(np.linalg.norm(p-x,axis=1).argmin())
    # past an end: the distance is to that end, not to the carrier run on
    if j==0 and (x-p[0])@(p[0]-p[1])>0: return np.linalg.norm(x-p[0])
    if j==len(p)-1 and (x-p[-1])@(p[-1]-p[-2])>0: return np.linalg.norm(x-p[-1])
    i=int(np.clip(j,1,len(p)-2)); a,b,c=p[i-1:i+2]
    u=c-a; n=np.cross(b-a,c-a)
    if np.linalg.norm(n)<1e-11*max(1e-9,u@u): 
        t=np.clip((x-a)@u/(u@u),0,1); return np.linalg.norm(x-a-t*u)
    ab=b-a; ac=u; ce=a+(np.cross(ac,np.cross(ac,ab)*-1)*0) # centre below
    ce=a+(np.cross(n,ab)*(ac@ac)+np.cross(ac,n)*(ab@ab))/(2*(n@n)); R=np.linalg.norm(a-ce); nn=n/np.linalg.norm(n)
    h=(x-ce)@nn; rr=np.linalg.norm(x-ce-h*nn); return np.hypot(h,rr-R)
def within(p,q): # every sample of p on edge q's extent
    return max(off(x,q) for x in p[::16])<5e-7
def vol(s):
    import re; return [float(v) for v in re.findall(r'-?\d+\.\d+(?:e-?\d+)?',s)]
A,B=rd('bored.main.dump'),rd('bored.stack.dump'); W=open('bored.want').read().split('\n')
DL=0; C=collections.Counter(); no=[]; dv=0; vs=0
for k in W:
    if k not in A or k not in B: C['missing']+=1; no.append((k,'missing')); continue
    (va,fa,ra),(vb,fb,rb)=A[k],B[k]
    M=[e for e in ra['R'] if not any(same(e[1],f[1]) for f in rb['R'])]; S=[e for e in rb['R'] if not any(same(e[1],f[1]) for f in ra['R'])]
    import sys
    if len(sys.argv)>1:
        PL=sys.argv[1]
        if PL=='same': S=[(f,M[[e[0] for e in M].index(True)][1]) if f else (f,e) for f,e in S]
        if PL=='shift': S=[(f,e+np.array([0,0,1e-5])) if f else (f,e) for f,e in S]
        if PL=='drop': S=[e for e in S if e[0]]+[e for e in S if not e[0]][1:]
        if PL=='short': 
            q=[e for e in S if not e[0]]; q[0]=(False,q[0][1][:120]); S=[e for e in S if e[0]]+q
    x,y=vol(va),vol(vb)
    if not x or not y: C['no volume']+=1; vs+=1
    else: dv=max(dv,max(abs(p-q) for p,q in zip(x,y)))
    why=[]
    # an edge with one face on both sides: a seam piece. It must lie on an operand's own such edge.
    ms,ss=[e[1] for e in M if e[0]],[e[1] for e in S if e[0]]
    seams=[e[1] for n in'AB' for e in ra[n]]
    if len(ms)!=1 or len(ss)!=1: why.append(f'seam pieces {len(ms)} against {len(ss)}')
    for p in ms+ss:
        if not any(within(p,q) for q in seams): why.append('a piece off the operands edges')
    if ms and ss and any(off(x,q)<5e-7 for q in ss for x in ms[0][4:-4]) or any(off(x,q)<5e-7 for q in ms for x in ss[0][4:-4]): why.append('the pieces overlap')
    # the rest: outlines equal as point sets
    mo,so=[e[1] for e in M if not e[0]],[e[1] for e in S if not e[0]]
    for P,Q in((mo,so),(so,mo)):
        for p in P:
            if any(min(off(x,q) for q in Q) >5e-7 if Q else True for x in p[::4]): why.append('outline differs')
    def ln(p):
        L=[np.linalg.norm(np.diff(p[::h],axis=0),axis=1).sum() for h in(1,2)]; return L[0]+(L[0]-L[1])/3 if len(p)%2 else L[0]
    dl=abs(sum(map(ln,mo))-sum(map(ln,so))); DL=max(DL,dl)
    if dl>1e-7: why.append('outline length')
    # the ends of the two pieces lie on the shared outline
    C['pieces %d/%d outline edges %d/%d'%(len(ms),len(ss),len(mo),len(so))]+=1
    if fa!=fb: why.append('faces')
    if why: no.append((k,why))
print(len(W),'operations; no:',len(no)); [print(n) for n in no[:3]]
for k,v in C.most_common(): print(v,k)
print('greatest length difference',DL); print('greatest volume difference',dv,'; example',A[W[0]][0][:200] if W[0] in A else '')
