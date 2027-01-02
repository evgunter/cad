# Rates on ordinary ellipses, by how far the seed is; and the first that is lost with an exactly stated, near seed
import math,random,sys
sys.path.insert(0,sys.argv[1]); from sim import run
random.seed(9)
for spread in (1e-6,1e-3,1e-2,.05,.2,1.0):
    for W0 in (0,1e-9,1e-6,1e-3):
        n=lost=oth=ro=0
        for i in range(20000):
            b=random.uniform(.2,1); t0=random.uniform(0,2*math.pi); f=random.uniform(0,1)
            s,c=math.sin(t0),math.cos(t0); sp2=s*s+b*b*c*c; R=sp2**1.5/b; m=math.sqrt(sp2)
            q=(c-f*R*b*c/m,b*s-f*R*s/m)
            r=run(1.0,b,q,t0+random.uniform(-spread,spread),W0); n+=1
            ro+=r[3] is not None
            if r[2]!=r[3]:
                if r[2] is None: lost+=1
                else: oth+=1
        print(f"seed within {spread:g}, box {W0:g}: {n} drawn, {ro} found before, {lost} lost, {oth} other")
