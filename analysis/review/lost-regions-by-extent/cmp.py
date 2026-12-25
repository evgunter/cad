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
def nz(l):
    def s(m):
        v=[float(x) for x in m[1].split()]
        if len(v)==3: v=[v[0],v[1],0.0,v[2]]
        if v[0]<0 or (v[0]==0 and v[1]<0): v=[-x for x in v]
        return 's[%.2f %.2f %.2f]'%(v[0]+0.0,v[1]+0.0,v[3]+0.0) if abs(v[2])<1e-9 else m[0]
    l=re.sub(r'\bs\[([^\]]*)\]',s,l.replace(' TIE',''))
    h,t=l.split('] ',1); h=re.sub(r'-?\d+(\.\d+)?(?!\.\d)',lambda m:'%g'%(round(float(m[0]),2)+0.0),h.replace('..',' .. ')).replace(' .. ','..')
    srt=lambda b:'{'+' '.join(sorted(b))+'}'
    return h+'] '+t
def kind(t,o):
    if t[0].startswith(('REFUSED','PANIC','NOBODY')): return t[0].split()[0]
    if o is None: return 'T'
    tok=lambda rows:sorted(sorted(re.split(r'(?<![\d]) | (?=[a-f]:)|[{}+]',nz(x))) for x in rows)
    def eq(a,b):
        if len(a)!=len(b): return False
        N=lambda w:re.split(r'(-?\d+\.\d+|-?\d+)',w)
        for u,v in zip(a,b):
            x,y=N(u),N(v)
            if len(x)!=len(y): return False
            for i,(p,q) in enumerate(zip(x,y)):
                if p!=q and not (i%2 and abs(float(p)-float(q))<.012): return False
        return True
    T,W=tok(t),tok(o); left=list(W)
    if len(T)!=len(W): return 'wrong'
    for a in T:
        m=next((w for w in left if eq(a,w)),None)
        if m is None: return 'wrong'
        left.remove(m)
    return 'right'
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
