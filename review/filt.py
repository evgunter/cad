import sys; sys.path.insert(0,'/root/.local/share/cad-work/ovoid/rev-d2/review')
from judge import *
L=open(sys.argv[1]).read().split('\n'); n=b=0
for i,l in enumerate(L):
    if l.startswith('BAD'):
        c=parse(L[i+1].strip()); m=max(abs(x) for _,y in c['sh'] for x in y); n+=1
        if m<1e4: b+=1; print('%.3g'%m,l[:200],'\n   ',L[i+1].strip())
print(n,'bad,',b,'with coordinates and radii under 1e4 m')
