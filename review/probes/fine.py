import sys,re,collections
sys.path.insert(0,'/tmp/claude-0/s/931986972901/scratchpad/n4')
from orc import *
t=collections.defaultdict(list)
rows=open('/tmp/claude-0/s/931986972901/scratchpad/n4/w/fine.txt').read().splitlines()
for i,(r,o) in enumerate(zip(rows,run('/tmp/claude-0/s/931986972901/scratchpad/n4/nb','review_n4_bool::n4_bool',rows,1.37e-12,'fine'))):
    f=r.split(); m=re.search('SAYS (.*)',o); k=(11,15,20,50,100,300,1000,1e4,1e6)[(i//2)%9]
    t[(f[1],f[2])].append(f"{k:g}:{'ok' if not m else 'JOIN' if 'component' in m.group(1) else 'PCURVE' if 'mapped' in m.group(1) else m.group(1)[:50]}")
for k,v in t.items(): print(*k,' '.join(v))
