from lib import *
from n1 import col,con,az,R,W1,W2,K
from s2 import splitter
scenes={}
r2=math.sqrt(.5)
def sp(name,mk,a,b,c,ports=(0,)):
    for port in ports:
        def g(port=port):
            d=Doc(); n=splitter(d,mk(d),a,b,c); return sig(d,n,port=port)
        scenes[f'{name}_p{port}']=g
planes={'sl45':((0,2.2,0),(r2,-r2,0),(0,0,1)),'slo':((0,2.2,0),(-r2,-r2,0),(0,0,1)),'flat1':((0,1,0),(1,0,0),(0,0,1)),'flat3':((0,3,0),(1,0,0),(0,0,1)),'flat2':((0,1.8,0),(1,0,0),(0,0,1)),
 'axz':((0,0,.05),(1,0,0),(0,1,0)),'axx':((.1,0,0),(0,0,1),(0,1,0)),'gent':((0,2.,0),(.98,.19899748742132398,0),(0,0,1)),'on':((0,2.2,0),(0,r2,r2),(1,0,0))}
bodies={'uncut':lambda d,a,b:U(d,col(d,a,0),col(d,b,2)),
 'slot':lambda d,a,b:S(d,U(d,col(d,a,0),col(d,b,2)),K(d,-2,1.5,5)),
 'slotlow':lambda d,a,b:S(d,U(d,col(d,a,0),col(d,b,2)),K(d,-2,-1,2.5)),
 'post':lambda d,a,b:U(d,col(d,a,0),col(d,b,2),K(d,-2,1.5,5)),
 'one':lambda d,a,b:S(d,col(d,a,0,4),K(d,-2,1.5,5)),
 'tube':lambda d,a,b:S(d,U(d,col(d,a,0,2,.6),col(d,b,2,2,.6)),K(d,-2,1.5,5))}
for bn,bf in bodies.items():
  for a,b in ((90,0),(0,0),(200,10)):
    if bn=='one' and a!=90: continue
    for pn,pl in planes.items(): sp(f'{bn}_{a}_{b}_{pn}',lambda d,a=a,b=b,bf=bf:bf(d,a,b),*pl)
