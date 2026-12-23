import pickle,sys,random;D='/tmp/selection-form-A/';sys.path.insert(0,D);import ref
from flint import arb
R=pickle.load(open(D+'ref_102.pkl','rb')); U=1.1e-16
def pert(P,k,seed,only=None):
    q=random.Random(seed);J=lambda x,m:arb(x)+arb(m*q.uniform(-1,1)); c,a,u,Rr,o,d,z,r=P; size=max(abs(x) for x in c+o)+Rr+(z if k==1 else 0)
    f=lambda n,x,m:[J(y,m) for y in x] if only in(None,n) else [arb(y) for y in x]
    return (f('c',c,U*size),f('a',a,U),f('u',u,U),J(Rr,U*size) if only in(None,'R') else arb(Rr),f('o',o,U*size),f('d',d,U),arb(z),[arb(x) for x in r]),size
def amp(P,k,n=6,only=None):
    s0=ref.shift(P,k); m=0
    for i in range(n):
        Q,size=pert(P,k,i,only); m=max(m,abs(ref.shift(Q,k)-s0)/(U*size))
    return m
b=[r for r in R if r[3][6]=='Z' and r[7]>r[0]+16*r[5]]
for r in b:
    P=ref.parse(r[6])[4]; print(r[4]/r[0],r[7]/r[0],'size',max(abs(x) for x in P[0]+P[4])+P[3],'R',P[3]); print(P)
    print('amplification',amp(P,0,20),{o:round(amp(P,0,8,o),1) for o in('c','a','u','R','o','d')})
A=[]
for r in R[:900:3]:
    P=ref.parse(r[6])[4]
    try:A.append((amp(P,r[2],3),r[7]/r[0]))
    except ValueError: pass
A.sort(); print('fold family amplification: median %.2g p90 %.2g p99 %.2g max %.2g'%(A[len(A)//2][0],A[int(.9*len(A))][0],A[int(.99*len(A))][0],A[-1][0]),'n',len(A)); print(A[-6:])
