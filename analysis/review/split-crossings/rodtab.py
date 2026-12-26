# rodtab.py <out.json>: every set of rt.py as A+B and B+A, and some sets as cuts and meets; resumable. rodtab.py cmp <old> <new>
import sys,json,os,time,signal,collections,re
if sys.argv[1]!='cmp':
    from rt import S; from rods import one; import concurrent.futures as cf
    out=sys.argv[2-1]; got=json.load(open(out)) if os.path.exists(out) else {}
    ALL=[(s,(op,)+t[1:]) for s in S for t in S[s] for op in (('A+B','B+A','A-B','B-A','A*B','B*A') if s in('radii','rolls','place','off','near','rand0','radii45') else ('A+B','B+A'))]
    todo=[(s,t) for s,t in ALL if json.dumps([s,t]) not in got]
    def go(w):
        try: return one(w[1])
        except BaseException as e: return 'CRASH '+re.sub(r'\s+',' ',str(e))[:200]
    with cf.ProcessPoolExecutor(int(os.environ.get('J','4'))) as ex:
        for i,(w,r) in enumerate(zip(todo,ex.map(go,todo))):
            got[json.dumps(w)]=r
            if i%50==49: json.dump(got,open(out,'w'))
    json.dump(got,open(out,'w')); print(len(got),'of',len(ALL))
else:
    a,b=(json.load(open(p)) for p in sys.argv[2:4]); C=collections.Counter(); bad=[]; W=collections.Counter()
    k=lambda r:r.split()[0]; clean=lambda r:re.sub(r'-?\d[\d.e-]*','#',r)[8:150]
    for q in b:
        s,t=json.loads(q); x,y=a.get(q,'none'),b[q]
        C[f'{k(x)} -> {k(y)}']+=1
        if k(y)!='ok': bad.append((s,t,y,k(x))); W[k(x),clean(y)]+=1
        elif k(x)=='ok' and abs(float(x.split()[1])-float(y.split()[1]))>1e-4*max(1e-9,float(x.split()[1])): C['VOLUME DIFFERS']+=1; print('vol',s,t,x,y)
    # orders
    P={('A+B'):'B+A','A*B':'B*A'}; n=0
    for q in b:
        s,t=json.loads(q)
        if t[0] in P:
            z=b[json.dumps([s,[P[t[0]]]+t[1:]])]
            if k(z)!=k(b[q]): C['one order only']+=1; print('order',s,t,b[q][:60],'|',z[:60])
            elif k(z)=='ok' and abs(float(z.split()[1])-float(b[q].split()[1]))>1e-4*max(1e-9,float(z.split()[1])): C['order: volume differs']+=1
    for i in sorted(C.items()): print(*i)
    for w,n in W.most_common(): print(n,w)
    json.dump(bad,open('/dev/stdout' if len(bad)<9 else os.devnull,'w'))
