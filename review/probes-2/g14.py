"corners the first head excused and this one does not, though nothing crosses them more than 10 eps away (exact)"
from g1 import *
for eps in (1e-6,1e-9,1.37e-12):
    R=random.Random(77); cs=[]
    while len(cs)<8000:
        k=R.choice('LAE')+R.choice('LAE'); k='LA' if k=='LL' else k; cs.append((k,)+corner(R,eps,k))
    q=[(eps,10.,c[3],c[1],c[2]) for c in cs]
    for lane in 'fi':
        n,o=ask(q,'h2',lane),ask(q,'head',lane); T=collections.Counter()
        for c,x,y in zip(cs,n,o):
            if not excused(y,c[3]) or excused(x,c[3]): T['still excused' if excused(x,c[3]) else 'not before']+=1; continue
            far=[z for z in seconds(c[1],c[2],(mpf(c[4][0]),mpf(c[4][1]))) if z[0]>10*eps]
            T['now %s, %s'%({'R':'refuses','P':'names','S':'run'}[x[0]],'crosses' if far else 'NOTHING crosses')+(' (ellipse)' if 'E' in c[0] else '')]+=1
        print(eps,lane,dict(T))
