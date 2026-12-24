#!/bin/bash
cd /tmp/claude-0/s/796588781816/scratchpad/$1; for f in *.on; do n=${f%.on}; join -t'|' <(sort $f) <(sort $n.off) 2>/dev/null >/dev/null
python3 -I - $f $n.off <<'P'
import sys,re
def rd(p):
    d={}
    for l in open(p):
        if l.startswith('ROW'):
            k,v=l[4:].rstrip().split(' | ',1); d[k]=v
    return d
a,b=rd(sys.argv[1]),rd(sys.argv[2])
from collections import Counter
s=Counter()
for k in b:
    x=a.get(k,'MISSING'); y=b[k]
    s[(y.split()[0],x.split()[0])]+=1
    if x!=y and (y.startswith('Embedded') or x.startswith('Embedded')):
        print('  DIFF',k,'\n     off:',y[:90],'\n     on :',x[:330])
print(sys.argv[1],dict(s),'missing-off',[k for k in a if k not in b][:3])
P
done
echo; grep -h TIME *.on.t | sort -k2 -n -r | head -12
