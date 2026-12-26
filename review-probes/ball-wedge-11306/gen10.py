"""cone <n> <seed>: an apex with a wedge from the axis and a window beside it. vol: the filed volume refusal, by hole radius, tool and hole"""
from gen5 import *
which=sys.argv[1]
if which=='cone':
    n=int(sys.argv[2]); q=random.Random(int(sys.argv[3])); u=lambda a,b,d=2:round(q.uniform(a,b),d)
    for k in range(n):
        kind=q.choice(['cone b 1.5','cone b 0.8','bicone b','dome b']); W=q.choice([20,40,90,140,200]); holes=[]
        for _ in range(q.choice([1,1,2])):
            y=u(.1,.35); a=q.choice([0,W,W,u(0,360,0)]); d=u(3,9,0)
            holes.append(q.choice([sec(a-d,a+d,y,y+.1),sec(a,a+d,y,y+.1),sec(a-d,a,y,y+.1)]))
        m=(W+360)//2; tools=[wedge(0,0,0,W),sec(m,m+u(8,30,0),.12,u(.2,.5),.2,2)]
        if q.random()<.4: tools.append(sec(m+50,m+60,.2,.3,.2,2))
        if q.random()<.4: tools.reverse()
        scene(f'apex{k}_{kind.split()[0]}_{W}',kind,holes,tools,[23,0,-W],q.choice([None,('mirror','')]))
else:
    for r in (.04,.07,.1,.15,.2):
        for az,y in ((140,-.04),(0,-.37)):
            for s in (0,1):
                holes=[peg(r,az,0,y)]+([sec(34,40,.07,.19)] if s else [])
                for t,tools in (('beside',[wedge(.3,250,240,20)]),('both',[wedge(0,0,0,40),wedge(.3,250,240,20)]),('axis',[wedge(0,0,0,40)])):
                    scene(f'vol_{r}_{az}_{"sec" if s else "alone"}_{t}','ball b',holes,tools,[0])
print('\n'.join(out))
