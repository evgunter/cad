"""A rational rim's vector area: main against the branch bit for bit, and both against exact polynomials."""
import sys, random, subprocess, collections
S='.'; sys.path.insert(0,S)
from oracle import *
import oracle
R=random.Random(int(sys.argv[1])); n=int(sys.argv[2]); cs=[]
for i in range(n):
    p=R.choice([1,2,3,5,7,9,11,12,12,13,14,16,20,24,29,32]); ns=R.randint(1,4)
    ks=sorted(R.random() for _ in range(ns-1)); kn=[0.0]*(p+1)+ks+[1.0]*(p+1); m=len(kn)-p-1
    size=R.choice([1,1,1,1e-4,1e4]); far=R.choice([0,0,100])*size; sp=R.choice([.0,.3,1,1.5])
    c=[(far+size*R.gauss(0,1),size*R.gauss(0,1),size*R.gauss(0,1),10**R.uniform(-sp,sp)) for _ in range(m)]
    t0,t1=(0.0,1.0) if R.random()<.5 else sorted((R.random(),R.random()))
    cs.append((p,kn,c,t0,t1))
inp="\n".join(" ".join([str(i),str(p),str(len(kn))]+[bits(x) for x in kn+[y for q in c for y in q]+[t0,t1]]) for i,(p,kn,c,t0,t1) in enumerate(cs))+"\n"
o=[subprocess.run([S+'/'+e],input=inp,capture_output=True,text=True).stdout.splitlines() for e in ('rim_main','rim_new')]
st=collections.Counter(); near=[]; w=collections.defaultdict(list)
st['lines equal']=sum(a==b for a,b in zip(*o)); st['lines differ']=sum(a!=b for a,b in zip(*o))
ref=[fmpq(1,4),fmpq(-1,2),fmpq(1,8)]
for (p,kn,c,t0,t1),l in zip(cs,o[1]):
    f=l.split()
    if f[1]=='err': st['err']+=1; continue
    K=[Q(k) for k in kn]; T=[arb(0)]*3
    try:
        for i in spans(K):
            lo,hi=max(Q(t0),K[i]),min(Q(t1),K[i+1])
            if hi<=lo: continue
            b=basis(K,p,i); wp=fmpq_poly([0]); B=[fmpq_poly([0])]*3
            for j,q in b.items():
                W=Q(c[j][3]); wp+=q*W
                for k in range(3): B[k]=B[k]+q*(W*(Q(c[j][k])-ref[k]))
            m=lo+(hi-lo)*X; B=[x(m) for x in B]; wp=arb_poly(wp(m)); D=[x.derivative() for x in B]
            for k in range(3):
                g=arb_poly(B[(k+1)%3]*D[(k+2)%3]-B[(k+2)%3]*D[(k+1)%3]); sc=[0.0]
                def rule(a,b):
                    m,h,r=arb((a+b)/2),arb((b-a)/2),arb(0)
                    for x,u in GL: y=m+h*x; r+=u*g(y)/wp(y)**2
                    return (r*h).mid()
                def part(a,b,whole,d):
                    m=(a+b)/2; u,v=rule(a,m),rule(m,b); sc[0]=max(sc[0],abs(float(whole)))
                    if abs(float(u+v-whole))<=1e-24*sc[0]: return u+v
                    assert d<60; return part(a,m,u,d+1)+part(m,b,v,d+1)
                T[k]=T[k]+arb(part(fmpq(0),fmpq(1),rule(fmpq(0),fmpq(1)),0),1e-22*sc[0])/2
    except AssertionError: st['undecided']+=1; continue
    for n3,h in enumerate(f[1:]):
        lo,hi=map(unbits,h.split(':')); t=T[n3%3]
        if not(lo==lo and hi-lo<float('inf')): st['no enclosure']+=1; continue
        st['checked']+=1
        for scale in (1,2):
            if arb(Q(lo))<=t*scale and t*scale<=arb(Q(hi)): st[f'held x{scale}']+=1; break
        else: st['MISS']+=1; print('MISS',p,n3,lo,hi,t.str(20)); continue
        if hi>lo: x=float(((t*scale-arb(Q(lo)))/(arb(Q(hi))-arb(Q(lo)))).mid()); near.append(min(x,1-x))
        if n3>=6: w['<=11' if p<=11 else '>11'].append((hi-lo)/max(abs(lo),abs(hi),1e-300))
near.sort(); print(sys.argv[1],dict(st),'nearest',near[:2],'median',near[len(near)//2],{k:'%.0e'%sorted(v)[len(v)//2] for k,v in w.items()})
