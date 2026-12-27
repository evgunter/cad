import sys
from math import *
N='/tmp/claude-0/s/931986972901/scratchpad/n4/w/'
import numpy as np
xs=np.polynomial.legendre.leggauss(300)
def seg(lo,hi): return (hi-lo)/2*xs[0]+(hi+lo)/2,(hi-lo)/2*xs[1]
for tag in ('1e-067','1e-096','1.37e-129'):
  n=0;worst=0
  for r,o in zip(open(N+'bbrick'+tag+'.in').read().splitlines(),open(N+'bbrick'+tag+'.out').read().splitlines()):
    if ('OK' not in o and 'EMPTY' not in o) or 'ERR' in o or 'PANIC' in o: continue
    h=r.split('|')[0].split(); a,c=float(h[1]),float(h[2]); b=[float(x) for x in r.split('|')[1].split()]
    I=0
    if max(b[2],-c)<min(b[3],c):
        y,wy=seg(max(b[2],-c),min(b[3],c)); rr=np.sqrt(np.maximum(a*a*(1-(y/c)**2),0))
        x0=np.maximum(b[0],-rr); x1=np.minimum(b[1],rr); hw=np.maximum(x1-x0,0)/2
        X=hw[:,None]*xs[0][None,:]+((x0+x1)/2)[:,None]
        z=np.sqrt(np.maximum((rr**2)[:,None]-X*X,0))
        I=float(np.sum(wy*hw*np.sum(xs[1][None,:]*np.maximum(np.minimum(b[5],z)-np.maximum(b[4],-z),0),axis=1)))
    V=4*pi*a*a*c/3; B=(b[1]-b[0])*(b[3]-b[2])*(b[5]-b[4]); want={'-':V-I,'&':I,'r':B-I,'+':V+B-I}[h[0]]
    got=0 if 'EMPTY' in o else sum(float(x.split()[2]) for x in o.split(';')[1:] if 'OK' in x)
    d=abs(got-want)/max(V,B); n+=1; worst=max(worst,d)
    if d>1e-5: print('OFF',tag,d,got,want,r[:200],o[-60:])
  print(tag,n,worst)
