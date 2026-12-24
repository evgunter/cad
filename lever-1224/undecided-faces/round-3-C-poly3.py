exec(open('poly.py').read().split("for x in (8,13)")[0])
# general: faces (cells,line,id); closed merge over allowed links; 'old' = pairs decided at an earlier op
def run(F,ask):   # ask(i)-> may link pair i,i+1 / None=all
    n=len(F);runs=[[i] for i in range(n)]
    def holds(r): return [F[i][1] for i in r if all(off(F[j][0],F[i][1])<=1 for j in r)]
    ch=True
    while ch:
        ch=False
        for k in range(len(runs)-1):
            a,b=runs[k],runs[k+1]
            A=[F[a[-1]]]+([(sum((proj(F[j][0],l) for j in a),[]),l) for l in holds(a)] if len(a)>1 else [])
            B=[F[b[0]]]+([(sum((proj(F[j][0],l) for j in b),[]),l) for l in holds(b)] if len(b)>1 else [])
            if any(lab(p[0],p[1],q[0],q[1])!='T' for p in A for q in B): runs[k:k+2]=[a+b];ch=True;break
    G=[]
    for c in runs:
        h=holds(c) if len(c)>1 else []
        if h and (ask is None or any(ask(F[i],F[i+1]) for i in c[:-1])):   # once: a run is taken only if it has a new pair
            G.append((sum((proj(F[i][0],h[0]) for i in c),[]),h[0]))
        else: G+=[F[i] for i in c]
    return G
again=lambda F,new:run(F,None)
def once(F,new): return run(F,lambda a,b: any(abs(max(x for x,_ in a[0])-n)<1e-9 for n in new))
def nothing(F,new): return F
def cut(F,lo,hi):
    out=[]
    for cells,l in F:
        a,b=max(lo,min(x for x,_ in cells)),min(hi,max(x for x,_ in cells))
        if b-a>1e-9: out.append((proj([(a,0),(b,0)]+[(x,0) for x,_ in cells if a<x<b],l),l))
    return out
if __name__=='__main__':
    # A's dimple
    P=[(0,0),(.45,0),(.5,-.9),(.55,0),(1,0),(1.5,.5),(80,8.35)]
    F=mk(P); G=run(F,None); print('dimple closed:',len(F),'->',len(G),'->',len(run(G,None)))
    G,_=onepass(F,range(6),'Z'); print('dimple zero 1pass',len(G),'then',len(run(G,None)))
    G,_=onepass(F,range(6),'ZB'); print('dimple not-two 1pass',len(G),'then',len(run(G,None)))
    rnd=random.Random(7);N=6000
    for name,op in (('again',again),('once',once)):
        rnd.seed(7);diff=0;diff3=0;un=0;t=0
        for _ in range(N):
            m=rnd.choice([3,4,5,6]);x=0;z=0;P=[(0,0)]
            for _ in range(m): x+=10**rnd.uniform(-.5,1.5);z+=rnd.gauss(0,1.5);P.append((x,z))
            F=mk(P);X=[p[0] for p in P];s=rnd.randrange(1,m);lo=rnd.uniform(0,X[s]);hi=rnd.uniform(X[s],X[-1])
            xs=X[1:-1]
            L=op(F[:s],xs[:s-1]);R=op(F[s:],xs[s:])
            a=op(cut(op(L+R,[X[s]]),lo,hi),[])
            b=op(op(cut(L,lo,hi),[])+op(cut(R,lo,hi),[]),[X[s]])
            c=op(cut(F,lo,hi),xs)
            diff+=len(a)!=len(b); diff3+=len({len(a),len(b),len(c)})>1
            # a cut at the right end: does it merge a pair neither face of which it cut?
            G=op(F,xs);H=op(cut(G,0,hi),[])
            def ends(Q): return {round(max(x for x,_ in f[0]),9) for f in Q}
            whole=[f for f in G if max(x for x,_ in f[0])<=hi]
            lost=[f for f in whole[:-1] if round(max(x for x,_ in f[0]),9) not in ends(H)]
            un+=bool(lost)
        print(name,'of',N,': (L∪R)∩W vs (L∩W)∪(R∩W) differ',diff,'; or vs drawn trimmed',diff3,'; a cut merges two faces it did not cut',un)
