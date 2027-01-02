# wedge of half-angle a/2: printed tip anywhere within u of both planes; built tip at crossing
import math
u=1e-6
for a in (.05,.3): print(a,'tip gap up to',u/math.sin(a/2),'sliver thickness there <=',2*u)
