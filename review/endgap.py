"""python3 endgap.py faces ids..: for a loop, each edge pair that shares one vertex: the least world distance from each one's far end to the other arc."""
import sys,struct,numpy as np
f=lambda s:struct.unpack('<d',struct.pack('<Q',int(s,16)))[0]
for l in open(sys.argv[1]):
    w=l.split()
    if not any(w[0].startswith(x) for x in sys.argv[2:]): continue
    i=14; E=[]
    n=int(w[i]); i+=1
    for _ in range(n):
        r=w[i:i+18]; i+=18; x=[f(y) for y in r[1:14]]; c,nn,u=map(np.array,(x[0:3],x[3:6],x[6:9])); nn/=np.linalg.norm(nn); u=u-nn*(u@nn); u/=np.linalg.norm(u)
        E.append((c,u*x[9],np.cross(nn,u)*x[10],x[11],x[12],r[14]))
    P=lambda e,t:e[0]+np.outer(np.cos(t),e[1])+np.outer(np.sin(t),e[2])
    ends=lambda e:(e[3],e[4]) if e[5]=='1' else (e[4],e[3])
    def d(x,e):
        t=np.linspace(e[3],e[4],20001); 
        for _ in range(7):
            q=np.linalg.norm(P(e,t)-x,axis=1); j=q.argmin(); h=t[1]-t[0]; t=np.clip(np.linspace(t[j]-h,t[j]+h,201),e[3],e[4])
        return q.min()
    for a in range(n):
        b=(a+1)%n; p,q=E[a],E[b]
        print(w[0],a,b,'far ends to the other arc, in eps:',d(P(p,[ends(p)[0]])[0],q)*1e9,d(P(q,[ends(q)[1]])[0],p)*1e9)
