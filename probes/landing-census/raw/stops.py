# stops.py <pairs log>...: each refused pair's kinds, shared cell and stop, by test and body
import re,sys,collections
from gap import parse
for p in sys.argv[1:]:
    C=collections.OrderedDict()
    for c in parse(p):
        r=c['ref']; s=re.search(r'shared: (Edge|Vertex)\(\w+\((\w+)\)\), arm: (\w+)',r); b=re.search(r'stop: (\w+)',r); g=re.search(r'Refused\((\w+)',r)
        C.setdefault((c['t'],c['body'][:6]),[]).append(f"{c['kinds'].replace(' ','/')} {c['pair'].replace('FaceKey','')} "+(f'{s[1]} {s[2]} {s[3]}' if s else 'Budget/'+b[1] if b else g[1] if g else r[:80]))
    for (t,b),v in C.items(): print(t.split('::')[-1][:75],b,len(v),'; '.join(v[:6]))
