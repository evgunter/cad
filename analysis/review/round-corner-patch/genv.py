"""genv.py <seed> <n> <out> : a plate rounded all over with a small void near a corner's patch; truth by distance to the solid r in"""
import sys; sys.argv.append("x"); exec(open('genc.py').read().split("S=open(")[0]); import itertools
S=open(out+'.txt','w'); j=0
while j<n:
    o=outline(); L=limit(o); h=1.0; r=float('%.6g'%(min(L,.5)*R.choice([.3,.5,.7,.85,.93]))); P=poly(o,900); E=er(P,r)
    if abs(E.area-exact(o,r)[0])>1e-5: continue
    for _ in range(8):
        i=R.randrange(len(o)); e=corner(o,i,r)[0]; q=R.choice([.002,.004]); 
        # a point near the patch's sphere, on either side of it
        d=np.array([R.gauss(0,1) for _ in range(3)]); d/=np.linalg.norm(d); d[2]=abs(d[2]); rho=r*R.choice([.9,1.03,1.05,1.1,1.2,1.3])
        x,y,z=e[0]+d[0]*rho,e[1]+d[1]*rho,h-r+d[2]*rho
        cs=[(x+a*q,y+b*q,z+c*q) for a,b,c in itertools.product((-1,1),repeat=3)]
        if any(c[2]>h-1e-3 or c[2]<.02 or not P.contains(Point(c[0],c[1])) or P.exterior.distance(Point(c[0],c[1]))<1e-3 for c in cs): continue
        ds=[math.hypot(E.distance(Point(c[0],c[1])),max(0,c[2]-(h-r),r-c[2])) for c in cs]
        if max(ds)<r-2e-3: k='stay'
        elif min(ds)>r+2e-3 : k='gone'
        else: k='cross' if max(ds)>r+1e-3 else None
        if k is None: continue
        t=truth(o,r,h,2,set(range(len(o))))-(2*q)**3
        S.write(f"v{sys.argv[1]}-{j}-{k}; plate; 1; {' '.join(f'{a},{b},{c}' for a,b,c in o)}; {r}; f; T B U; {R.randint(1,10**9)}; 0; 0.5; {t:.10f}; -; {x:.6f},{y:.6f},{z:.6f},{q}\n"); j+=1
