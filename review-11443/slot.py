from gen import *
d=math.radians
def sq(r,turn=0,s=(0,0,0)): return rod(r,.09,4,d(45),0,tilt=P/2,turn=turn,s=s,ml=0,mh=0,poly=1)
def key(): return rod(.003,.09,4,0,0,s=(.01,0,0),ml=0,mh=0,poly=1)
for a in (30,36,38,40.1,45,50.5,53,60):
    print(line(f"sq{a}","n",.001,rod(.01,.03,2,d(a)),sq(.0045 if 0 else .006/1,0,(0,0,-.012)),hole(.002,2,.3,turn=d(90),s=(0,0,.015))))
for a in (12,17,18,20,25,26,28,40):
    print(line(f"key{a}","n",.001,rod(.01,.03,2,d(a)),key(),hole(.002,2,.3,turn=d(90),s=(0,0,.015))))
