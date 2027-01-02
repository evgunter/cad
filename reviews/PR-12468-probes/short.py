# a short leg and a long one straight on, in an outline that stands away from the origin
from fuzz import *
for eps in('1.37e-12','1e-9'):
  for X in(50,300,900):
    for short,long_ in((.05,7),(.02,7),(.3,30),(.005,7),(.005,70)):
        r=random.Random(5); ps=[]
        for _ in range(1000):
            x,y,a=round(r.uniform(.9,1)*X,3),round(r.uniform(.9,1)*X,3),r.uniform(-3,3)
            ps.append([f'P {x} {y}',f'A {a!r}','L 3.0',f'U {math.pi/2!r}',f'L {short!r}','T',f'L {long_!r}',f'U {math.pi/2!r}','L 3.0'])
        res=[[h[-1][0]!='R' for h in run(w,ps,'close',eps=eps)] for w in('head','base')]
        print(eps,X,short,long_,'refused of 1000: head',res[0].count(False),'base',res[1].count(False))
