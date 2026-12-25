import math,sys
eps=float(sys.argv[1]); out=open(sys.argv[2],'w'); g=lambda v:repr(float(v))
def P(l,z0,z1): return f"0,0,{g(z0)}/1,0,0/0,1,0/{g(z1-z0)}/"+' '.join(f"{g(x)},{g(y)}" for x,y in l)
def B(x0,x1,y0,y1,z0,z1): return P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)],z0,z1)
def S(l,y0,y1): return f"0,{g(y1)},0/1,0,0/0,0,1/{g(y1-y0)}/"+' '.join(f"{g(x)},{g(z)}" for x,z in l)
H=.002
for deg in (90,3,1,.3):
  s=0 if deg==90 else H/math.tan(math.radians(deg))
  for sg in ((1,) if deg==90 else (1,-1)):
    for h in (.3,-.3):
      for off in (0,30,-30,57,-57):       # where the wall stands against the corner, in eps
        for q in ('far','over'):
          e=.5+off*eps
          # L: y<1.5 everywhere, y>1.5 for x>.5 only; corner (.5,1.5)
          p=P([(-3,0),(5,0),(5,4),(.5,4),(.5,1.5),(-3,1.5)],0,1)
          n=B(-4,4,1.5,2.5,.6,1.9)
          m=S([(e-sg*s,1-H),(1.5,1-H),(1.5,1+H),(e+sg*s,1+H)],-1,2)
          t=B(3,6,2,5,0,1+h*eps) if q=='far' else B(-1,2,.5,1,.2,1+h*eps)
          out.write(f"d{deg}s{sg}h{h}o{off}{q}; p={p} & n={n} & m={m} & q={t}; U(p,n,m,q)\n")
