import sys,collections
def rd(f):
    r={}
    for l in open(f):
        k,*v=l.strip().split(' | ')
        r[k]=[x for x in v]
    return r
a,b=rd(sys.argv[1]),rd(sys.argv[2])
c=collections.Counter(); ex={}; same=0
for k in a:
    if k not in b: continue
    A=[x for x in a[k] if x[0]!='#']; B=[x for x in b[k] if x[0]!='#']
    if A==B: same+=1; continue
    if len(A)!=len(B): c['BUILD',A[0][:20],B[0][:20]]+=1; ex.setdefault(('BUILD',A[0][:20],B[0][:20]),k); continue
    for x,y in zip(A,B):
        if x!=y:
            t=(x.split('=',1)[1].split(' ')[0][:48],y.split('=',1)[1].split(' ')[0][:48]); c[t]+=1; ex.setdefault(t,[]).append(k+' '+x.split('=')[0]) if not isinstance(ex.get(t),str) else 0
print(len(set(a)&set(b)),'docs, same',same)
for t,n in c.most_common(40): print(n,t[0],'->',t[-1],ex[t][:3])
