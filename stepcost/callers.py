"""callers.py stacks.txt regex depth [outer]: the paths (skipping glue) from the innermost frame matching regex outward"""
import sys,re
from collections import Counter
G=re.compile(r'@(lib|local|option|iterator|map|mod|interval|arith|steplog|function|ops|once|try_trait|drain|spec_\w+|k_stats|unwind_safe|panicking|panic|lifecycle|unix|boxed|backtrace|adapters|result|range|iter|sym|locus_certificate|policy_lane|real)\.rs|\?\?|closure')
f,r,d=sys.argv[1],re.compile(sys.argv[2]),int(sys.argv[3]); flt=sys.argv[4] if len(sys.argv)>4 else '-'
c=Counter();tot=0
for l in open(f):
    n,op,ou,inn,s=l.rstrip('\n').split('\t');n=int(n)
    if not re.fullmatch(flt,ou): continue
    fr=s.split('<'); i=next((i for i in range(len(fr)-1,-1,-1) if r.search(fr[i])),None)
    if i is None: continue
    tot+=n; k=[x.split('::')[-1] if not x.split('::')[-1].startswith('@') else x for x in fr[i:] if not G.search(x)]
    c[' < '.join(k[:d])]+=n
print(tot); [print(f'{n:7d} {k}') for k,n in c.most_common(12)]
