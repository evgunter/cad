import re,sys,collections
def load(p):
    d=collections.defaultdict(list); ms=0; ref={}
    for line in open(p,errors='replace'):
        m=re.search(r'TMPGATE test=(\S+) door=(\S+) (\S+) solid=(\S+) faces=(\d+) .*? verdict=(.*) receipt=.* ms=(\d+)',line)
        if not m: continue
        t,door,sc,solid,nf,v,ms_=m.groups(); ms+=int(ms_)
        d[t].append(((door,sc,solid,nf),v))
    return d,ms
def cls(v):
    if v.startswith('Embedded'): return 'Embedded'
    if v.startswith('Crosses'): return 'Crosses'
    m=re.match(r'Refused\(Uncertified \{.*shared: (\w+)\(.*arm: (\w+) \}\)',v)
    if m: return 'Uncertified{%s,%s}'%m.groups()
    m=re.match(r'Refused\((\w+)',v); return 'Refused(%s)'%m.group(1) if m else v[:40]
a,ma=load(sys.argv[1]); b,mb=load(sys.argv[2])
c=collections.Counter(); moves=collections.defaultdict(list); bad=0; n=0
for t in sorted(set(a)|set(b)):
    xa,xb=a.get(t,[]),b.get(t,[])
    if len(xa)!=len(xb): print('LEN MISMATCH',t,len(xa),len(xb)); bad+=1
    for (ka,va),(kb,vb) in zip(xa,xb):
        n+=1
        if ka!=kb: bad+=1
        k=(cls(va),cls(vb)); c[k]+=1
        if k[0]!=k[1]: moves[k].append((t,vb))
for k,v in c.most_common(): print(v,k)
print('walks',n,'keymismatch',bad,'ms',ma,mb)
for k in moves:
    if k[0] in ('Embedded',) or k[1] in ('Embedded','Crosses') or not k[1].startswith('Uncertified{Vertex,SecondOrder'):
        for t,vb in moves[k]: print('MOVE',k,t,vb[:200])
