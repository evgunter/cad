# marks.py: what each test run on embedgate/gate-with-smooth-corners reads: its refusing pairs by kinds and stop
import re,collections,json,sys
S='/tmp/claude-0/s/804891962778/scratchpad/'; sys.path.insert(0,S)
from gap import parse
R={};K={}
for f in ('t2','t2b','t2c','t2d'):
    for l in open(S+f'rrt-{f}.jsonl'): x=json.loads(l); R[x[0].split(' ',1)[1]]=x[1]
    for c in parse(S+f+'-pairs.tsv'):
        r=c['ref']; s=re.search(r'shared: (Edge|Vertex)\(\w+\((\w+)\)\), arm: (\w+)',r); b=re.search(r'stop: (\w+)',r)
        K.setdefault(c['t'],{})[c['body'],c['pair']]=c['kinds'].replace(' ','/')+' '+(f'{s[1]} {s[3]}' if s else 'Budget/'+b[1])
out={}
for t,st in R.items():
    v=K.get(t,{}); n=len({b for b,_ in v}); C=collections.Counter(v.values())
    out[t]=('passes' if st=='PASS' else 'no verdict' if st=='TIMEOUT' else 'refused')+(f": {n} bod{'y' if n==1 else 'ies'}, "+', '.join(f'{k} x{m}' for k,m in C.most_common(5)) if v else '')
json.dump(out,open(S+'t2marks.json','w'))
