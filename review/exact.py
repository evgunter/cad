from fractions import Fraction as F
a=(F(1.0),F(-1e-4)); c=F(10.0-0.8e-9); r=F(10.0)
lvl=lambda x,y: float((x*x+(y-c)**2-r*r)/(2*r))
print('at a',lvl(*a),'at v',lvl(F(0),F(0)))
lo,hi=F(0),F(1)
for _ in range(80):
    m=(lo+hi)/2
    if lvl(a[0]*m,a[1]*m)*lvl(F(0),F(0))>0: lo=m
    else: hi=m
print('crosses at x =',float(lo))
