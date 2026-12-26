"""lemon|hair: slit faces of one edge with flush holes; sides within the band's edges of the seam, holes crossed"""
from gen5 import *
which=sys.argv[1]; n=int(sys.argv[2]); q=random.Random(int(sys.argv[3])); D=57.29577951308232
EPS=float(sys.argv[4]) if len(sys.argv)>4 else 1e-9
u=lambda a,b,d=2:round(q.uniform(a,b),d)
for k in range(n):
    kind=q.choice(['lemon b 0.6','lemon b 0.35','lemon b 0.85','ball b'] if which=='lemon' else ['ball b','balld b','ball b','lemon b 0.6','ballh b 25'])
    r0=.05 if 'lemon' in kind else .3
    W=q.choice([20,40,90,140,200,330]); holes=[]
    for _ in range(q.choice([1,2,2])):
        y=u(-.6,.5); a=q.choice([0,W,u(0,360,0),u(0,360,0)]); d=u(3,9,0)
        holes.append(q.choice([sec(a-d,a+d,y,y+.12,r0),sec(a,a+d,y,y+.12,r0),sec(a-d,a,y,y+.12,r0)]))
    tools=[wedge(0,0,0,W)]
    if q.random()<.3 and W<300: a2=(W+360)/2; tools.append(wedge(.3 if r0==.3 else .1,a2,a2-10,20))
    if which=='lemon': turns=[23,0,-W]
    else:
        h=q.choice([.5,.9,1,1.05,1.5,2,3,5,9,10,11,20])*EPS*D*q.choice([1,-1]); turns=[23,h,-W+h]
    scene(f'{which}{k}_{kind.split()[0]}{kind[8:] if "lemon" in kind else ""}_{W}',kind,holes,tools,turns,q.choice([None,('mirror','')]))
print('\n'.join(out))
