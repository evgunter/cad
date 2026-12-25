from scan1 import *
S=[(p,n,ph,psi,phi) for p in('bore','cbore','boss+','rod') for n,ph in((None,0),(2,.4),(3,1.1)) for psi in(.05,.3,1.2,2.8) for phi in(.7,2.2)]
c=collections.Counter()
with X(2) as x:
    for a,(k,v) in x.map(job,S): c[(k,re.sub(r'[0-9a-f]{12}|[-\d.e]+','#',str(v))[:150] if k!='OK' else str([h[4:] if h!='empty' else h for h in v]))]+=1
for k,n in c.most_common(): print(n,k)
