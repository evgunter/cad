import sys,struct,re
from fractions import Fraction as F
from collections import Counter
f=lambda h: F(struct.unpack('>d',bytes.fromhex(h))[0])
def det(a,b,c): return a[0]*(b[1]*c[2]-b[2]*c[1])-a[1]*(b[0]*c[2]-b[2]*c[0])+a[2]*(b[0]*c[1]-b[1]*c[0])
c=Counter(); wrong=[]; least=None
for l in open(sys.argv[1]):
    m=re.search(r'ROUND \S+ nudge.*',l)
    if m: l=m[0]
    if not l.startswith('ROUND') or 'nudge' not in l: 
        if l.startswith('ROUND'): c[l.strip()]+=1
        continue
    if len(l.split())<12: continue
    if len(l.split())!=12: c['unparsed']+=1; continue
    p=l.split(); nud=p[3]; r=p[5]; O,Q1,Q2,W1,W2=[[f(h) for h in v.split(',')] for v in p[6:11]]; v=p[11]
    n=[W1[1]*W2[2]-W1[2]*W2[1],W1[2]*W2[0]-W1[0]*W2[2],W1[0]*W2[1]-W1[1]*W2[0]]
    L=float(sum(x*x for x in n))**.5
    h1=sum(a*b for a,b in zip(n,Q1)); h2=sum(a*b for a,b in zip(n,Q2)); d2=float(h2)/L
    side='apart' if h1*h2>0 else 'on' if h2==0 else 'crosses'
    c[side,v]+=1
    sine=abs(d2)/(3*float(r))
    if v=='Embedded':
        if side!='apart': wrong.append((side,nud,r,d2))
        elif least is None or sine<least: least=sine
for k,n in sorted(c.items(),key=str): print(k,n)
print('least sine certified on the true side',least); print('certified on the other side:',len(wrong)); [print(' ',w) for w in sorted(wrong,key=lambda w:-abs(w[3]))[:12]]
