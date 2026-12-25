"""cmpslit.py <want|-> <main.out> <head.out>: p's top against the oracle, whole tables by order, main against head."""
import re,sys,collections as C
def rd(f):
    d={};cur=None
    for l in open(f):
        l=l.rstrip('\n')
        if l.startswith('== '): cur=l.split()[1]; d[cur]={}
        elif l.startswith('-- n='): t=[]; d[cur].update({o:t for o in l.split(' ')[2:]})
        else: t.append(l)
    return d
W={}
if sys.argv[1]!='-':
    for l in open(sys.argv[1]):
        l=l.rstrip('\n')
        if l.startswith('== '): cur=l[3:]; W[cur]=[]
        else: W[cur].append(l)
def top(t):
    r=[]
    for x in t:
        m=re.match(r'  \[(\S+) (\S+) (?:2|1)\.\.(\S+) (\S+) (?:2|1)\] (?:p:z=2|f:z=1)\.000(?:\{(.*)\})?( TIE)?$',x)
        if not m: continue
        ws=[]
        for k,a,b in re.findall(r'(\w):(?:s\[([^\]]*)\]|([xyz]=[-\d.]+))',m[5] or ''):
            if a:
                v=[float(q) for q in a.split()]; ws.append(f"{k}:s{'+' if (v[0] or v[1])>0 else '-'}{'x' if v[0] else 'y'}")
            else: ws.append(f"{k}:{b[:2]}{int(float(b[2:]))}")
        r.append("[%s] %s"%(' '.join(str(int(float(q))) for q in m.groups()[:4]),' '.join(sorted(ws))))
    return sorted(r)
kind=lambda t:t[0].split()[0] if t[0].startswith(('REFUSED','PANIC','NOBODY')) else None
def j(s,t): return kind(t) or ('T' if s not in W else 'right' if top(t)==W[s] else 'wrong')
b,h=rd(sys.argv[2]),rd(sys.argv[3]); c=C.Counter(); ex=C.defaultdict(list); ref=C.Counter()
for s in h:
    for o,t in h[s].items():
        u=b[s][o]; k=(j(s,u),j(s,t)); 
        if None not in(k[0],) and k[0] not in('REFUSED','PANIC') and k[1] not in('REFUSED','PANIC'): k+=('same' if u==t else 'differ',)
        elif k[0]==k[1]: k+=('same' if u==t else 'other text',)
        c[k]+=1; ex[k].append((s,o))
        if kind(t): ref[(kind(t),re.sub(r'\(?\d[\dv.e-]*\)?','#',t[0])[:150])]+=1
for k,n in c.most_common(): print(k,n,'orders',len({s for s,_ in ex[k]}),'shapes',ex[k][:2])
for nm,d in(('main',b),('head',h)):
    m=[s for s in d if len({tuple(t) for t in d[s].values() if not kind(t)})>1]; x=[s for s in d if len({bool(kind(t)) for t in d[s].values()})>1]
    print(nm,'shapes with >1 table',len(m),m[:8],'| refuse in some orders only',len(x),x[:6])
for k,n in ref.most_common(8): print('  head',n,k)
