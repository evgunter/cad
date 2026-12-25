"""genslit.py <seed> <n> <out> <M|U> [max]: a plate (or an L, C, holed one) with grooves whose tips lie in its top
along grid lines, and boxes through the top. Writes <out>.txt and <out>.want: p's top pieces, box and walls, by N2's
text from the plan alone (cells and unit segments); reads nothing from the kernel."""
import random,sys
from collections import defaultdict
seed,n,out,op=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3],sys.argv[4]; MAX=int(sys.argv[5]) if len(sys.argv)>5 else 4
R=random.Random(seed); g=lambda v:repr(float(v)); W,H=9,7
def loops(ls,z0,dz): return f"0,0,{g(z0)}/1,0,0/0,1,0/{g(dz)}/"+'|'.join(' '.join(f"{g(x)},{g(y)}" for x,y in l) for l in ls)
def rect(x0,x1,y0,y1): return [(x0,y0),(x1,y0),(x1,y1),(x0,y1)]
PL={'plate':([rect(0,W,0,H)],lambda x,y:True),
 'ell':([[(0,0),(4,0),(4,3),(W,3),(W,H),(0,H)]],lambda x,y:not(x>=4 and y<3)),
 'cee':([[(0,0),(W,0),(W,2),(3,2),(3,5),(W,5),(W,H),(0,H)]],lambda x,y:not(x>=3 and 2<=y<5)),
 'hole':([rect(0,W,0,H),[(3,2),(3,5),(6,5),(6,2)]],lambda x,y:not(3<=x<6 and 2<=y<5))}
def groove(ax,c,a,b,wl,wr,up):
    t=5 if up else -1; l=[(c,1 if op=='F' else 2),(c-wl,t),(c+wr,t)]
    if up: l=[l[0],l[2],l[1]]
    if ax=='y': return f"0,{g(b)},0/1,0,0/0,0,1/{g(b-a)}/"+' '.join(f"{g(x)},{g(z)}" for x,z in l)
    return f"{g(a)},0,0/0,1,0/0,0,1/{g(b-a)}/"+' '.join(f"{g(x)},{g(z)}" for x,z in l)
def want(inp,gs,bs):
    cell={(x,y) for x in range(W) for y in range(H) if inp(x,y)}
    cut={c for c in cell if any(x0<=c[0]<x1 and y0<=c[1]<y1 for _,x0,x1,y0,y1 in bs)}
    seg={}   # (x,y,'y'|'x') unit segment from (x,y) -> grooves on it
    for k,ax,c,a,b,wl,wr in gs:
        for t in range(-1,12):
            if a<=t and t+1<=b:
                s=(c,t,'y') if ax=='y' else (t,c,'x')
                two=[(c-1,t),(c,t)] if ax=='y' else [(t,c-1),(t,c)]
                if all(q in cell for q in two): seg.setdefault(s,[]).append((k,wl,wr))
                elif any(q in cell-cut for q in two): return None   # a tip on the plate's rim: not this oracle's. Mode F: the plate is the floor of a pocket f, a tool's face
    par={}
    def f(a):
        par.setdefault(a,a)
        while par[a]!=a: a=par[a]
        return a
    for x,y in cut:
        for q in((x+1,y),(x,y+1),(x+1,y+1)): par[f(q)]=f((x,y))
    for x,y,d in seg: par[f((x+(d=='x'),y+(d=='y')))]=f((x,y))
    keep=cell-cut; left=set(keep); pcs=[]
    def nb(x,y): return (((x-1,y),(x,y,'y'),1),((x+1,y),(x+1,y,'y'),0),((x,y-1),(x,y,'x'),1),((x,y+1),(x,y+1,'x'),0))
    while left:
        s=[left.pop()]; P=set(s)
        while s:
            for q,e,_ in nb(*s.pop()):
                if q in left and e not in seg: left.remove(q); P.add(q); s.append(q)
        pcs.append(P)
    met=defaultdict(list)
    for i,P in enumerate(pcs):
        for x,y in P:
            for q,e,lo in nb(x,y):     # lo: the cell lies on the high side of the edge
                if e in seg:
                    w=sorted(((wr if lo else wl),k) for k,wl,wr in seg[e]); 
                    if len(w)>1 and w[-1][0]==w[-2][0]: return None
                    wall=f"{w[-1][1]}:s{'+' if lo else '-'}{'x' if e[2]=='y' else 'y'}"
                elif q in cut:
                    c=e[0] if e[2]=='y' else e[1]; ks=[k for k,x0,x1,y0,y1 in bs if c in((x0,x1) if e[2]=='y' else (y0,y1)) and x0<=q[0]<x1 and y0<=q[1]<y1]
                    if len(ks)!=1: return None
                    wall=f"{ks[0]}:{'x' if e[2]=='y' else 'y'}={c}"
                else: continue
                met[f(e[:2])].append((i,wall))
    ws=[set() for _ in pcs]
    for l in met.values():
        if len({i for i,_ in l})>1:
            for i,w in l: ws[i].add(w)
    return sorted("[%d %d %d %d] %s"%(min(x for x,_ in P),min(y for _,y in P),max(x for x,_ in P)+1,max(y for _,y in P)+1,' '.join(sorted(w))) for P,w in zip(pcs,ws))
