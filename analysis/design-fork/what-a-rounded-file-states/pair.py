# one class of 3 coaxial records A-B, B-C in every file order under snap.rs's rule (later moves; refuse if a kept surface moves or one moves twice)
from itertools import permutations
ok=[]
for o in permutations('ABC'):
    r={c:i for i,c in enumerate(o)}; mv=[];kp=[]
    for a,b in ('AB','BC'):
        k,m=(a,b) if r[a]<r[b] else (b,a); mv.append(m);kp.append(k)
    ok.append((''.join(o),len(set(mv))==2 and not set(mv)&set(kp)))
print(ok)
