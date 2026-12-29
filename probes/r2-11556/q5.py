from q3 import *
def both(n,b,c,low=sq): go(n,[(low,1,(0,0,0)),(b,.5,(0,0,1)),(c,.5,(0,0,1))],big,-.5,1.2)
B=math.tan(math.pi/8); q=.25
def R4(x0,y0,x1,y1,rs):
    c=[(x0,y0),(x1,y0),(x1,y1),(x0,y1)]; d=[(1,0),(0,1),(-1,0),(0,-1)]; o=[]
    for i,(x,y) in enumerate(c):
        if rs[i]: p=d[i-1]; o+=[(x-p[0]*q,y-p[1]*q,B),(x+d[i][0]*q,y+d[i][1]*q)]
        else: o+=[(x,y)]
    return loop(o)
for a,b in (("0110","1001"),("1001","0110"),("0100","1000"),("0110","0000"),("1111","1111"),("0110","1000"),("0000","1001")):
    f=lambda s:[c=="1" for c in s]
    both(f"left {a} right {b}",R4(0,0,2,3,f(a)),R4(2,0,4,3,f(b)))
both("inside a wide plate, 0110/1001",R4(0,0,2,3,(0,1,1,0)),R4(2,0,4,3,(1,0,0,1)),S(-1,-1,5,4))
both("two discs side by side on a slab",C(1,1.5,1),C(3,1.5,1))
both("two slots",slot(.5,.5,3.5,.5),slot(.5,1.5,3.5,.5),S(0,0,4,2))
