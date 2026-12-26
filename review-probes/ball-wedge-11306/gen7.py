from gen5 import *
q=random.Random(int(sys.argv[2])); n=int(sys.argv[1]); u=lambda a,b,d=2:round(q.uniform(a,b),d)
for k in range(n):
    kind=q.choice(['ball b','balld b','ball b','lemon b 0.6','ballh b 25','shell b 0.6'])
    W=q.choice([20,40,90,140,200,270,330]); holes=[]; used=[]
    def straddle(az):
        for _ in range(9):
            y=u(-.75,.6); h=u(.05,.18)
            if all(abs(y-a)>.25 for a in used): break
        else: return
        used.append(y); d=u(2,9,0)
        holes.append(q.choice([sec(az-d,az+u(2,9,0),y,y+h),sec(az,az+d,y,y+h),sec(az-d,az,y,y+h),peg(u(.04,.09),az,0,y+.1)]))
    straddle(W)
    if q.random()<.5: straddle(W)
    if q.random()<.35: straddle(0)
    if q.random()<.6:
        a=u(0,360,0); straddle(a)
    tools=[wedge(0,0,0,W)]
    if q.random()<.4 and W<300: tools.append(q.choice([peg(u(.05,.12),(W+360)/2,0,u(-.4,.4)),wedge(.3,(W+360)/2,(W+360)/2-10,20)]))
    scene(f'cross{k}_{kind.split()[0]}_{W}',kind,holes,tools,[23,0,-W],q.choice([None,('mirror','')]))
print('\n'.join(out))
