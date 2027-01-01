import sys,re
sys.argv=['x','/root/work/ci/ni','1231','0101','default','0']
import io,contextlib
src=open('/root/work/daily/tools/nightly_tests.py').read().split("d,a,b,eps=")[0]
exec(src)
N=['1227','1228','1229','1230','1231','0101']
import os
pat=os.environ.get('P')
for eps in os.environ.get('E','default').split(','):
    T={n:load('/root/work/ci/ni',n,eps) for n in N}
    print(eps,{n:(len(T[n]),round(sum(T[n].values())/60)) for n in N})
    b=T['0101']
    # scale each night to 1231 by median
    sc={}
    for n in N:
        c=[k for k in T[n].keys()&b.keys() if T[n][k]>=1 and b[k]>=1]
        sc[n]=statistics.median(b[k]/T[n][k] for k in c)
    print('scale to the last',{n:round(s,2) for n,s in sc.items()})
    if pat: ks=[k for k in b if re.search(pat,k)]
    elif os.environ.get('G'): 
        ks=[k for k in b if k in T['1228'] and b[k]>8]; ks.sort(key=lambda k:T['1228'][k]*sc['1228']-b[k]); ks=ks[:int(os.environ['G'])]
    else: ks=sorted(b,key=lambda k:-b[k])[:int(os.environ.get('K','60'))]
    for k in ks: print(' '.join(f'{T[n][k]*sc[n]:7.1f}' if k in T[n] else '      -' for n in N),k)
