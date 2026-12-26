import random,sys
"""scenes: a drilled solid, a tool whose side stands on the seam, and the same turned clear"""
out=[]
def scene(name,solid,holes,tools,turns,frame=None,ops=('Sub a t','Sub t a','Inter a t','Inter t a','Union a t','Union t a'),deep=None):
    for t in turns:
        out.append(f'scene {name}@{t!r}')
        out.append(solid)
        last='b'
        for i,h in enumerate(holes):
            out.append(h(f'h{i}',t)); out.append(f'sub d{i} {last} h{i}'); last=f'd{i}'
        tl=None
        for i,h in enumerate(tools):
            out.append(h(f't{i}',t))
            if tl is None: tl='t0'
            else: out.append(f'union u{i} {tl} t{i}'); tl=f'u{i}'
        a,t_=last,tl
        if frame:
            out.append(f'{frame[0]} a {a} {frame[1]}'.strip()); out.append(f'{frame[0]} t {t_} {frame[1]}'.strip()); a,t_='a','t'
        out.append(f'vol A {a}'); out.append(f'vol T {t_}')
        for k,o in enumerate(ops):
            op,x,y=o.split(); m={'a':a,'t':t_}
            out.append(f"{op} {'%s_%s%s'%(op,x,y)} {m[x]} {m[y]}")
sec=lambda a,b,y0,y1,r0=.3,r1=1.6:(lambda i,t:f'sector {i} {a+t} {b+t} {y0} {y1} {r0} {r1}')
wedge=lambda r,az,f,w,y0=-2,y1=2:(lambda i,t:f'wedge {i} {r} {az+t} {f+t} {w} {y0} {y1}')
peg=lambda r,az,x,y,r0=.2,r1=2:(lambda i,t:f'peg {i} {r} {az+t} {x} {y} {r0} {r1}')
def rod(r,rr,az,y0,y1):
    import math
    return lambda i,t:f'rod {i} {r} {rr*math.cos(math.radians(az+t)):.15g} {rr*math.sin(math.radians(az+t)):.15g} {y0} {y1}'
if __name__=='__main__':
    which=sys.argv[1]; n=int(sys.argv[2]); q=random.Random(int(sys.argv[3]))
    u=lambda a,b,d=2:round(q.uniform(a,b),d)
    for k in range(n):
        kind=q.choice(['ball b']*5+['ball2 b',f'ballh b {u(-60,60,0)}','balld b','balld b','lemon b 0.6','shell b 0.6','dome b','cone b 1.5','bicone b']) if which!='ball' else q.choice(['ball b','balld b'])
        W=q.choice([20,35,60,90,140,180,200,270,330]) if which!='thin' else q.choice([1e-3,1e-2,.5,3])
        holes=[]
        for _ in range(q.choice([1,1,2,3])):
            y=u(-.75,.7); a=u(0,360,0); w=u(3,22,0); h=u(.04,.2)
            c=q.random()
            holes.append(sec(a,a+w,y,y+h) if c<.6 else peg(u(.03,.12),a,0,y) if c<.85 else rod(u(.03,.09),u(.15,.5),a,*q.choice([(.2,2),(-2,-.2),(-2,2)])))
        tools=[wedge(0,0,0,W)]
        c=q.random()
        if which=='multi' or c<.25:
            a2=u(W+15,345,0) if W<320 else W/2
            tools.append(q.choice([peg(u(.05,.15),a2,0,u(-.5,.5)),sec(a2,a2+8,-.3,.2,.5,2),wedge(.3,a2,a2-20,40)]))
        turns=[23]+q.sample([0,-W,-W/2,180-W/2 if which=='x' else 0.0],2)
        fr=q.choice([None,None,('mirror',''),('move',f'{u(-1,1)} {u(-1,1)} {u(.2,1)} {u(0,360,0)} {u(-3,3)} {u(-3,3)} {u(-3,3)}')])
        scene(f'{which}{k}_{kind.split()[0]}_{W}_{fr[0] if fr else "own"}',kind,holes,tools,sorted(set(turns),reverse=True),fr)
    print('\n'.join(out))
