# The seed Curve3::foot takes on an ellipse: the point's own unit-coordinate angle.
import math,random,sys
sys.path.insert(0,sys.argv[1]); from sim import run
random.seed(5); tot={}
ex=[]
for i in range(60000):
    b=random.uniform(.2,1); 
    q=(random.uniform(-1,1),random.uniform(-b,b))
    e=math.hypot(q[0],q[1]/b)
    if e>=1: continue
    W=random.choice([0,1e-9,1e-6,1e-3])
    sd=math.atan2(q[1]/b,q[0])%(2*math.pi)
    r=run(1.0,b,q,sd,W); d=tot.setdefault(W,[0,0,0]); d[0]+=1; d[1]+=r[3] is not None; 
    if r[2]!=r[3]: d[2]+=1; ex.append((b,q,W,r))
print(tot)
for x in ex[:12]: print(x)
