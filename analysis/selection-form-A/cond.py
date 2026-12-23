import sys,random,math,pickle;sys.path.insert(0,'/tmp/selection-form-A');import ref
from multiprocessing import Pool
def gap(P,k):
    L=ref.levels(P);return min(float(abs(v-x)) for _,_,v in ref.crits(P,k) for x in L)
def one(l):
    try: return one_(l)
    except ValueError: return None
def one_(l):
    e,fam,k,B,P=ref.parse(l); rnd=random.Random(hash(l)); out=[]
    if k!=2 and P[3]>0:pass
    s0=min(ref.shift(P,k),gap(P,k)); g0=gap(P,k)
    size=max(abs(x) for x in P[0]+P[4])+P[3]+P[6]*(k==1)
    for d in (1e-15,1e-12):
        def v(x,m): return [y+m*rnd.uniform(-1,1) for y in x]
        # displacement delta metres at the pose's own size: points by d*size, directions by d
        from flint import arb
        c,a,u,R,o,q,z,r=P
        J=lambda x,m:arb(x)+arb(m*rnd.uniform(-1,1))
        Pn=([J(x,d*size) for x in c],[J(x,d) for x in a],[J(x,d) for x in u],J(R,d*size),[J(x,d*size) for x in o],[J(x,d) for x in q],J(z,d*(size if k==1 else 1)),[J(x,d*size) for x in r])
        s1=min(ref.shift(Pn,k),gap(Pn,k)); g1=gap(Pn,k); out.append((d,abs(s1-s0)/(d*size),abs(g1-g0)/(d*size),s0,g0,g1))
    return e,fam,k,out,l
if __name__=='__main__':
    ls=[l for f in sys.argv[1:] for l in open(f) if l.startswith('POSE')]; random.seed(1); random.shuffle(ls); ls=ls[:2400]
    with Pool(2) as p: R=p.map(one,ls,chunksize=20)
    bad=sum(r is None for r in R); R=[r for r in R if r]; print('skipped',bad)
    pickle.dump(R,open('/tmp/selection-form-A/cond.pkl','wb'))
    for k in range(3):
        for i,d in enumerate((1e-15,1e-12)):
            for fam in range(10):
                Q=[r for r in R if r[2]==k and r[1]==fam]
                if not Q: continue
                s=sorted(r[3][i][1] for r in Q);g=sorted(r[3][i][2] for r in Q);n=len(Q)
                print(['line','circle','cone'][k],'fam',fam,'d',d,n,'shift med %.2g p99 %.2g max %.3g'%(s[n//2],s[int(.99*n)],s[-1]),'| crit gap med %.2g p99 %.2g max %.3g'%(g[n//2],g[int(.99*n)],g[-1]))
