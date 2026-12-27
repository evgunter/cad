import sys,collections
from compare import *
n=collections.Counter(); shown=0
for f in faces(sys.argv[1]):
    c=check(f,True); fam=f['id'].split(':')[0]; r=0 if f['R'][0]==0 else 1
    k='closed form' if r==0 else 'quadrature'; g=f['f64'] if r==0 else f['qua']
    ok='read' if not isinstance(g,str) else 'REFUSED '+g.split('{')[0]+[p for p in('LoopClosed','CircleOn','CircleFit','CircleAxisClass','RimRead::Fit','Cusp','') if p in g][0]
    n[(fam,'f64 sent to the '+k,ok)]+=1
    if 'REF' in ok and shown<14: shown+=1; print(f['id'],'off',mp.nstr(c['truth'][3],3),ok,'| quadrature:', 'read' if not isinstance(f['qua'],str) else f['qua'][:40])
    if r==0 and not isinstance(g,str) and max(c['f64'][0][1],0)>1e-9: print('   f64 area off by',c['f64'][0][1],f['id'])
for k,v in sorted(n.items()): print(v,k)
