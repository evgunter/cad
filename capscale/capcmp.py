"""cmp.py A B: joins two runs by (binary,test,door,input)."""
import sys,os,collections as c
def load(d):
    r={};caps=c.defaultdict(lambda:(0,0,''));n=0
    for f in os.listdir(d):
        t=None
        for i,l in enumerate(open(os.path.join(d,f),errors='replace')):
            w=l.split()
            if not w: continue
            if w[0]=='T': t=(w[1],w[2]) if len(w)>2 else ('?','?')
            elif w[0]=='D' and len(w)==6:
                r.setdefault((t,w[1],w[3]),[]).append((i,int(w[2]),w[4],w[5])); n+=1
            elif w[0]=='C' and len(w)==4:
                k,cap,s=w[1],int(w[2]),int(w[3])
                if s*1.0/max(cap,1)>caps[k][1]*1.0/max(caps[k][0],1): caps[k]=(cap,s,t)
    return r,caps,n
if __name__=='__main__':
    A,ca,na=load(sys.argv[1]);B,cb,nb=load(sys.argv[2])
    st=c.defaultdict(c.Counter);hits=c.defaultdict(list);seen={}
    for k,a in A.items():
        t,door,inp=k;b=B.get(k)
        if len({x[2:] for x in a})>1: st[door]['A-ambiguous']+=1
        if b is None: st[door]['only A']+=1;continue
        x,y=a[0],b[0]
        if x[2]==y[2]=='A':
            st[door]['both']+=1
            if x[3]!=y[3]: st[door]['HIT']+=1;hits[t].append((x[0],x[1],door,inp,x[3],y[3]))
        elif x[2]==y[2]: st[door]['both refuse'+('' if x[3]==y[3] else ' other words')]+=1
        else: st[door]['A only answers' if x[2]=='A' else 'B only answers']+=1
    for k in B:
        if k not in A: st[k[1]]['only B']+=1
    print('calls',na,nb)
    for d in sorted(st): print(d,dict(st[d]))
    # deepest/first parting door of each test
    first=c.Counter();ex=c.defaultdict(list)
    for t,h in hits.items():
        h.sort();f=h[0];first[f[2]]+=1;ex[f[2]].append((t,f[3]))
    print('FIRST PARTING DOOR',dict(first))
    if '-v' in sys.argv:
        for d in ex:
            for e in ex[d][:int(os.environ.get('N','400'))]: print(d,e[0][0],e[0][1],e[1])
