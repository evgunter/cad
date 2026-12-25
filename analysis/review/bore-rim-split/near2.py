from sp import *
def go(part,n,ph,psi,phi,e=0.0):
    k=scene(part,n,ph,psi,phi,e,mesh=False)[0]; return k[0]+' '+str(k[1])[:330]
for d in(1e-1,3e-2,1e-2,3e-3,1e-3,1e-4,1e-6,-1e-3,-1e-2): print('bore, touch',d,'rad from the rim vertex',go('bore',2,.4+d,.3,.4)[:420])
for part in('rod','boss+','blind'): print(part,go(part,2,.4+1e-3,.3,.4)[:200])
for psi in(.05,1.0,2.8,-.3): print('bore lean',psi,go('bore',2,.4+1e-3,psi,.4)[:160])
for e in(1e-6,1e-4,1e-3,1e-2,.05): print('plane further in by',e,go('bore',2,1.4,.3,.4,e)[:250])
for e in(-1e-6,-1e-3): print('plane out by',-e,go('bore',2,1.4,.3,.4,e)[:250])
