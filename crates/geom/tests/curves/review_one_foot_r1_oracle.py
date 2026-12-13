import sys, struct
from fractions import Fraction as F
def fx(h): return F(struct.unpack('>d', bytes.fromhex(h))[0])
def fl(h): return struct.unpack('>d', bytes.fromhex(h))[0]
def padd(a,b):
    n=max(len(a),len(b)); return [(a[i] if i<len(a) else 0)+(b[i] if i<len(b) else 0) for i in range(n)]
def pscale(a,c): return [x*c for x in a]
def pmul(a,b):
    r=[F(0)]*(len(a)+len(b)-1)
    for i,x in enumerate(a):
        for j,y in enumerate(b): r[i+j]+=x*y
    return r
def pder(a): return [a[i]*i for i in range(1,len(a))] or [F(0)]
def pev(a,t):
    r=F(0)
    for c in reversed(a): r=r*t+c
    return r
def trim(a):
    a=list(a)
    while len(a)>1 and a[-1]==0: a.pop()
    return a
def prem(a,b):
    a=trim(a); b=trim(b)
    while len(a)>=len(b) and any(a):
        c=a[-1]/b[-1]; s=len(a)-len(b)
        for i,y in enumerate(b): a[i+s]-=c*y
        a.pop()
        if not a: a=[F(0)]; break
    return trim(a)
def sturm(p):
    seq=[trim(p),trim(pder(p))]
    while True:
        r=prem(seq[-2],seq[-1])
        if not any(r): break
        seq.append([-x for x in r])
    return seq
def sc(seq,t):
    s=[pev(p,t) for p in seq]; s=[x for x in s if x!=0]
    return sum(1 for i in range(len(s)-1) if (s[i]>0)!=(s[i+1]>0))
def roots(p,lo,hi,tol):
    seq=sturm(p); out=[]
    def rec(a,b,na,nb):
        if na-nb==0: return
        if na-nb==1 and b-a<tol: out.append((a,b)); return
        if b-a < tol/ (2**40): out.append((a,b)); return  # multiple/very close
        m=(a+b)/2
        while pev(p,m)==0: m+= (b-a)/1024/3
        nm=sc(seq,m); rec(a,m,na,nm); rec(m,b,nm,nb)
    rec(lo,hi,sc(seq,lo),sc(seq,hi)); return out
B=[[F(1),F(-2),F(1)],[F(0),F(2),F(-2)],[F(0),F(0),F(1)]]
ZERO=1e-9
worst=0
for line in open(sys.argv[1]):
    if not line.startswith('CASE|'): continue
    _,name,nums,speed,f64r,ivr=line.strip().split('|')
    n=[fx(h) for h in nums.split()]
    P=[(n[0],n[1]),(n[2],n[3]),(n[4],n[5])]; w=n[6:9]; q=n[9:11]
    speed=fl(speed)
    W=[F(0)]; N=[[F(0)],[F(0)]]
    for i in range(3):
        W=padd(W,pscale(B[i],w[i]))
        for k in range(2): N[k]=padd(N[k],pscale(B[i],w[i]*P[i][k]))
    G=[F(0)]
    for k in range(2):
        a=padd(pmul(pder(N[k]),W),pscale(pmul(N[k],pder(W)),-1))
        b=padd(pscale(W,q[k]),pscale(N[k],-1))
        G=padd(G,pmul(a,b))
    rs=roots(G,F(0),F(1),F(1,2**90))
    rmid=[float((a+b)/2) for a,b in rs]
    for label,res in (('f64',f64r),('ivl',ivr)):
        parts=res.split()
        if parts[0]!='root':
            print(f"{label:3} {name}: {res}  roots={rmid}"); continue
        c,a,b,reach=[fl(h) for h in parts[1:]]
        A,Bq=F(a),F(b)
        inside=[r for r in rs if r[1]>=A and r[0]<=Bq]
        ga,gb=pev(G,A),pev(G,Bq)
        exact_change=(ga>0)!=(gb>0)
        # nearest root to candidate
        near=min(rs,key=lambda r:abs((r[0]+r[1])/2-F(c)))
        nm=(near[0]+near[1])/2
        out=max(A-nm,nm-Bq,F(0))
        outm=float(out)*speed
        flag='OUTSIDE' if not inside else ('ok' if len(inside)==1 else f'{len(inside)} roots')
        if label=='f64': worst=max(worst,outm/ZERO)
        print(f"{label:3} {flag:8} {name}: width={b-a:.2e} reach={reach:.2e}m exact_sign_change={exact_change} nearest_root_outside_by={float(out):.3e} param = {outm:.3e} m = {outm/ZERO:.3g} zeros; nroots[0,1]={len(rs)}")
print("worst f64 outside, in band zeros (1e-9):",worst)
