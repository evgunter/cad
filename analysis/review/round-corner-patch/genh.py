"""genh.py <seed> <n> <out>: a plate's top and one or all uprights; a blind hole from below ending near a patch, in what goes or in what stays"""
import sys; sys.argv.append("x"); exec(open('genc.py').read().split("S=open(")[0]); import itertools
S=open(out+'.txt','w'); j=0; q=.001
while j<n:
    o=outline(); L=limit(o); r=float('%.6g'%(min(L,.8)*R.choice([.3,.5,.7,.85]))); P=poly(o,900); E=er(P,r)
    if abs(E.area-exact(o,r)[0])>1e-5: continue
    for _ in range(12):
        i=R.randrange(len(o)); a=R.uniform(0,6.283); d=r*R.uniform(0,1.8); x,y=o[i][0]+d*math.cos(a),o[i][1]+d*math.sin(a); z=1-r*R.choice([.05,.15,.3,.5])
        p=Point(x,y)
        if not P.contains(p) or P.exterior.distance(p)<.004: continue
        cs=[math.hypot(E.distance(Point(x+u*q,y+v*q)),max(0,z+q-1+r)) for u in(-1,1) for v in(-1,1)]
        k='gone' if min(cs)>r*1.02+.001 else 'stay' if max(cs)<r*.97-.001 else None
        if not k or not P.exterior.distance(p)<9: continue
        # below the top's band the hole must clear the upright's strip: inside the outline rounded at every corner
        if E.distance(p)>r-.004: continue
        S.write(f"h{sys.argv[1]}-{j}-{k}; plate; 1; {' '.join(f'{a},{b},{c}' for a,b,c in o)}; {r}; f; {R.choice(['T U','T u%d'%i])}; {R.randint(1,10**9)}; 0; .5; 0; -; {x:.6f},{y:.6f},{z:.6f},{q},-0.5\n"); j+=1
