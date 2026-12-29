import gzip,glob,collections
def rd(p):
    d={}
    for f in glob.glob(p):
        for l in gzip.open(f,"rt"):
            t=l.rstrip('\n').split('|')
            if len(t)==6: d[tuple(t[:5])]=t[5]
    return d
M,N=rd('before.txt.gz'),rd('after.txt.gz'); K=M.keys()&N.keys()
b=lambda D,k:D[k]=='built'
print('requests',len(K),'before',sum(b(M,k) for k in K),'after',sum(b(N,k) for k in K),'lost',sum(b(M,k) and not b(N,k) for k in K),'panic',sum('PANIC' in N[k] for k in K))
for k in sorted(K):
    if b(M,k) and not b(N,k): print('LOST',k,N[k])
g=collections.Counter(); 
for k in K:
    if k[1] in('foot','mouth') and not b(N,k): g[(k[0],k[1],N[k][:60])]+=1
for k,v in g.most_common(25): print(v,k)
