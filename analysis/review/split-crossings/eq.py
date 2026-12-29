# two equal round rods that cross at right angles: every operation, by the rolls of their seams, the radius, and where they cross
from rods import *
T=[(f'{op}',v(op=op,r2=.6)) for op in ('A+B','B+A','A-B','B-A','A*B','B*A')]
T+=[(f'A*B rolls {a},{b}',v(op='A*B',r2=.6,rl1=a,rl2=b)) for a,b in((45,45),(0,45),(45,0),(90,90),(90,0),(20,70),(180,0))]
T+=[(f'A*B r {r}',v(op='A*B',r1=r,r2=r)) for r in(.5,1.)]+[('A*B crossing at .7',v(op='A*B',r2=.6,z=.7)),('A*B rod from 0',v(op='A*B',r2=.6,z=1.5,b1=(0,3))),('A*B r2 .59',v(op='A*B',r2=.59))]
def full(k): 
    r=one(k); return r
if __name__=='__main__':
    import rods
    with cf.ProcessPoolExecutor(int(os.environ.get('J','3'))) as ex:
        for (n,k),r in zip(T,ex.map(full,[t for _,t in T])): print(n,'|',r[:int(os.environ.get('W','150'))],flush=True)
