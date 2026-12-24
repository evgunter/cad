import sys,random,io,contextlib
sys.path[:0]=['/tmp/claude-0/s/270476446790/scratchpad/designers/c']
with contextlib.redirect_stdout(io.StringIO()):
    from poly import *
def ends(c): return [min(c),max(c)]
def runs_of(F,rank,link='ZB',only=None):
    # closed runs; only(i,j): adjacent original pair may link/ask
    n=len(F);runs=[[i] for i in range(n)]
    def holds(r): return [F[i][1] for i in order(r,rank) if all(off(F[j][0],F[i][1])<=1 for j in r)]
    def forms(r):
        base=[(F[i][0],F[i][1]) for i in r]
        return base,[(sum((proj(F[j][0],l) for j in r),[]),l) for l in holds(r)] if len(r)>1 else []
    ch=True
    while ch:
        ch=False
        for k in range(len(runs)-1):
            a,b=runs[k],runs[k+1]
            if only and not only(a[-1],b[0]): continue
            ab,am=forms(a);bb,bm=forms(b)
            if any(lab(p[0],p[1],q[0],q[1]) in link for p in [ab[-1]]+am for q in [bb[0]]+bm):
                runs[k:k+2]=[a+b];ch=True;break
    return runs,holds
def merge(F,rank,may=lambda c:True,only=None):
    runs,holds=runs_of(F,rank,only=only);G=[];R=[];S=[]
    for c in runs:
        h=holds(c) if len(c)>1 and may(c) else []
        if h: G.append((sum((proj(F[i][0],h[0]) for i in c),[]),h[0]));R.append(min(rank[i] for i in c));S.append(c)
        else: G+=[F[i] for i in c];R+=[rank[i] for i in c];S+=[[i] for i in c]
    return G,R,S
def trim(F,rk,a,b):
    G=[];R=[];ch=[]
    for (c,l),q in zip(F,rk):
        l0,h0=min(x for x,_ in c),max(x for x,_ in c);lo,hi=max(a,l0),min(b,h0)
        if hi-lo>1e-9:
            at=lambda x:(x,l[0][1]+l[1]*(x-l[0][0]))
            s=[p for p in c if lo<p[0]<hi] if False else []
            G.append((([p for p in c if p[0]==l0] if lo==l0 else [at(lo)])+([p for p in c if p[0]==h0] if hi==h0 else [at(hi)]),l));R.append(q);ch.append(lo!=l0 or hi!=h0)
    return G,R,ch
def tiny(rnd):
    m=rnd.choice([3,4,5,6]);x=z=0;P=[(0,0)]
    for _ in range(m): x+=10**rnd.uniform(-.5,1.5);z+=rnd.choice([0,1,1])*rnd.gauss(0,1.5);P.append((x,z))
    return P
def real(rnd):  # widths 1e2..1e4 eps; folds 1e-5..1 rad, a quarter exactly flat
    m=rnd.choice([3,4,5,6]);x=z=t=0;P=[(0,0)]
    for _ in range(m):
        w=10**rnd.uniform(2,4);t+=0 if rnd.random()<.25 else rnd.choice([-1,1])*10**rnd.uniform(-5,0);t=max(-1,min(1,t));x+=w;z+=w*t;P.append((x,z))
    return P
for nm,gen in(('eps-scale',tiny),('part-scale',real)):
    nocut={};rnd=random.Random(3);N=20000;vals=0;bo=dict(every=0,runs=0,edges=0,veto=0,once=0);un=dict(every=0,runs=0,edges=0,veto=0,once=0)
    for _ in range(N):
        P=gen(rnd);F=mk(P);rk=list(range(len(F)));w=P[-1][0];a=rnd.uniform(0,w*.6);b=a+rnd.uniform(.1,.6)*(w-a)
        G,R,_=merge(F,rk)
        fin=[(ends(c),l) for c,l in G]
        vals+=len(merge(fin,R)[0])!=len(fin)
        T,TR,ch=trim(fin,R,a,b)
        D,DR,_=trim(F,rk,a,b);d=len(merge(D,DR)[0])
        res=dict(every=merge(T,TR),runs=merge(T,TR,may=lambda c:any(ch[i] for i in c)),edges=merge(T,TR,only=lambda i,j:ch[i] or ch[j]),veto=merge(T,TR,may=lambda c:all(ch[i] or ch[i+1] for i in c[:-1])),once=(T,TR,[[i] for i in range(len(T))]))
        for k,(g,_,s) in res.items():
            bo[k]+=len(g)!=d
            nocut[k]=nocut.get(k,0)+any(len(c)>1 and not any(ch[i] for i in c) for c in s)
            un[k]+=any(not ch[i] and not ch[i+1] for c in s for i in c[:-1])
    print(nm,N,'| value check disagrees with the finished body',vals,'| order',bo,'| merges two untouched faces',un,'| a merged run holds no cut face',nocut)
