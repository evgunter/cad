import json,re
from orc import *
from collections import Counter
M=json.load(open('V.json'));C=Counter();cur=None;T={}
for l in open('V.out'):
    if l.startswith('CASE '): cur=l[5:].rsplit(' ',1)[0]; v0=float(l.rsplit('=',1)[1])
    elif 'HEAD' in l and cur:
        m=M[cur]; tag=cur.split('|')[2]; k='OK' if 'HEAD OK' in l else re.sub(r'[\d.e-]+','#',l.split('ERR ')[1].split('|')[0])[:60]
        if k=='OK':
            x=re.search(r'vol=(\S+) pm=(\S+)',l); t=T.setdefault((str(m['o']),m['s'],m['v']),None) or moved([m['o']],[[1]*3],m['s'],m['v']); T[(str(m['o']),m['s'],m['v'])]=t
            good=abs(v0-float(x[1])-t)<1e-6+float(x[2]) and 'valid=ok mesh=ok' in l
            k+=' good' if good else ' BAD'
            if not good: print('BAD',cur,round(m['m'],4),l.strip()[:150],v0-float(x[1]),t,m['tool'])
            elif tag!='clear': print('PASSED A CROSSING',cur,m['m'])
        elif tag=='clear': k+=' m>.1' if m['m']>.1 else ''
        C[tag,k]+=1
for k,v in sorted(C.items()): print(v,k)
