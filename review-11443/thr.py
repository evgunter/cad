from gen import *
import sys
eps=float(sys.argv[1]); t=.001
ks=[.1,.5,1.5,5,20,200,2000]
fam={"into":(math.asin(7/9),lambda a:[rod(.01,.03,2,a),hole(.006,2,.3)],1/ (.009*math.cos(math.asin(7/9)))),
 "leave":(math.asin(5/9),lambda a:[rod(.01,.03,2,a),branch(.006,2,1.0)],1/(.009*math.cos(math.asin(5/9)))),
 "pass":(math.asin(.4),lambda a:[rod(.01,.03,2,0),branch(.006,2,-a,0,(0,.002,0))],1/(.005*math.cos(math.asin(.4))))}
for n in sys.argv[2:]:
    a,f,s=fam[n]
    for sg in (-1,1):
        for k in ks: print(line(f"{n}{sg*k:+g}eps","n",t,*f(a+sg*k*eps*s)))
