import sys,struct,collections
from mpmath import mpf
h=lambda s: struct.unpack('>d',bytes.fromhex(s))[0]
f=sys.argv[1]; names=['edge 1 start alone','edge 1 end alone','edge 1 turned alone','vertex 0 alone','vertex 1 alone','section 1 moved, loop closed']+['the ratio moves, loop closed','section 2 moved, loop closed']
T={l.split()[0]:[mpf(x) for x in l.split()[4:]] for l in open(f+'.truth')}
tot=collections.Counter();mi=collections.Counter();w={}
for l in open((sys.argv[2] if len(sys.argv)>2 else f)+'.rates'):
    p=l.split(); 
    if p[2]!='ok': tot['err '+p[3][:40]]+=1; continue
    v=[h(x) for x in p[3:]];t=T[p[0]];S=(len(t)-2)//2;k=int(p[1])
    for j,x in ((0,t[2+k]),(1,t[2+S+k])):
        lo,hi=v[4+2*j],v[5+2*j]; n=names[k]+[' area',' flux'][j]; tot[n]+=1; d=float(max(lo-x,x-hi))
        if d>1e-18: mi[n]+=1; w[n]=max(w.get(n,(0,)),(d,float(d/(hi-lo)),p[0],float(x),lo,hi))
for n in tot: print(n,mi[n],'of',tot[n],w.get(n,''))
