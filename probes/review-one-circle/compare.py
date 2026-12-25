import sys,collections
def rd(f):
    d={}
    for l in open(f):
        p=[x.strip() for x in l.split(' | ')]
        if len(p)>=4: d[p[0],p[1]]=(p[2],int(p[3].split()[1]),p[4] if len(p)>4 else '')
    return d
b,h=rd(sys.argv[1]),rd(sys.argv[2]); ks=[k for k in h if k in b]
c=collections.Counter(); ex={}; more=[]
for k in ks:
    B,H=b[k],h[k]
    if B[0]!=H[0]:
        t=(B[0][:70],H[0][:70]); c[t]+=1; ex.setdefault(t,k)
    elif H[1]>B[1]: more.append((B[1],H[1],k,H[0][:30],H[2]))
print(len(ks),'shared ops; ok',sum(b[k][0]=='ok' for k in ks),'->',sum(h[k][0]=='ok' for k in ks),'open',sum(b[k][1] for k in ks),'->',sum(h[k][1] for k in ks),'wrong',sum('WRONG' in b[k][0] for k in ks),sum('WRONG' in h[k][0] for k in ks))
for t,n in c.most_common(): print(n,t,ex[t])
print('more open, same answer:',len(more))
for m in more[:8]: print(m)
if len(sys.argv)>3:
    print('--- lost'); 
    for k in ks:
        if b[k][0]=='ok' and h[k][0]!='ok' or 'Invariant' in h[k][0]: print(k,b[k][0][:60],'=>',h[k][0],h[k][2])
