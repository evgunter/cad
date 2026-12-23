import pickle,sys,random;D='/tmp/selection-form-A/';sys.path.insert(0,D);import ref
from flint import arb
from multiprocessing import Pool
U=1.11e-16
def g(P,k): return min((float(abs(c[2]-l)) for c in ref.crits(P,k) for l in ref.levels(P)),default=1e9)
def one(r):
    e,k=r[0],r[2]; c,a,u,R,o,d,z,rad=ref.parse(r[6])[4]; size=max(abs(x) for x in list(c)+list(o))+R+(z if k==1 else 0); q=random.Random(7)
    for m in (1,2,4,8,16,64,256,1024):
        for t in range(16):
            J=lambda x,s:float(x)+m*U*s*q.uniform(-1,1)
            P=([J(x,size) for x in c],[J(x,1) for x in a],[J(x,1) for x in u],J(R,size),[J(x,size) for x in o],[J(x,1) for x in d],z,rad)
            try:
                if g(P,k)<=1.02*e+8*U*size: return m,r[7]/e
            except Exception: pass
    return 9999,r[7]/e
if __name__=='__main__':
    R=[r for t in (241,242,243,251,252) for r in pickle.load(open(D+f'ref_{t}.pkl','rb'))]
    b=[r for r in R if r[3][0]=='Z' and r[4]>r[0]+16*r[5]]; import collections
    with Pool(3) as p: o=p.map(one,b)
    print(len(b),'smallest rounding multiple reaching a pose tangent on its own:',sorted(collections.Counter(x[0] for x in o).items()),'largest move to tangency/eps %.3f'%max(x[1] for x in o))
