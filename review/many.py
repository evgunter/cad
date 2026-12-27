"""A zone with n windows: what the question of every two edges costs."""
from lib import *
import sys
n=int(sys.argv[1]); pl=Place(1.0,1.5); w=2*math.pi/n
loops=[[parallel(0,2*mp.pi,-0.5)],[parallel(2*mp.pi,0,0.5)]]+[chart([(i*w,-0.2),(i*w,0.2),(i*w+w/2,0.2),(i*w+w/2,-0.2)]) for i in range(n)]
print(line('many:%d'%n,pl,loops,[]))
