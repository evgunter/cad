import math
A=lambda p:math.atan2(p[2],p[0])
pts={'ref':(0.95533649,0,-0.29552021),7:(0.13163738,2.55,-0.071913831),9:(0.17045229,2.4647364,-0.052727072),443:(0.14660276,2.53963,-0.045349549),427:(0.95533649,0,-0.29552021)}
a=.32175055
ax=(-3.5103302,2.5,1.9177022);d=(-0.87758256,6.1e-17,0.47942554)
for k,p in pts.items():
  r=math.hypot(p[0],p[2]); q=[p[i]-ax[i] for i in range(3)]; t=sum(q[i]*d[i] for i in range(3))
  cyl=math.sqrt(sum((q[i]-t*d[i])**2 for i in range(3)))-.05
  print(k,'az-ref (m at r)',(A(p)-A(pts['ref']))*r,'cone off',r*math.cos(a)-(3-p[1])*math.sin(a),'cyl off',cyl)
