from q3 import *
S3=lambda a,b,c: [(a,1,(0,0,0)),(b,.5,(0,0,1)),(c,.5,(0,0,1))]
for n,p in (("SQUARE side by side",S3(sq,S(0,0,2,3),S(2,0,4,3))),("square on wide, side by side inside",S3(S(-1,-1,5,4),S(0,0,2,3),S(2,0,4,3))),
  ("rounded side by side, inside",S3(S(-1,-1,5,4),rr(0,0,2,3,.25),rr(2,0,4,3,.25))),("one-corner side by side",S3(sq,loop([(0,0),(2,0),(2,2.75,math.tan(math.pi/8)),(1.75,3),(0,3)]),S(2,0,4,3))),
  ("far corners round",S3(sq,loop([(0,0),(2,0),(2,3),(.25,3,math.tan(math.pi/8)),(0,2.75)]),S(2,0,4,3))),("rounded side by side",S3(sq,rr(0,0,2,3,.25),rr(2,0,4,3,.25)))):
    for zt,ht in ((-.5,1.2),(-1.2,.25)): go(n,p,big,zt,ht)
