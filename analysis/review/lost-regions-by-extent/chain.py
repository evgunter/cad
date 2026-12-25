import sys
eps=float(sys.argv[1]); out=open(sys.argv[2],'w'); g=lambda v:repr(float(v))
def P(l,z0,z1): return f"0,0,{g(z0)}/1,0,0/0,1,0/{g(z1-z0)}/"+' '.join(f"{g(x)},{g(y)}" for x,y in l)
def B(x0,x1,y0,y1,z0,z1): return P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1)
for n in (3,4,6,14):
  for st in (.3,.6,.9):
    for lay in ('over','abut'):
      m=[];L=[]
      for i in range(n):
        m.append(f"t{i}={B(2*i-(.3 if lay=='over' else 0),2*i+2,0,4,0,1+i*st*eps)}"); L.append(f"t{i}")
      bar=[f"w={B(-1,2*n+1,1.5,2.5,.5,1.7)}"]; one=[f"a={B(.5,1,-1,5,.6,1.6)}",f"b={B(2*n-1,2*n-.5,-1,5,.6,1.8)}"]
      out.write(f"n{n}s{st}{lay}-bar; {' & '.join(m+bar)}; U({','.join(L+['w'])})\n")
      out.write(f"n{n}s{st}{lay}-ends; {' & '.join(m+bar+one)}; U({','.join(L+['w','a','b'])})\n")
