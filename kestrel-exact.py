import sys, struct
from fractions import Fraction as F
from collections import Counter
f=lambda h: struct.unpack('>d',bytes.fromhex(h))[0]
def clip(poly,axis,sign,bound):
    out=[]
    n=len(poly)
    for i in range(n):
        a,b=poly[i],poly[(i+1)%n]
        pa,pb=sign*a[axis]-bound,sign*b[axis]-bound
        if pa<=0: out.append(a)
        if pa*pb<0:
            t=pa/(pa-pb); out.append((a[0]+t*(b[0]-a[0]),a[1]+t*(b[1]-a[1])))
    return out
def shoe(p):
    return sum(p[i][0]*p[(i+1)%len(p)][1]-p[(i+1)%len(p)][0]*p[i][1] for i in range(len(p)))/2 if len(p)>2 else F(0)
def wound(loops,u,v):
    # independent of Green over chords: signed triangle fan, each triangle clipped
    tot=F(0)
    for l in loops:
        for i in range(1,len(l)-1):
            t=[l[0],l[i],l[i+1]]
            for ax,s,b in((0,-1,-u[0]),(0,1,u[1]),(1,-1,-v[0]),(1,1,v[1])): t=clip(t,ax,s,b)
            tot+=shoe(t)
    return tot
c=Counter(); bad=Counter(); worst=Counter(); ex={}
for line in open(sys.argv[1]+'/covered.txt'):
    head,*ls=line.split('|'); h=head.split()
    k,tag=int(h[0]),h[1]; x=[f(z) for z in h[2:]]
    u=(F(x[0]),F(x[1])); v=(F(x[2]),F(x[3])); a=x[4:6]; w=x[6:8]
    loops=[]
    for l in ls:
        z=[F(f(q)) for q in l.split()]; loops.append(list(zip(z[::2],z[1::2])))
    t=wound(loops,u,v); whole=(u[1]-u[0])*(v[1]-v[0]); c[k,tag]+=1
    if whole==0: continue
    def fail(why):
        bad[k,tag,why]+=1; ex.setdefault((k,tag,why),(float(t),float(whole),a,w,line[:400]))
    if tag=='N':
        if t!=0: fail('none but wound %s'%('small' if abs(t)<whole*F(1,10**9) else 'BIG'))
    else:
        if not F(w[0])<=t<=F(w[1]): fail('wound')
        if tag=='W' and k!=6 and abs(t)!=whole: fail('whole')
        if tag=='P' and k!=6 and not F(a[0])<=abs(t)<=F(a[1]): fail('area')
        if tag=='P': worst[k]=max(worst[k],float((F(w[1])-F(w[0]))/whole))
print(sorted(c.items())); print('bad',dict(bad)); print('widest relative',dict(worst))
for e in list(ex.items())[:6]: print(e)
n=b=0; b2=0; tight=0
for line in open(sys.argv[1]+'/reach.txt'):
    lo,hi,at,m,r=[F(f(z)) for z in line.split()]
    p,q=at-lo,hi-at; n+=1
    true=(p*p+q*q)/(2*(hi-lo)); b+= m<true; b2+= r<max(p,q); tight=max(tight,float(m/true))
print('reach',n,'mean short',b,'greatest short',b2,'loosest',tight)
