import random
exec(open('poly3.py').read().split("if __name__")[0])
E_=lambda Q:{round(max(x for x,_ in f[0]),9) for f in Q}
def rng(f): xs=[x for x,_ in f[0]]; return (round(min(xs),9),round(max(xs),9))
def chg(F,flags):   # flags[i]: face i made or changed by this op; run taken if any pair has a flagged face
    idx={id(f):fl for f,fl in zip(F,flags)}
    return run(F,lambda a,b: idx[id(a)] or idx[id(b)])
def cutf(F,lo,hi):
    out=[];fl=[]
    for cells,l in F:
        a,b=max(lo,min(x for x,_ in cells)),min(hi,max(x for x,_ in cells))
        if b-a>1e-9:
            ch=(a>min(x for x,_ in cells)+1e-9) or (b<max(x for x,_ in cells)-1e-9)
            out.append((proj([(a,0),(b,0)]+[(x,0) for x,_ in cells if a<x<b],l),l)); fl.append(ch)
    return out,fl
def ends_only(G): return [([c[0] for c in [sorted(f[0])]][0:1]+[sorted(f[0])[-1]],f[1]) for f in G]
rnd=random.Random(7);N=6000
diff=diff3=un=un_any=0; lostw=0; lostw_once=0
for _ in range(N):
    m=rnd.choice([3,4,5,6]);x=0;z=0;P=[(0,0)]
    for _ in range(m): x+=10**rnd.uniform(-.5,1.5);z+=rnd.gauss(0,1.5);P.append((x,z))
    F=mk(P);X=[p[0] for p in P];s=rnd.randrange(1,m);lo=rnd.uniform(0,X[s]);hi=rnd.uniform(X[s],X[-1])
    mkall=lambda Q: chg(Q,[True]*len(Q))          # creation: every face is made
    L=mkall(F[:s]);R=mkall(F[s:])
    # union: the two faces at the seam become neighbours -> flagged
    def union(L,R): return chg(L+R,[i==len(L)-1 or i==len(L) for i in range(len(L)+len(R))])
    def cutop(Q,lo,hi): o,fl=cutf(Q,lo,hi); return chg(o,fl)
    a=cutop(union(L,R),lo,hi)
    b=union(cutop(L,lo,hi),cutop(R,lo,hi))
    c=mkall(cutf(F,lo,hi)[0])
    diff+=len(a)!=len(b); diff3+=len({len(a),len(b),len(c)})>1
    G=mkall(F);o,fl=cutf(G,0,hi);H=chg(o,fl)
    whole=[f for f in G if max(x for x,_ in f[0])<=hi+1e-12]
    # merged pairs neither face of which was cut: edge between two whole faces gone
    lost=[f for f in whole[:-1] if rng(f)[1] not in E_(H)]
    un+=bool(lost)
    # lost witness: finished body read by values, closed, with only end points left
    for Q,ctr in ((run(F,None),'again'),):
        Q2=ends_only(Q); lostw+= len(run(Q2,None))<len(Q2)
    Q2=ends_only(a); lostw_once+= len(run(Q2,None))<len(Q2)
print('changed-faces rule of',N,': orders differ',diff,'; or vs drawn trimmed',diff3,'; a cut merges two faces it did not cut',un)
print('asked-again closed result, re-read by values with only end points: check would merge in',lostw)
print('changed-faces result re-read by values: check would merge in',lostw_once)
