"""usage: moved.py head.txt base.txt   what moved between two builds' readings"""
import sys
def rd(p):
    d={};c=None
    for l in open(p):
        t=l.split(None,1)
        if t[0]=='face': c=d.setdefault(t[1].strip(),{})
        elif len(t)==2: c[t[0]]=t[1].strip()
    return d
h,b=rd(sys.argv[1]),rd(sys.argv[2]); n={}; w={}
for f in h:
    for k in h[f]:
        x,y=h[f][k],b[f].get(k)
        same='same' if x==y else ('refused->read' if 'ERR' in y and 'ERR' not in x else 'read->refused' if 'ERR' in x and 'ERR' not in y else 'moved')
        n[k,same]=n.get((k,same),0)+1
        if same=='moved' and 'ERR' not in x:
            a,c=[[float(t) for t in z.split()] for z in(x,y)]
            r=max(abs(p-q)/max(abs(p),abs(q),1e-300) for p,q in zip(a,c)) if k!='d64' else max(abs(a[i]-c[i])/max(abs(a[i]),1e-300) for i in(0,2))
            if r>w.get(k,(0,))[0]: w[k]=(r,f,x,y)
print(n)
for k in w: print('most moved (relative; a dual by its values alone)',k,w[k])
