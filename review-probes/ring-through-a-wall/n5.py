from n4 import *
import n4
n4.scenes.clear(); scenes=n4.scenes
for a,b in ((90,0),(200,10)):
  for y in (1.6,1.8,2.0,2.2,2.5,2.8,3.2):
    for t in (20,45,70,-45):
      c,s=math.cos(math.radians(t)),math.sin(math.radians(t))
      sp(f'v_{a}_{b}_y{y}_t{t}',lambda d,a=a,b=b:bodies['slot'](d,a,b),(0,y,0),(c,-s,0),(0,0,1))
