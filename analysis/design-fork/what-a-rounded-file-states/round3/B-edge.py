# a straight section of two planes th apart; the print wiggles within u of both. Best straight line vs print.
import numpy as np
t=np.linspace(0,1,201)
for th in (.3,.12,.05):
    for w in (1,2,4):
        s=1/np.sin(th/2)*np.sin(w*np.pi*t)   # sideways, where both planes are .. u off
        A=np.vstack([t,np.ones_like(t)]).T; W=np.ones_like(t)/201
        for _ in range(3000):
            c=np.linalg.lstsq(A*np.sqrt(W)[:,None],s*np.sqrt(W),rcond=None)[0]; r=abs(A@c-s); W*=r; W/=W.sum()
        print('angle',th,'half-waves',w,'no straight edge nearer than %.1f u (bound %.1f)'%(r.max(),np.sqrt((W*r*r).sum())))
