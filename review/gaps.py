"""the world gap at each junction of a face of the harness's output, and each edge's kind"""
import sys
from compare import d
from lib import *
def rd(path,want):
    on=False; es=[]
    for l in open(path):
        w=l.split()
        if w[0]=='F': on=w[1].startswith(want); F=w
        elif w[0]=='E' and on:
            v=[d(x) for x in w[1:14]]; fw=int(w[14]); p=[d(x) for x in w[15:18]]
            c,n,u=tuple(v[0:3]),unit(tuple(v[3:6])),tuple(v[6:9]); r1,r2,t0,t1=v[9:13]; u=unit(sub(u,mul(n,dot(u,n)))); q=cross(n,u)
            f=lambda t:add(c,add(mul(u,r1*mp.cos(t)),mul(q,r2*mp.sin(t))))
            a,b=(t0,t1) if fw else (t1,t0); es.append((f(a),f(b),tuple(p),r1,r2,t1-t0))
        elif w[0]=='L' and on:
            for e,g in zip(es,es[1:]+es[:1]): print('  end-start gap %.3e  end-vertex %.3e start-vertex %.3e  r %.4g %.4g turn %.4g'%(norm(sub(e[1],g[0])),norm(sub(e[1],g[2])),norm(sub(e[0],e[2])),e[3],e[4],e[5]))
            es=[]
            print('  -')
for w in sys.argv[2:]: print(w); rd(sys.argv[1],w)
