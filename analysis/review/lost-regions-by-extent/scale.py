# n-member unions: a plate and n-1 crossing walls/posts on it
import sys
def P(x0,x1,y0,y1,z0,z1): return f"0,0,{z0}/1,0,0/0,1,0/{z1-z0}/{x0},{y0} {x1},{y0} {x1},{y1} {x0},{y1}"
for n in (5,10,20,50,100):
  for kind in ('walls','posts'):
    L=2*n+2; m=[f"p={P(0,L,0,10,0,2)}"]
    for i in range(n-1):
        x=2*i+1
        m.append(f"m{i}={P(x,x+1,-1,11,1,3)}" if kind=='walls' else f"m{i}={P(x,x+1,3,5,1,3)}")
    open(f"shapes/sc_{kind}_{n}.txt",'w').write(f"{kind}{n}; {' & '.join(m)}; U({','.join(['p']+['m%d'%i for i in range(n-1)])})\n")
