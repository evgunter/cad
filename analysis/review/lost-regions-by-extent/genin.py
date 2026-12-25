"""genin.py <seed> <n> <out>: members that lie flush inside others, so that a step's result is the later member alone."""
import random,sys,time
import oracle; from importlib import util
src=open('genpart.py').read().split("def body(")[0].replace("sys.argv[3]","sys.argv[3]"); exec(src)
r=R.choice; S=open(out+'.txt','w'); O=open(out+'.oracle','w'); k=0; t0=time.time()
while k<n and time.time()-t0<60:
    z=(0,2); I=R.random()<.6; m={}
    a=(R.randint(0,1),R.randint(7,9)),(R.randint(0,1),R.randint(7,9)); m['a']=rect(*a[0],*a[1],z)
    b=(R.randint(2,3),R.randint(5,6)),(R.randint(2,3),R.randint(5,6))
    m['b']=rect(*b[0],*b[1],r([z,z,(0,1),(1,2)]))
    for c in 'cd'[:r([1,2,2])]:
        x,y=sp(1,9),sp(1,9); m[c]=rect(*x,*y,r([z,z,(0,3),(1,2)] if I else [(1,3),(1,3),z]))
    ks=list(m); e=r([('I','a','b',*( [('U',*ks[2:])] if len(ks)>3 else ks[2:])),('I',*ks)]) if I else ('U','b','a',*ks[2:])
    try: tb=oracle.table({a:b for a,(_,b) in m.items()},e)
    except (AssertionError,KeyError): continue
    if tb is None or not any('{' in x for x in tb): continue
    sh=lambda e:e if isinstance(e,str) else e[0]+'('+','.join(map(sh,e[1:]))+')'
    nm=f"n{sys.argv[1]}-{k}"; S.write(f"{nm}; "+' & '.join(f"{a}={s}" for a,(s,_) in m.items())+f"; {sh(e)}\n"); O.write(f"== {nm}\n"+'\n'.join(tb)+'\n'); k+=1
print(k)
