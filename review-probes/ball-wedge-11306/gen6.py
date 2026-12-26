from gen5 import *
import gen5
q=random.Random(int(sys.argv[2])); n=int(sys.argv[1])
u=lambda a,b,d=2:round(q.uniform(a,b),d)
D=57.29577951308232
for k in range(n):
    kind=q.choice(['ball b','balld b','ball b','lemon b 0.6','shell b 0.6'])
    W=q.choice([20,90,140,200,270]); holes=[]
    for _ in range(q.choice([1,2])):
        y=u(-.7,.6);a=u(0,360,0);w=u(3,20,0); holes.append(sec(a,a+w,y,y+u(.05,.2)))
    h=q.choice([1e-10,3e-10,5e-10,9e-10,1.1e-9,3e-9,2e-8])*D
    s=q.choice([1,-1])
    fr=q.choice([None,('mirror','')])
    scene(f'hair{k}_{kind.split()[0]}_{W}_{h/D:.0e}_{fr[0] if fr else "own"}',kind,holes,[wedge(0,0,0,W)],[23,s*h,-W+s*h],fr)
print('\n'.join(out))
