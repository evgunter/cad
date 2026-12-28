import glob,re
def load(pat):
    R={}
    for p in glob.glob(pat):
        k,e1,a,m=re.match(r'.*/(\d)-(1e-\d+)-(\d+)-(\w+)\.txt',p).groups()
        for l in open(p):
            w=l.split()
            if l.startswith('R1F'): R[(k,e1,int(w[3]),m)]=(float(w[w.index('off')+1]) if ' ok ' in l else None,l.strip(),float(w[-1]) if ' ok ' in l else 0)
    return R
N=load('n7/*.txt'); O=load('n/*.txt')
def st(v): o=[x[0] for x in v if x and x[0] is not None]; return f"carried {len(o)}/{len(v)} past1 {sum(x>1 for x in o)} past.1 {sum(x>.1 for x in o)} worst {max(o or [0]):.4g} time {sum(x[2] for x in v if x):.0f}"
for k,e in [('8','1e-9'),('8','1e-11'),('8','1e-6'),('7','1e-6'),('7','1e-9')]:
    S=range(120); new=[N.get((k,e,s,'none')) for s in S]; mn=[N.get((k,e,s,'main')) or O.get((k,e,s,'main')) for s in S]; old=[O.get((k,e,s,'none')) for s in S]
    print('==',k,e); print(' now ',st(new)); print(' main',st(mn)); print(' 32660',st(old))
    for s in S:
        a,b,c=new[s],mn[s],old[s]
        if not(a and b): print('   missing',s,bool(a),bool(b)); continue
        if (a[0] is None)!=(b[0] is None): print('   LOST' if a[0] is None else '   won',s,'main',b[0],'now',a[0],'32660',c and c[0],'|',re.sub('.*refused ','',a[1] if a[0] is None else b[1])[:130])
        if a[0] is not None and c and c[0] is None: print('   won over 32660',s)
        if a[0] is None and c and c[0] is not None: print('   LOST over 32660',s,c[0])
        if a[0] and a[0]>1: print('   PAST',s,a[0],'main',b[0],'32660',c and c[0],a[1][:330])
        if a[0] and b[0] and a[0]>max(b[0],.1): print('   worse than main',s,a[0],b[0])
import collections
F=collections.defaultdict(list)
for p in sorted(glob.glob('fo7/*.txt')):
    k,e1,a,amp=re.match(r'.*/(\d)-(1e-\d+)-(\d+)-none-([\d.]+)\.txt',p).groups()
    for l in open(p):
        w=l.split()
        if l.startswith('R1F'): F[(k,e1,amp)].append((float(w[w.index('off')+1]) if ' ok ' in l else None,int(w[w.index('spans')-1]) if ' ok ' in l else 0,l.strip()[:200]))
old={r[0:3]:r for r in []}
for q,v in sorted(F.items()):
    o=[x for x in v if x[0] is not None]; print(q,'n',len(v),'ok',len(o),'worst %.4f'%max(x[0] for x in o),'>.1',sum(x[0]>.1 for x in o),'spans',sum(x[1] for x in o)); [print('   ',x[2]) for x in v if x[0] is None or x[0]>.15]
