# Every op's crossings at P over all its pairs, against the solids' own.
import sys,collections
c=collections.Counter(); ex={}
for f in sys.argv[1:]:
    link={}; n=collections.defaultdict(lambda:[0,0,0,0])
    for l in open(f):
        p=l.split()
        if l.startswith('LINK'): link[(p[1],p[2])]=int(p[3])
        elif l.startswith('LOG') and p[4]=='PAIR' and p[7]=='at=1.0000,1.2500,0.7500':
            q=n[(p[1],p[2],p[3])]; k=int(p[8][2:]); b=int(p[9].split('/')[1]); q[0]+=k-b; q[1]+=b; q[2]+=1; q[3]+=k%2
    for k,(a,b,pairs,odd) in n.items():
        if k[:2] not in link: continue
        # A run between two vertices of one solid is read at both, of both solids at all four.
        w=link[k[:2]]; got=w if any(a+x+(b-4*x)/2==w for x in range(0,b//4+1)) and b%2==0 else a+b/2
        t=('agree' if got==w else f'DIFFER got {a}+{b}/2 want {w}','odd vertices',odd,'pairs',pairs); c[t]+=1; ex.setdefault(t,k)
for t,n in sorted(c.items(),key=lambda x:-x[1])[:40]: print(n,*t,'e.g.',*ex[t])