T=open(out+'.txt','w'); O=open(out+'.want','w'); k=0; tries=0
while k<n and tries<200*n:
    tries+=1; kind=R.choice(['plate']*4+['ell','cee','hole']); lp,inp=PL[kind]; up=op=='U'; lp=lp[:1] if op=='F' else lp; inp=(lambda x,y,f=inp,k=kind:f(x,y)) ; kind='plate' if op=='F' and kind=='hole' else kind; lp,inp=PL[kind]
    q=R.randint(2,MAX); gs=[];bs=[]; wid=[.5,.75,1.25,1.5,1.75,2.25]; R.shuffle(wid); used=set(); spine=R.random()<.6; sc=R.randint(2,7)
    for i in range(q):
        nm='abcde'[i]
        if gs and R.random()<.4:
            for _ in range(20):
                x0=R.randint(-1,8);x1=min(10,x0+R.choice([1,1,2,3,10]));y0=R.randint(-1,6);y1=min(8,y0+R.choice([1,1,2,3,9]))
                cs={('x',x0),('x',x1),('y',y0),('y',y1)}
                if not cs&used: used|=cs; bs.append((nm,x0,x1,y0,y1)); break
        else:
            ax='y' if R.random()<.75 else 'x'; L=H if ax=='y' else W
            c=(sc if spine and ax=='y' else R.randint(1,(W if ax=='y' else H)-1)); a=R.choice([-1,-1,0,1,2,3,4,5]); b=R.choice([v for v in range(a+1,L+2)]+[L+1]*2)
            gs.append((nm,ax,c,a,b,wid[i],wid[(i+1)%6] if R.random()<.5 else wid[i]))
    if not gs: continue
    if len({(ax,c,wl) for _,ax,c,_,_,wl,_ in gs})<len(gs) or len({(ax,c,wr) for _,ax,c,_,_,_,wr in gs})<len(gs): continue
    w=want(inp,gs,bs)
    if w is None or (len(w)<2 and R.random()<.8): continue
    m=(["p="+loops([rect(-2,12,-2,10)],0,3),"f="+loops(lp,1,3)] if op=='F' else ["p="+loops(lp,0,2)])+[f"{nm}={groove(ax,c,a,b,wl,wr,up)}" for nm,ax,c,a,b,wl,wr in gs]+[f"{nm}={loops([rect(x0,x1,y0,y1)],.5 if op=='F' else 1,4 if op=='F' else 2)}" for nm,x0,x1,y0,y1 in bs]
    T.write(f"{op}{seed}-{k}{kind}; {' & '.join(m)}; {'M' if op=='F' else op}({','.join(['p']+(['f'] if op=='F' else [])+sorted(x[0] for x in gs+bs))})\n"); O.write(f"== {op}{seed}-{k}{kind}\n"+'\n'.join(w)+'\n'); k+=1
print(k,'shapes of',tries)
