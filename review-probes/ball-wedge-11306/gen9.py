"""two or three tools at once (so one section stands open while another's chord is minted), on every solid with a pole or an apex"""
from gen5 import *
n=int(sys.argv[1]); q=random.Random(int(sys.argv[2])); u=lambda a,b,d=2:round(q.uniform(a,b),d)
for k in range(n):
    kind=q.choice(['ball b','balld b','ballh b 25','shell b 0.6','dome b','cone b 1.5','cone b 1.5','bicone b','bicone b'])
    up='cone' in kind or 'dome' in kind
    W=q.choice([20,40,90,140,200]); holes=[]
    for _ in range(q.choice([1,1,2])):
        y=u(.1,.35) if up else u(-.6,.5); a=q.choice([0,W,W,u(0,360,0)]); d=u(3,9,0)
        r=.3
        holes.append(q.choice([sec(a-d,a+d,y,y+.1,r),sec(a,a+d,y,y+.1,r),sec(a-d,a,y,y+.1,r)]))
    tools=[wedge(0,0,0,W)]
    m=(W+360)/2; r=q.choice([.05,.15,.3,.5,.85])
    tools.append(wedge(r,m,m-q.choice([5,10,30]),q.choice([10,20])))
    if q.random()<.4: tools.append(q.choice([sec(m+40,m+50,.12,.22,.95 if r<.9 else .3,2),wedge(.4,m+45,m+38,12)]))
    if q.random()<.2: tools=tools[1:]+tools[:1]
    scene(f'two{k}_{kind.split()[0]}_{W}',kind,holes,tools,[23,0,-W],q.choice([None,None,('mirror','')]))
print('\n'.join(out))
