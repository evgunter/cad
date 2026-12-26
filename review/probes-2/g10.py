"ellipses: (a) Interval excused with a far crossing that f64 does not excuse; (b) either order; "
from g2 import *
T=collections.Counter(); ex=[]
for fn in sorted(glob.glob(S+'/g1.h2.[23].*.p')):
    lane=re_=fn.split('.')[3]
    for c in pickle.load(open(fn,'rb')):
        k,eps,sh,A,B,oh,ol,turn,x=c; sw=','.join(p[::-1] for p in sh.split(','))
        o=ask([(eps,10.,sh,A,B)],'h2')[0]; r=ask([(eps,10.,sw,B,A)],'h2',lane)[0] if 'E' in k else None
        T[lane,eps,'E' if 'E' in k else 'LA','f64 excuses' if excused(o,sh) else 'f64 does not','' if r is None else 'swapped excuses' if excused(r,sw) else 'swapped '+r[0]]+=1
        if lane=='i' and 'E' in k and not excused(o,sh): ex.append((x[-1][0]/eps,x[-1][1]/eps,eps,sh,text(A),text(B),o[:90]))
for k,v in sorted(T.items()): print(v,k)
for e in sorted(ex,key=lambda z:-z[0])[:3]: print(e)
