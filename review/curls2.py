"""curls.py over 600 random shapes, the lenses from large to 1e-6, anywhere on the spheroid."""
from lib import *
exec(open('curls.py').read().split('i=0')[0]); rng=random.Random(9); i=0
while i<600:
    kap=rng.choice([0.01,0.1,1.0,1.5,10.0,100.0]); pl=Place(rng.choice([.2,1.,5.]),kap); c=unit(V(*[rng.gauss(0,1) for _ in range(3)])); k=mpf(10**rng.uniform(-2.3,-0.5)); s=lambda x,y:S(x,y-0.8,c,k); j=lambda:rng.uniform(-.25,.25)
    e1,e2=10**rng.uniform(-6,-.3),10**rng.uniform(-6,-.3); Q,P,X1,X2=s(-1+j(),-1+j()),s(1+j(),-1+j()),s(0,2+j()),s(0,0); x1=[0,0]
    B1,B2=s(0.2*e1,2.25+e1),s(0.2*e2,e2)
    arc=lambda a,b,c_:Arc(a,c_,cross(sub(b,a),sub(c_,b)))
    try: lp=[arc(Q,X2,B2),arc(B2,X2,P),arc(P,X1,B1),arc(B1,X1,Q)]; print(line('curls2:%d:1:%g:%g:%.1g:%.1g'%(i,kap,float(k),e1,e2),pl,[lp],[p for p in(NP,SP) if inside(lp,p)==1 and dot(p,c)>0])); i+=1
    except Exception: pass
