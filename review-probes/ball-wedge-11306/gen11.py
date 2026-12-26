"""PR 11398: a flat, a tilted flat or a far-faced wedge on a ball with holes.  gen11.py flat|far|tilt|multi|hair <n> <seed> [eps]
The turn 23 puts the seam through the first flat's circle, where no cut is made."""
from gen5 import *
import math
D=180/math.pi
tri=lambda a,b,R,y0=-2,y1=2:(lambda i,t:f'tri {i} {a+t} {b+t} {y0} {y1} {R}')
slab=lambda az,el,d,h=1.3,hv=None,th=1.5:(lambda i,t:f'slab {i} {az+t} {el} {d} {h} {hv or h} {th}')
tube=lambda az,y,r,w,r0:(lambda i,t:f'peg {i}o {r+w} {az+t} 0 {y} {r0} 2\npeg {i}i {r} {az+t} 0 {y} {r0-.1} 2.1\nsub {i} {i}o {i}i')
def bracket(c,half,hh,w,rising,r0=.5,open_=.8):
    ang=lambda a,b:(c+a,c+b) if rising else (c-b,c-a)
    s=lambda a,b,y0,y1:sec(*ang(a,b),y0,y1,r0,1.6)
    return [s(-half-w,-half,-hh-.05,hh+.05),s(-half-w,half*open_,hh,hh+.05),s(-half-w,half*open_,-hh-.05,-hh)]
if __name__=='__main__':
    which,n,seed=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); EPS=float(sys.argv[4]) if len(sys.argv)>4 else 1e-9
    q=random.Random(seed); u=lambda a,b,d=2:round(q.uniform(a,b),d); C=-18
    for k in range(n):
        kind=q.choice(['ball b','ball b','balld b','ballh b 25','shell b 0.4'])
        d=q.choice([.98,.95,.9,.85,.7]); tools=[]
        if which in('flat','hair'): tools=[slab(C,0,d)]
        elif which=='tilt': el=q.choice([10,-25,40,60]); tools=[slab(C,el,d)]
        elif which=='multi':
            tools=[slab(C,0,d,.55,.55,.6)]
            for m in q.sample([(90,0),(180,0),(270,0),(130,30),(230,-40)],q.choice([1,2])): tools.append(slab(C+m[0],m[1],q.choice([.95,.9]),.45,.45,.6))
        else:
            W,R=q.choice([(150,3),(146,3),(160,3),(80,1.2),(100,1.45),(60,1.08)]); d=R*math.cos(math.radians(W/2)); tools=[tri(C-W/2,C+W/2,R)]
        rad=math.degrees(math.acos(min(.999,d))); hh=math.sin(math.radians(rad)); holes=[]; names=[]
        for _ in range(q.choice([1,1,2,3])):
            c=q.choice(['side','side','peg','in','inpeg','edge','round','round','nested','tube','pole','overpole','thin','wide'])
            if which=='hair': c=q.choice(['touch','touch','peg','round'])
            if which=='far' and c in('round','nested','tube') and d>.99: c='side'
            if c in names and c in('round','nested','tube','overpole'): c='side'
            names.append(c); az=C+u(rad+5,355-rad,0); y=u(-.7,.6); a=u(3,18,0)
            if c=='side': holes.append(sec(az,az+a,y,y+u(.04,.2),.5))
            elif c=='peg': holes.append(peg(u(.03,.12),az,0,y,.4))
            elif c=='in': s=rad*.25; x=u(.2,1.4)*s*q.choice([1,-1]); holes.append(sec(C+x-s/3,C+x+s/3,-hh*.2,hh*.25,.5))
            elif c=='inpeg': holes.append(peg(round(hh*.2,3),C+q.choice([1,-1])*round(rad*.5,1),0,round(hh*q.choice([0,.3]),3),.4))
            elif c=='edge': holes.append(sec(C+rad-3,C+rad+4,-.05,.08,.5) if q.random()<.5 else sec(C-rad-4,C-rad+3,-.05,.08,.5))
            elif c in('round','nested'):
                r=q.random()<.5; half=rad+6; H=min(.8,hh+.08)
                if H+.06>.95: continue
                holes+=bracket(C,half,H,3,r,min(.5,.4))
                if c=='nested' and H+.15<.9: holes+=bracket(C,half+8,H+.1,3,r if q.random()<.6 else not r,.4)
            elif c=='tube' and hh+.15<.9: holes.append(tube(C,0,round(hh+.06,3),.05,.25 if hh>.6 else .5))
            elif c=='pole': holes.append(rod(u(.03,.08),u(.12,.3),az,*q.choice([(.5,2),(-2,-.5)])))
            elif c=='overpole': holes.append(rod(u(.05,.15),0,0,*q.choice([(.5,2),(-2,-.5)])))
            elif c=='thin': holes.append(sec(az,az+u(.2,1),y,min(.9,y+.4),.5))
            elif c=='wide': yy=u(.72,.85)*q.choice([1,-1]); holes.append(sec(az,az+90,min(yy,yy+.06),max(yy,yy+.06),.2,1.6))
            elif c=='touch':
                h=q.choice([0,.5,1,2,5,9,12,30,100])*EPS*D*q.choice([1,-1]); s=q.choice([1,-1]); yy=min(.85,hh+.06)*q.choice([1,-1]) if hh<.75 else 0
                holes.append(sec(*sorted((C+h,C+h+s*8)),*sorted((yy,yy+(.06 if yy>=0 else -.06))),.4))
        if not holes: holes.append(sec(C+100,C+110,.1,.2,.5))
        turns=[23,60]+q.sample([90,120,198,180-C,-90,-40,-C+rad,-C+rad+3,-C-rad-2],2 if which!='multi' else 1)
        scene(f'{which}{k}_{kind.split()[0]}_{"+".join(names) or "side"}',kind,holes,tools,list(dict.fromkeys(turns)),q.choice([None,None,None,('mirror','')]))
    print('\n'.join(out))
