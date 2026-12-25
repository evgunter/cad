"""genm.py <seed> <n> <out> : what the base builds: rims, chamfers, flat corners of three edges, inward corners"""
import sys; a=sys.argv; exec(open('genc.py').read().split("S=open(")[0])
S=open(out+'.txt','w'); j=0
while j<n:
    k=R.choice([3,4,5,6]); flat=R.random()<.55; t=sorted(R.uniform(0,6.283) for _ in range(k))
    if min((t[(i+1)%k]-t[i])%6.2832 for i in range(k))<.35: continue
    o=[(round(R.uniform(.5,1.6)*math.cos(x),6),round(R.uniform(.5,1.6)*math.sin(x),6),0.0 if flat or R.random()<.4 else round(R.uniform(-.4,1),6)) for x in t]
    P=poly(o,100)
    if not P.is_valid or P.area<.3 or any(abs(turn(o,i))<.05 or abs(turn(o,i))>3 for i in range(k)): continue
    w=R.choice(['T','T B','B']) if not flat else R.choice(['T','T B U','T U','T '+' '.join(f'u{i}' for i in range(k) if R.random()<.5),'U'])
    r=round(R.choice([.01,.03,.08,.15]),4)
    S.write(f"m{a[1]}-{j}; {R.choice(['plate','plate','pocket']) if 'T' not in w else 'plate'}; 1; {' '.join(f'{x},{y},{q}' for x,y,q in o)}; {r}; {R.choice('fc')}; {w}; {R.randint(1,10**9)}; 0; .5; 0; {P.area*3+1e4}\n"); j+=1
