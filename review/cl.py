import sys; sys.path.insert(0,'/root/.local/share/cad-work/ovoid/rev-d2/review')
from judge import *
T=collections.Counter()
for l in open(sys.argv[1]):
    f=l.rstrip().split('|'); eps=h(f[1]); sh=[]
    for s in f[2].split(';'): w=s.split(); sh.append((w[0],[h(x) for x in w[1:]]))
    i,j=map(int,f[3].split()); n=len(sh); e=[]
    if (i+1)%n==j: e.append('10')
    if (j+1)%n==i: e.append('01')
    v=np.array(sh[i][1][2:4] if e and e[0]=='10' else sh[i][1][:2])
    r,w=judge(Span(sh[i],v),Span(sh[j],v),e,eps)
    k='+'.join(sorted({x[0] for x in r})) or 'parts'; T[(n,k)]+=1
    if not r or n==3:
        print(n,(i,j),k,[(a,round(float(b),3)) for a,b in r][:3])
        for s in sh: print('    ',s[0],['%.12g'%x for x in s[1]])
print(T)
