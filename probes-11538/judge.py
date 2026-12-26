import sys,math
def seams(n): return [0.0] if n==1 else [0.0,math.pi] if n==2 else [math.pi+2*math.pi*i/n for i in range(n)]
def order(k,a,b,cut):
    R=k.get('R',10)-a; r=k['r']+(b if cut else -b); off=k.get('off',0)
    out=[]
    for side in ([1,-1] if not k.get('from') is not None else [1]):
        c=[]
        for i,s in enumerate(seams(int(k.get('nh',2)))): c.append((k.get('sh',0)+s)%(2*math.pi)); 
        pts=[(t,('h',i)) for i,t in enumerate(c)]
        near=[]
        for i,s in enumerate(seams(int(k.get('nr',2)))):
            ph=k.get('sr',0)+s-k.get('az',0)
            if math.cos(ph)*side<=1e-12: continue
            q=(R*math.sin(ph)-off)/r
            near.append(abs(q)-1)
            if abs(q)<1:
                a1=math.asin(q); pts+=[(a1%(2*math.pi),('r',i,0)),((math.pi-a1)%(2*math.pi),('r',i,1))]
        pts.sort(); names=[p[1] for p in pts]
        j=names.index(('h',0)); names=names[j:]+names[:j]
        gap=min([ (pts[(i+1)%len(pts)][0]-pts[i][0])%(2*math.pi) for i in range(len(pts))]) if len(pts)>1 else 9
        out.append((tuple(names),gap))
    return out
def parse(l):
    k={}
    for kv in l.split():
        a,b=kv.split('=')
        try:k[a]=float(b)
        except: k[a]=b
    return k
if __name__=='__main__':
    for l in open(sys.argv[1]):
        spec,res=l.rstrip().split(' => ',1)
        k=parse(spec); t=k.get('t',.5); m=k.get('mode','shell'); cut=k.get('op','cut')=='cut'
        a,b=(t,0) if m=='wall' else (0,t) if m=='hole' else (t,t)
        try:
            o0,o1=order(k,0,0,cut),order(k,a,b,cut)
            same=[x[0] for x in o0]==[x[0] for x in o1]; gap=min(x[1] for x in o0+o1)
        except Exception as e: same,gap=repr(e),0
        for part in res.split(' || '):
            ref='REFUSES' in part; b='BUILDS' in part
            bad=any(w in part for w in('WRONG','RED','OFF','NOT-FIN','PANIC'))
            if bad or (ref and same==True) or (b and same!=True) or not(ref or b):
                print('order kept' if same==True else 'ORDER CHANGES',f'gap={gap:.3f}',spec,'=>',part[:330]); print()
