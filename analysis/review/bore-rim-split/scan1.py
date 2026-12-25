from sp import *
from concurrent.futures import ProcessPoolExecutor as X
def job(a):
    try: r=scene(*a)[0]
    except Exception as e: r=('EXC',type(e).__name__+' '+str(e))
    return a,r
if __name__=='__main__':
    S=[]
    for part in PARTS:
        for n,ph in((None,0),(2,.4),(3,.4),(2,.7)):
            for k in range(12):
                S.append((part,n,ph,2*math.pi*(k+.37)/12,.4))
            S.append((part,n,ph,.3,0.0)); S.append((part,n,ph,2.8,0.0)); S.append((part,n,ph,.3,math.pi)); S.append((part,n,ph,.3,math.pi/2))
    c=collections.Counter(); f=open(sys.argv[1],'w')
    with X(int(sys.argv[2])) as x:
        for a,(k,v) in x.map(job,S,chunksize=4): f.write(repr((a,k,v))+'\n'); f.flush()
