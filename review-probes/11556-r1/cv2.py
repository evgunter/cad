# cut by an assembly of parts at rest against the cut by their union: volume, area, faces; 2 and 3 parts, both orders, offsets
from cuts import *
from measuring import pinned
import random,collections,time
def cut(parts,bl,z,h,mode,order):
    doc=Doc(); nb=doc.insert(Node.extrude(prof(doc,bl),L(h*m))); sp=doc.space(nb); ps=[]
    for i in order:
        q,at=parts[i]; ps.append(placed(doc,q(doc),slid(at[0],at[1],at[2]-z),sp))
    t=doc.assemble(ps) if mode=='asm' else doc.insert(Node.union(ps))
    n=doc.insert(Node.subtract(nb,t))
    try:
        v=evaluate(doc).value(n).body(); b=pinned(v)
        try: nf=len(list(v.faces()))
        except Exception: nf=None
        return ('built',round(b.volume,7),nf)
    except BaseException as e:
        if type(e).__name__=='PanicException': return ('PANIC',str(e)[:90])
        return ((getattr(e,'inner_kind','')or type(e).__name__),str(e).split('refused: ')[-1][:140])
def cmp(name,parts,bl,z,h,c):
    a=cut(parts,bl,z,h,'asm',range(len(parts))); r=cut(parts,bl,z,h,'asm',range(len(parts)-1,-1,-1)); u=cut(parts,bl,z,h,'u',range(len(parts)))
    c[(a[0],r[0],u[0])]+=1
    if LOG: print('LOG',name,'|',a[0],'|',r[0],'|',u[0],flush=True)
    if a[0]=='built' and u[0]=='built' and a!=u or a[0]=='built' and r[0]=='built' and a!=r: print('!! differ',name,a,r,u,flush=True)
    elif a[0]!=r[0] or (a[0]!='built' and 'unsupported_seam' not in a[0]): print('?',name,a,r[0],u[0],flush=True)
c=collections.Counter(); LOG=len(sys.argv)>3; N=int(sys.argv[3]) if LOG else 0
if sys.argv[1]=='2':
    for pn,(a,b) in pairs.items():
        for qn,(bl,z,h) in poses.items(): cmp((pn,qn),[(a,(0,0,0)),(b,(0,0,1))],bl,z,h,c)
else:
    r=random.Random(int(sys.argv[1])); t0=time.time()
    sh={'rnd':Q(lambda:[rnd(0,0,4,3,.5)]),'sq':Q(lambda:[rect(0,0,4,3)]),'r1':Q(lambda:[r1(0,0,4,3,.5)]),'post':Q(lambda:[circ(.5,1.5,.5)]),'post2':Q(lambda:[circ(3.5,1,1)]),'half':Q(lambda:[loop([(1,0),(3,0,1)])]),'strip':Q(lambda:[rect(0,0,4,1)]),'hole':Q(lambda:[rect(0,0,4,3),circ(2,1.5,.5)])}
    n=0
    while (n<N if LOG else time.time()-t0<float(sys.argv[2])):
        n+=1
        k=r.choice([2,3,3]); ns=[r.choice(list(sh)) for _ in range(k)]; off=[(r.choice([0,0,0,.5]),r.choice([0,0,.25]),i) for i in range(k)]
        qn=r.choice(['a','b','c','d','e']); bl,z,h={'a':(rect(-2,-2,6,5),.5,1),'b':(rect(-2,-2,6,5),-.5,k+1),'c':(rect(-2,-2,6,5),.25,.5),'d':(rect(0,0,4,3),-.5,k+1),'e':(rect(-2,-2,1.9,1.2),.5,1.7)}[qn]
        cmp((ns,off,qn),[(sh[s],o) for s,o in zip(ns,off)],bl,z,h,c)
print(); [print(v,k) for k,v in c.items()]
