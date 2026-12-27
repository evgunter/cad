"""One loop, two consecutive edges that share a vertex and cross again at another point: a loop that crosses itself."""
from lib import *
i=0
for kap in (0.01,0.3,1.0,3.0,100.0):
    pl=Place(1.0,kap)
    for lat in (0.2,0.9):
        # B common; the great circle leaves it one way, the bowed one the other, and they cross at X, short of A and C
        P=lambda u,v:sph(mpf(u),None,mpf(v))
        B,X=P(0,lat),P(0.5,lat+0.1); g=unit(cross(B,X)); mid=unit(add(B,X))
        ma,mb=add(mul(g,mp.cos(mpf('0.3'))),mul(mid,mp.sin(mpf('0.3')))),add(mul(g,mp.cos(mpf('0.3'))),mul(mid,-mp.sin(mpf('0.3'))))
        def on(m,frac): # the point past X on the circle about m through B, X
            m=unit(m); d=dot(m,B); e1=sub(B,mul(m,d)); e2=cross(m,e1); t=mp.atan2(dot(X,e2),dot(X,e1))*frac
            return add(mul(m,d),add(mul(e1,mp.cos(t)),mul(e2,mp.sin(t))))
        A,C=on(ma,mpf('1.8')),on(mb,mpf('1.5'))
        lp=[Arc(A,B,mul(unit(ma),-1)),Arc(B,C,unit(mb)),Arc(C,A,cross(C,A))]
        for w,l in(('along',[lp]),('against',reverse([lp])),('hole',[cap(mpf('0.4'),mpf(0),mpf('-0.6'))[0]]+reverse([lp])),('hole2',[cap(mpf('0.4'),mpf(0),mpf('-0.6'))[0],lp])): print(line('eight-%s:%d:%g:%g'%(w,i,kap,lat),pl,l,[NP] if w!='along' else [])); i+=1
