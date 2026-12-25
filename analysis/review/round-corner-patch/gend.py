"""gend.py <seed> <n> <out> : random subsets of a prism's edges; no truth but bounds (whole, all rounded)."""
import sys; a=sys.argv; exec(open('genc.py').read().split("S=open(")[0])
S=open(out+'.txt','w')
for j in range(n):
    o=outline(); L=limit(o); h=R.choice([.3,1,2]); m=R.choice(['plate','plate','pocket']); k=len(o)
    lim=min(L,h/2); r=float('%.6g'%(lim*R.choice([.1,.3,.6,.85]))); c=R.randrange(k)
    q=R.random()
    if q<.4: w=[f't{c}',f't{(c-1)%k}',f'u{c}']+[x for x in [f'u{i}' for i in range(k)] if R.random()<.3]
    else: w=[f'{a}{i}' for a in 'tbu' for i in range(k) if R.random()<.65]
    if m=='pocket': w=[x.replace('t','b') for x in w]
    w=sorted(set(w)); 
    if not w: w=['u0']
    P=poly(o); lo=truth(o,r,h,2,set(range(k))); hi=P.area*h
    if m=='pocket': lo,hi=18*18*(1+2*h)-hi,18*18*(1+2*h)-lo
    S.write(f"d{sys.argv[1]}-{j}; {m}; {h}; {' '.join(f'{x},{y},{q}' for x,y,q in o)}; {r}; {R.choice('fffc')}; {' '.join(w)}; {R.randint(1,10**9)}; 0; {r/lim:.3f}; {lo:.8f}; {hi:.8f}\n")
