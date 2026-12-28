import glob,re,collections,sys
R={}; L={}
for p in glob.glob('n/*.txt'):
    k,e1,a,m=re.match(r'n/(\d)-(1e-\d+)-(\d+)-(\w+)\.txt',p).groups(); cur=[]
    for l in open(p):
        w=l.split()
        if l.startswith('R1L'): cur.append((int(w[1]),int(w[3]),float(w[5]),l.strip()))
        if l.startswith('R1F'):
            off=float(w[w.index('off')+1]) if ' ok ' in l else None
            R[(k,e1,int(w[3]),m)]=(off,l.strip()); L[(k,e1,int(w[3]),m)]=cur; cur=[]
for k,e in sorted({q[:2] for q in R}):
    S=sorted({q[2] for q in R if q[:2]==(k,e)}); 
    for m in ('none','measured','main'):
        v=[R[(k,e,s,m)][0] for s in S if (k,e,s,m) in R]; o=[x for x in v if x is not None]
        print(k,e,m,'n',len(v),'ok',len(o),'worst',max(o or [0]),'>1',sum(x>1 for x in o),'>.1',sum(x>.1 for x in o))
    for s in S:
        t=[R.get((k,e,s,m)) for m in ('none','measured','main')]
        if None in t: continue
        ok=[x[0] is not None for x in t]
        if len(set(ok))>1: print('  DIFF',k,e,s,'|'.join('%s'%(x[0] if x[0] is not None else x[1].split('refused')[-1][:110]) for x in t))
        if t[0][0] and t[0][0]>.1: print('  OFF',t[0][1][:260],'| measured',t[1][0],'main',t[2][0])
    z=[(x[2],x[0],x[1],s) for s in S for x in L.get((k,e,s,'none'),[])]; z.sort(reverse=True); print('  largest left shares (share,left,of,seed)',z[:6])
