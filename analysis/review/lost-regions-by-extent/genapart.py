"""genapart.py <seed> <n> <out>: a cover over all of one merged top and parts of two others, which stand apart."""
import random,sys,time
import oracle
exec(open('genpart.py').read().split("def body(")[0]); S=open(out+'.txt','w'); O=open(out+'.oracle','w'); k=0; t0=time.time()
while k<n and time.time()-t0<60:
    x1,x2=R.randint(2,4),R.randint(5,6); h=R.randint(2,4); z=(0,2); H=lambda:R.choice([h,h,h-1])
    m={'b':rect(0,x1,0,H(),z),'c':rect(x1,x2,0,H(),z),'d':rect(x2-R.choice([0,1,1]),9,0,H(),z)}
    if R.random()<.7: m['k']=rect(R.choice([0,0,1,x1]),R.choice([9,9,8,x2]),h,h+R.randint(1,3),z)
    a0,a1=R.randint(1,x1),R.randint(x2,8); m['a']=rect(a0,a1,R.choice([-1,-1,0,1]),R.choice([h,h,h-1 or 1,h+1]),(1,3))
    e0=R.randint(0,8); m['e']=rect(e0,R.randint(e0+1,9),R.choice([-1,0,h-1]),R.choice([h,h+1,h+4]),(1,4))
    if R.random()<.4: q=R.randint(0,8); m['g']=rect(q,q+1,-1,R.choice([h,h+4]),(1,3))
    if any(p[0]>=p[1] or p[2]>=p[3] for _,b in m.values() for p in b): continue
    try: tb=oracle.table({a:b for a,(_,b) in m.items()},('U',*m))
    except (AssertionError,KeyError): continue
    if tb is None or sum('{' in x for x in tb)<2: continue
    nm=f"q{sys.argv[1]}-{k}"; S.write(f"{nm}; "+' & '.join(f"{a}={s}" for a,(s,_) in m.items())+f"; U({','.join(m)})\n"); O.write(f"== {nm}\n"+'\n'.join(tb)+'\n'); k+=1
print(k)
