import struct,collections,re,statistics as s
h=lambda x: struct.unpack('>d',bytes.fromhex(x))[0]
size={};kap={}
for l in open('p1.txt'):
    p=l.split()
    if p[0]=='case': c=p[1]
    if p[0]=='x': kap[c]=h(p[11])/h(p[10]); 
def load(f):
    o=collections.defaultdict(list)
    for l in open(f):
        p=l.split()
        if p[2]!='ok': continue
        v=[h(x) for x in p[3:]]
        for j in (0,1):
            z=max(abs(v[2*j]),abs(v[2*j+1]))
            o[kap[p[0]],j,p[1],p[0]]=(v[5+2*j]-v[4+2*j])
    return o
a,b=load('p1.base.rates'),load('p1.rates')
for lo,hi in ((1e-4,1e-2),(1e-2,.1),(.1,1),(1,1.0000001),(1.0000001,10),(10,100),(100,1e4)):
    for j in (0,1):
        K=[k for k in a if k in b and k[1]==j and lo<=k[0]<hi and a[k]>0]
        if not K: continue
        r=sorted(b[k]/a[k] for k in K); print('%g-%g'%(lo,hi),['area','flux'][j],len(K),'width ratio head/base: median %.1f worst tenth %.1f most %.3g'%(r[len(r)//2],r[len(r)*9//10],r[-1]), 'widest head %.2g base %.2g'%(max(b[k] for k in K),max(a[k] for k in K)))
print('--- seeds that keep each edge a section (9..13), width over the face size')
def load2(f):
    o=collections.defaultdict(list)
    for l in open(f):
        p=l.split()
        if p[2]!='ok' or p[1] not in('9','10','11','12','13'): continue
        v=[h(x) for x in p[3:]]
        for j in (0,1): o[j].append((kap[p[0]],(v[5+2*j]-v[4+2*j])/max(abs(v[2*j]),1e-300)))
    return o
A,B=load2('p1.base.rates'),load2('p1.rates')
for lo,hi in ((1e-4,1e-2),(1e-2,.1),(.1,1),(1,1.0000001),(1.0000001,10),(10,100),(100,1e4)):
    print('%g-%g'%(lo,hi),' | '.join('%s %.1e (%.1e)'%(n,x[len(x)//2],x[len(x)*9//10]) for n,x in (('area before',sorted(w for k,w in A[0] if lo<=k<hi)),('area after',sorted(w for k,w in B[0] if lo<=k<hi)),('flux before',sorted(w for k,w in A[1] if lo<=k<hi)),('flux after',sorted(w for k,w in B[1] if lo<=k<hi)))))
