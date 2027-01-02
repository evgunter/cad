import json,subprocess,os,sys
from mpmath import *
mp.dps=50
from oracle import truth
L=[];J=[]
i=0
for k in (0.01,0.03,0.1,1.5,30.0):
  for off in (5e-10,1e-11):
    for (l,d) in ((0.,.3),(1.3,.5)):
        L.append(f'{i} 1e-09 1.0 {k} 0. 0. 0. 0. 0. 0 1 0 1 {l} 0.4 {d} {int(l==0)} 1 0 0. 0. {off}')
        J.append(dict(id=i,kind='cap',head=[1.,k,0.,0.,0.,0.,0.],against=False,offs=1,loops=[[0,[dict(n=[l,.4,d],off=[0.,0.,off])]]])); i+=1
open('X.txt','w').write('\n'.join(L)+'\n'); open('X.json','w').write('\n'.join(map(json.dumps,J))+'\n')
subprocess.run(['v/bin/python','oracle.py','X.json','X.truth'])
subprocess.run(['./head1.bin','b5'],env=dict(os.environ,B5_IN='X.txt',B5_OUT='X.head'),stdout=subprocess.DEVNULL)
b={}
for l in open('X.head'):
    w=l.split()
    if w[0]=='b': b[int(w[1]),int(w[2])]=list(map(float,w[3:]))
    if w[0]=='d': b['d',int(w[1]),int(w[2])]=float(w[3])
def area(k,d,off):  # parallel: foot by Newton, area in closed form
    r,z=sqrt(1-d*d),k*d+off
    t=findroot(lambda t:(r/(1+t))**2+(z/(k*k+t)*k)**2-1,0)
    s=z/(k*k+t)*k
    W=lambda s: quad(lambda x:sqrt(k*k*(1-x*x)+x*x),[s,1])
    return 2*pi*W(s)
T={json.loads(l)['id']:json.loads(l) for l in open('X.truth')}
for c in J:
    k,(l,_,d),off=c['head'][1],c['loops'][0][1][0]['n'],c['loops'][0][1][0]['off'][2]
    for s,nm in ((1,'k'),(9,'d')):
        t=mpf(T[c['id']]['rate'][s][0])
        x=''
        if l==0:
            k_,d_,o=mpf(k),mpf(d),mpf(off);h=mpf(10)**-15
            x=nstr((area(k_+h,d_,o)-area(k_-h,d_,o))/(2*h) if s==1 else (area(k_,d_+h,o)-area(k_,d_-h,o))/(2*h),17)
        lo,hi=b[c['id'],s][:2]
        print(k,off,'parallel' if l==0 else 'aslant',nm,nstr(t,17),x,'Newton |',lo,hi,'out by %.1e width %.1e'%(float(max(lo-t,t-hi)),hi-lo))
