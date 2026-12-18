import sys,collections
K=10.0
def load(fn):
    b={};p={};occ={}
    for l in open(fn):
        r=l.rstrip('\n').split('\t')
        if r[0]=='build': b[tuple(r[1:5])]=r[5]
        elif r[0]=='pt':
            k=tuple(r[1:7]); n=occ.get(k,0); occ[k]=n+1
            p[k+(n,)]=(float(r[7]),r[8])
    return b,p
bb,bp=load(sys.argv[1]); hb,hp=load(sys.argv[2])
print('builds base',collections.Counter(v.split(':')[0] for v in bb.values()),'head',collections.Counter(v.split(':')[0] for v in hb.values()))
for k in sorted(set(bb)|set(hb)):
    if bb.get(k)!=hb.get(k): print('BUILD MOVED',k,bb.get(k),'->',hb.get(k))
    elif bb.get(k)!='ok': print('build refused both',k,bb[k][:70])
def wrong(truth,v,eps):
    if abs(truth)<=2*K*eps: return False
    return (v=='In' and truth>0) or (v=='Out' and truth<0)
tb=collections.Counter(); mv=collections.Counter(); ex=[]
for k,(truth,vb) in bp.items():
    eps=float(k[1])
    for name,d in (('base',bp),('head',hp)):
        if k not in d: continue
        t,v=d[k]; out=abs(t)>2*K*eps
        tb[(name,k[0],'n')]+=1
        if wrong(t,v,eps): tb[(name,k[0],'WRONG')]+=1; ex.append((name,k,t,v))
        if v.startswith('refused'): tb[(name,k[0],'refused_out' if out else 'refused_in')]+=1
    if k in hp:
        vh=hp[k][1]
        if vb!=vh:
            out=abs(truth)>2*K*eps
            mv[(k[0],k[4],'out' if out else 'in',vb,vh)]+=1
            if out and len(ex)<60 and vh.startswith('refused'): ex.append(('NEWREF',k,truth,vb+'->'+vh))
for k in sorted(tb): print(k,tb[k])
for k in sorted(mv): print('MOVED',k,mv[k])
for e in ex[:40]: print(e)
