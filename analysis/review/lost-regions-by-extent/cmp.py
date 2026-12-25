import sys,re,collections
def rd(f):
    d={};cur=None
    for l in open(f):
        l=l.rstrip('\n')
        if l.startswith('== '): cur=l.split()[1]; d[cur]={}; continue
        if l.startswith('-- n='): os=l.split(' ')[2:]; t=[]; 
        elif cur is not None: t.append(l)
        if l.startswith('-- n='):
            for o in os: d[cur][o]=t
    return d
def ro(f):
    d={};cur=None
    for l in open(f):
        l=l.rstrip('\n')
        if l.startswith('== '): cur=l.split()[1]; d[cur]=[]
        else: d[cur].append(l)
    return d
def kind(t,o):
    if t[0].startswith(('REFUSED','PANIC','NOBODY')): return t[0].split()[0]
    r=sorted(x.replace(' TIE','') for x in t)
    if o is None: return 'T'
    return 'right' if r==o else 'wrong'
b,h=rd(sys.argv[1]),rd(sys.argv[2]); O=ro(sys.argv[3]) if len(sys.argv)>3 else {}
c=collections.Counter(); ex=collections.defaultdict(list)
for s in h:
    for o in h[s]:
        if o not in b[s]: continue
        k=(kind(b[s][o],O.get(s)),kind(h[s][o],O.get(s)))
        if k[0]=='T' and k[1]=='T' : k+=('same' if b[s][o]==h[s][o] else 'DIFF',)
        elif 'REFUSED' in k and k[0]==k[1]: k+=('same' if b[s][o]==h[s][o] else 'other text',)
        c[k]+=1; ex[k].append((s,o))
print('(main, head) -> orders')
for k,n in c.most_common(): print(k,n,len({s for s,_ in ex[k]}),'shapes', ex[k][0])
nb=[s for s in h if len({tuple(t) for t in b[s].values() if not t[0].startswith(('REF','PAN','NOB'))})>1]
nh=[s for s in h if len({tuple(t) for t in h[s].values() if not t[0].startswith(('REF','PAN','NOB'))})>1]
print('shapes with >1 table: main',len(nb),'head',len(nh),nh[:12])
