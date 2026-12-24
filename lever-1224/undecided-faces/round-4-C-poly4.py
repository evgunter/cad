exec(open('poly3.py').read().split("if __name__=='__main__':")[0])
# faces are (cells,line); an op gets F, the new-neighbour xs, and the xs-intervals of changed faces
def ends(f): x=[p[0] for p in f[0]]; return min(x),max(x)
def runL(F,linkable,take):
    n=len(F);runs=[[i] for i in range(n)]
    def holds(r): return [F[i][1] for i in r if all(off(F[j][0],F[i][1])<=1 for j in r)]
    ch=True
    while ch:
        ch=False
        for k in range(len(runs)-1):
            a,b=runs[k],runs[k+1]
            if not linkable(a[-1],b[0]): continue
            A=[F[a[-1]]]+([(sum((proj(F[j][0],l) for j in a),[]),l) for l in holds(a)] if len(a)>1 else [])
            B=[F[b[0]]]+([(sum((proj(F[j][0],l) for j in b),[]),l) for l in holds(b)] if len(b)>1 else [])
            if any(lab(p[0],p[1],q[0],q[1])!='T' for p in A for q in B): runs[k:k+2]=[a+b];ch=True;break
    G=[]
    for c in runs:
        h=holds(c) if len(c)>1 else []
        if h and take(c): G.append((sum((proj(F[i][0],h[0]) for i in c),[]),h[0]))
        else: G+=[F[i] for i in c]
    return G
def trim(G): # only the points a finished body has left
    return [([ (a,0),(b,0) ] and proj([(a,0),(b,0)],f[1]),f[1]) for f in G for a,b in [ends(f)]]
def OP(rule,F,new=(),ch=()):
    F=list(F);isnew=lambda i:any(abs(ends(F[i])[1]-x)<1e-9 for x in new)
    c=[any(abs(ends(f)[0]-a)<1e-9 and abs(ends(f)[1]-b)<1e-9 for a,b in ch) for f in F]
    e=lambda i:isnew(i) or c[i] or c[i+1]
    T=lambda *_:True
    if rule=='all': G=runL(F,T,T)
    if rule=='new': G=runL(F,T,lambda r:any(isnew(i) for i in r[:-1]))
    if rule=='changed, whole runs': G=runL(F,T,lambda r:any(e(i) for i in r[:-1]))
    if rule=='changed, those edges only': G=runL(F,lambda i,j:e(i),T)
    if rule=='strict': G=runL(F,T,lambda r:all(e(i) for i in r[:-1]))
    return trim(G)
def cutc(F,lo,hi):
    G=cut(F,lo,hi);whole={(round(ends(f)[0],9),round(ends(f)[1],9)) for f in F}
    return G,[ends(f) for f in G if (round(ends(f)[0],9),round(ends(f)[1],9)) not in whole]
rnd=random.Random();N=6000
for rule in ('strict','all','changed, whole runs','changed, those edges only','new'):
    rnd.seed(7);d=un=refuse=0;dr=0
    for _ in range(N):
        m=rnd.choice([3,4,5,6]);x=z=0;P=[(0,0)]
        for _ in range(m): x+=10**rnd.uniform(-.5,1.5);z+=rnd.gauss(0,1.5);P.append((x,z))
        F=mk(P);X=[p[0] for p in P];s=rnd.randrange(1,m);lo=rnd.uniform(0,X[s]);hi=rnd.uniform(X[s],X[-1]);xs=X[1:-1]
        zat=lambda x:next(a[1]+(b[1]-a[1])*(x-a[0])/(b[0]-a[0]) for a,b in zip(P,P[1:]) if x<=b[0]+1e-9)
        L=OP(rule,F[:s],xs[:s-1]);R=OP(rule,F[s:],xs[s:])
        U=OP(rule,L+R,[X[s]]);G,c=cutc(U,lo,hi);a=OP(rule,G,(),c)
        l,cl=cutc(L,lo,hi);r,cr=cutc(R,lo,hi);b=OP(rule,OP(rule,l,(),cl)+OP(rule,r,(),cr),[X[s]])
        d+=len(a)!=len(b)
        for Q in (U,a,b): refuse+=len(runL(Q,lambda *_:True,lambda *_:True))!=len(Q)
        B=OP(rule,F,xs);G,c=cutc(B,0,hi);H=OP(rule,G,(),c)
        eH={round(ends(f)[1],9) for f in H};w=[f for f in B if ends(f)[1]<=hi]
        un+=any(round(ends(f)[1],9) not in eH for f in w[:-1])
        dr=max(dr,max(abs(z-zat(x)) for Q in (a,b,H) for f in Q for x,z in f[0]))
    print(f'{rule:28} order {d:5} untouched merges {un:4} value check would refuse {refuse:5} moved {dr:.2f}')
