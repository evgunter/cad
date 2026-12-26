"""Offset past the held circle: re-hold at the new apex; is that apex ever far when the piece left is in the box?"""
import random,math
random.seed(1); worst=0;n=0
for _ in range(200000):
    k=10**random.uniform(-8,1); r=10**random.uniform(-3,3); H=10**random.uniform(-2,3); c=1/math.sqrt(1+k*k)
    d=-10**random.uniform(-4,3); r2=r+d*c          # radius at the held (smaller) end after an inward offset
    if r2<0 and r2+k*H>0: n+=1; worst=max(worst,(-r2/k)/H)   # held end passed the apex, far end has not
print(n,"offsets pass the held end and not the piece; new apex from the held circle, over the piece's height: worst",worst)
