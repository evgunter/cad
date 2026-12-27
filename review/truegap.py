"""python3 truegap.py faces out: the true least distance in the world of each pair of whole circles, by a search nested in a
search (least() of apartgen.py zooms both parameters at once and can stop short in a narrow valley), beside the answer."""
import sys,struct,numpy as np,collections
f=lambda s:struct.unpack('<d',struct.pack('<Q',int(s,16)))[0]
def curves(l):
    w=l.split(); i=14; out=[]
    for _ in range(int(w[13])):
        n=int(w[i]); i+=1
        for _ in range(n):
            r=w[i:i+18]; i+=18; x=[f(y) for y in r[1:14]]; c,nn,u=map(np.array,(x[0:3],x[3:6],x[6:9])); nn=nn/np.linalg.norm(nn); u=u-nn*(u@nn); u/=np.linalg.norm(u)
            out.append((c,u*x[9],np.cross(nn,u)*x[10]))
    return out
P=lambda k,t:k[0]+np.outer(np.cos(t),k[1])+np.outer(np.sin(t),k[2])
def inner(p,q,s,t):
    A=P(p,s)
    for _ in range(12):
        B=P(q,t); c,si=np.cos(t),np.sin(t); d1=-np.outer(si,q[1])+np.outer(c,q[2]); d2=-(B-q[0]); e=B-A
        g=(e*d1).sum(1); h=(d1*d1).sum(1)+(e*d2).sum(1); t=t-np.where(h>0,g/np.where(h>0,h,1),0)
    return np.sqrt(((P(q,t)-A)**2).sum(1)),t
def gap(p,q):
    s=np.linspace(0,2*np.pi,1441); tt=np.linspace(0,2*np.pi,1441)
    A,B=P(p,s),P(q,tt); D=(A**2).sum(1)[:,None]+(B**2).sum(1)[None]-2*A@B.T
    d,t=inner(p,q,s,tt[D.argmin(1)]); order=[i for i in range(1441) if d[i]<=d[i-1] and d[i]<=d[(i+1)%1441]]; best=1e99
    for i in sorted(order,key=lambda i:d[i])[:4]:
        c,h,t0=s[i],s[1],t[i]
        for _ in range(12):
            ss=np.linspace(c-h,c+h,41); dd,t1=inner(p,q,ss,np.full(41,t0)); j=dd.argmin(); c,t0=ss[j],t1[j]; h/=8; best=min(best,dd[j])
    return best
ans={}
for l in open(sys.argv[2]):
    if l[:2]=='F ': k=l.split()[1]
    if l[:3]=='qua': ans[k]='read' if l[4:6]=='OK' else ('refused' if 'EdgesApart' in l else 'other')
n=collections.Counter(); wrong=[]
for l in open(sys.argv[1]):
    k=l.split()[0]; c=curves(l)
    if len(c)!=2: continue
    g=gap(*c)*1e9; b=next(x for x in(1,2,5,8,10,11,12,15,20,50,1e9) if g<=x); n[(b,ans[k])]+=1
    if ans[k]=='refused' and g>10.5 or ans[k]=='read' and g<9.5: wrong.append((round(g,2),ans[k],k))
for k in sorted(n): print('true gap up to',k[0],'eps:',n[k],k[1])
print(len(wrong),*sorted(wrong)[:12],sep='\n')
