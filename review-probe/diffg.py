import sys,os,collections
def load(d):
    m=collections.defaultdict(list)
    for f in os.listdir(d):
        for l in open(os.path.join(d,f)):
            l=l.rstrip('\n')
            if '\t' not in l: continue
            n,t=l.split('\t',1)
            m[n].append(t)
    return m
a=load(sys.argv[1]); b=load(sys.argv[2])
ren={}
for x in sys.argv[3:]:
    o,n=x.split('=');ren[o]=n
a={ren.get(k,k):v for k,v in a.items()}
bt=0;rb=0;other=0
for n in sorted(set(a)|set(b)):
    if 'review_crescent_probe' in n: continue
    sa=sorted(a.get(n,[]));sb=sorted(b.get(n,[]))
    if sa==sb: continue
    ca=collections.Counter(sa);cb=collections.Counter(sb)
    print(n, 'base-only',dict(ca-cb),'head-only',dict(cb-ca))
print('tests base',len(a),'head',len(b))
