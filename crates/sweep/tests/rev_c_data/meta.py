"""Metamorphic: whole expression against per-piece single-solid runs. meta.py seed n kind bin [bin2]"""
import random,sys,math,re,collections,itertools,os
from run import go
seed,n,kind=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3]; bins=sys.argv[4:]
r=random.Random(seed); u=r.uniform
f=lambda x:'%g'%round(x,3)
def brick(big=0):
    c=[u(0,3) for _ in range(3)]; h=[u(.4,1.4)+big for _ in range(3)]
    return '(b '+' '.join(f(x) for k in range(3) for x in (c[k]-h[k],c[k]+h[k]))+')'
def rot(e,axis=None):
    a=axis or r.choice([(0,0,1),(1,0,0),(0,1,0),(1,1,0),(1,2,3)])
    return '(r %d %d %d %s 0 0 0 %s)'%(*a,f(u(.1,1.4)),e)
def prism():
    k=r.choice([3,4,5,6]); cx,cy=u(.5,2.5),u(.5,2.5); a0=u(0,6); R=u(.7,1.8)
    z=sorted((u(-.5,1.4),u(1.6,3.5)))
    return '(p %s %s '%(f(z[0]),f(z[1]))+' '.join(f(cx+R*math.cos(a0+2*math.pi*i/k))+' '+f(cy+R*math.sin(a0+2*math.pi*i/k)) for i in range(k))+')'
def ball(): return '(s %s %s %s %s)'%(f(u(.6,1.5)),*[f(u(0,3)) for _ in range(3)])
def cyl(): return '(c %s %s %s %s %s %s)'%(f(u(.3,1.1)),f(u(.6,2.2)),*[f(u(.3,2.7)) for _ in range(3)],r.choice(['0 0 1 0','1 0 0 1.5707963267948966','0 1 0 1.5707963267948966','1 1 0 0.7','1 0 0 0.5']))
def shape():
    if kind=='flat': return r.choice([brick,lambda:rot(brick()),prism,prism])()
    if kind=='curved': return r.choice([brick,ball,ball,cyl,cyl])()
    if kind=='hollow':  # ball or brick with a cavity
        c=[u(.8,2.2) for _ in range(3)]; R=u(.8,1.5); a=R*u(.3,.8); q=r.random()
        if q<.3: return '(- (s %s %s %s %s) (s %s %s %s %s))'%(f(R),*map(f,c),f(a),*map(f,c))
        if q<.6:
            return '(- (b %s) (s %s %s %s %s))'%(' '.join(f(x) for k in range(3) for x in(c[k]-R,c[k]+R)),f(a),*map(f,c))
        return r.choice([brick,ball,ball])()
asm=lambda P:P[0] if len(P)==1 else '(+ %s)'%' '.join(P)
S=[];out=[]
for i in range(n):
    na,nb=r.choice([(1,2),(2,1),(1,3),(2,2),(3,1),(1,4)]); A=[shape() for _ in range(na)];B=[shape() for _ in range(nb)]; op=r.choice('--&')
    name='%s%d-%d'%(kind,seed,i)
    whole='(%s %s %s)'%(op,asm(A),asm(B)); parts=[]
    if op=='-':
        for p in A:
            e=p
            for q in B: e='(- %s %s)'%(e,q)
            parts.append(e)
    else: parts=['(& %s %s)'%(p,q) for p in A for q in B]
    S.append((name,whole,len(parts))); out.append(name+'\t'+whole); out+=['%s/%d\t%s'%(name,j,e) for j,e in enumerate(parts)]
fn='s/meta-%s-%d.tsv'%(kind,seed); open(fn,'w').write('\n'.join(out)+'\n')
R=[go(b,fn) for b in bins]
def rd(x):
    if x is None: return None
    m=re.match(r'OK n=(\d+) sh=\[(.*?)\] v=(\S+)',x[0])
    return (int(m[1]),sorted(int(y) for y in m[2].split(',') if y),float(m[3])) if m else re.split(r'[|{ (]',x[0].replace('ERR ',''))[0]
T=collections.Counter()
for name,w,k in S:
    want=[]
    for b in range(len(bins)):   # the parts from any binary that builds them all
        ps=[rd(R[b].get('%s/%d'%(name,j))) for j in range(k)]
        ps=[(0,[],0.) if p=='empty' else p for p in ps]
        if all(isinstance(p,tuple) for p in ps): want=ps;break
    j=[]
    for b in range(len(bins)):
        g=rd(R[b].get(name))
        if not isinstance(g,tuple): j.append('NORUN' if g is None else g); continue
        if not want: j.append('built?'); continue
        wn,ws,wv=sum(p[0] for p in want),sorted(sum((p[1] for p in want),[])),sum(p[2] for p in want)
        j.append('NOVOL' if g[2]!=g[2] or wv!=wv else 'WRONGVOL' if abs(g[2]-wv)>2e-5*(1+wv) else 'WRONGCOUNT' if g[0]!=wn else 'WRONGSHELL' if g[1]!=ws else 'RIGHT')
        if j[-1].startswith('WRONG'): j[-1]+=' %s want n=%d %s v=%.6f'%(g,wn,ws,wv)
    T[(w[1],*[x.split(' ')[0] for x in j])]+=1
    if j[0].startswith(('WRONG','PANIC')) or (len(j)>1 and j[1].startswith('RIGHT') and j[0]!='RIGHT'): print('**',*j,w,(R[0].get(name) or ['-'])[0][:260],sep=' | ')
for k,c in sorted(T.items()): print(c,*k)
