"""Unions by the rule, binary and n-ary.
uni.py gen seed n mode shape kind > scenes ; uni.py judge scenes head base
rule: solids joined where two of different members share volume or a face area. A component holding two solids
of one member that overlap MUST refuse SolidsOverlap; else each component is a solid (per connected material)."""
import sys,re,collections,itertools,random,os
from oracle import *
import gen
from run import go
from multiprocessing import Pool
def cls(expr):
    e=parse(toks(expr)); G=Grid(e); mem=[G.ev(x) for x in e[1:]]
    ps=[(m,c) for m,cs in enumerate(mem) for c in cs]; r=list(range(len(ps)))
    def f(k):
        while r[k]!=k:k=r[k]
        return k
    def nb(P,Q): return any((x[:k]+(x[k]+d,)+x[k+1:]) in Q for x in P for k in range(3) for d in(-1,1))
    for i,j in itertools.combinations(range(len(ps)),2):
        if ps[i][0]!=ps[j][0] and (ps[i][1]&ps[j][1] or nb(ps[i][1],ps[j][1])): r[f(j)]=f(i)
    ov=[(i,j) for i,j in itertools.combinations(range(len(ps)),2) if ps[i][0]==ps[j][0] and ps[i][1]&ps[j][1]]
    must=any(f(i)==f(j) for i,j in ov)
    comp={}
    for i,(m,c) in enumerate(ps): comp.setdefault(f(i),set()).update(c)
    res=[frozenset(c) for c in comp.values()]
    out=[]
    for c in res: out+=G.comps(c)
    cross=any(a&b for a,b in itertools.combinations(out,2))
    sh=sorted(len(G.comps(G.all-c)) for c in out)
    man=all(G.manifold(c) for c in out)
    k='MUST' if must else ('BESIDE' if ov else 'CLEAR')
    if k=='BESIDE' and any(a<b or b<a for a,b in itertools.combinations(out,2)): k='BESIDE-in'
    return k,(len(out),sh,sum(G.vol(c) for c in out),man)
def J(r,w):
    if r is None: return 'NORUN'
    r=r[0]
    if r.startswith('OK'):
        m=re.match(r'OK n=(\d+) sh=\[(.*?)\] v=(\S+)',r); n=int(m[1]); sh=sorted(int(x) for x in m[2].split(',') if x); v=float(m[3])
        if abs(v-w[2])>1e-4: return 'WRONGVOL'
        if n!=w[0]: return 'WRONGCOUNT'+('' if w[3] else '-nm')
        if sh!=w[1]: return 'WRONGSHELL'+('' if w[3] else '-nm')
        return 'RIGHT'
    if r.startswith('PANIC'): return 'PANIC'
    if r.startswith('ERR Nary'):
        q=re.findall(r'(?:Boolean\(|error: |Step\(|why: |cause: )(\w+)',r); return 'N:'+(next((x for x in q if x[0].isupper()),r[9:40]))
    return re.split(r'[|{ (]',r[4:])[0]
if __name__=='__main__':
    if sys.argv[1]=='gen':
        seed,n,mode,shape,kind=int(sys.argv[2]),int(sys.argv[3]),sys.argv[4],sys.argv[5]=='1',sys.argv[6]
        g=gen.G(seed,mode); i=0
        while i<n:
            if kind=='bin': sz=[g.r.randint(1,4),g.r.randint(1,4)]
            else: sz=[g.r.choice([1,1,2,2,3]) for _ in range(g.r.randint(3,4))]
            if max(sz)<2: continue
            M=[gen.asm(g.side(k,shape)) for k in sz]
            e='(%s %s)'%('u' if kind=='bin' else 'nu',' '.join(M))
            try:
                if any(len(Grid(parse(toks(e))).ev(parse(toks(x))))==0 for x in M): continue
            except Exception: continue
            print('%s%s%s%d-%d\t%s'%(kind,mode,shape and 'S' or '',seed,i,e)); i+=1
    else:
        f=sys.argv[2]; bins=sys.argv[3:]; S=[l.rstrip('\n').split('\t') for l in open(f)]
        with Pool(3) as p: W=p.map(cls,[e for _,e in S],chunksize=8)
        R=[go(b,f) for b in bins]; T=collections.Counter(); out=open(f+'.out','w')
        for (n,e),(k,w) in zip(S,W):
            j=[J(r.get(n),w) for r in R]; T[(k,*j)]+=1; print(k,n,e,w,*j,*[r.get(n) for r in R],sep='\t',file=out)
            bad=j[0].startswith(('WRONG','PANIC','NORUN')) or (k=='MUST' and j[0]=='RIGHT') or (k!='MUST' and 'SolidsOverlap' in j[0]) or (k!='MUST' and len(j)>1 and j[1]=='RIGHT' and j[0]!='RIGHT')
            if bad: print('**',k,*j,n,e,w,R[0].get(n) and R[0][n][0][:200],sep=' | ')
        for k,c in sorted(T.items()): print(c,*k)
