"""Scenes whose seams the inset carries past something. Prims: op kind r a b spin tilt az dx dy dz."""
import math,random,sys
D=math.degrees; S=lambda a: math.sin(math.radians(a)); C=lambda a: math.cos(math.radians(a))
def events(R,n,phi,cr,t):
    """What the run's rulings and the crosses' own rulings do as the walls move by t."""
    ev=[]
    for k,c in enumerate(cr):
        g=t if c['op']=='-' else -t
        for side in c['sides']:
            run=[]
            for i in range(n):
                a=phi+360*i/n-c['az']
                if side*C(a)<=0: continue
                y0,y1=R*S(a)-c['off'],(R-t)*S(a)-c['off']
                i0,i1=abs(y0)<c['r'],abs(y1)<c['r']+g
                if i0!=i1: ev.append(('into' if i1 else 'off',k))
                if i0 and i1: run.append((y0,y1))
            for j in range(c['n']):
                s=S(c['spin']+360*j/c['n'])
                for y0,y1 in run:
                    if (y0-c['r']*s)*(y1-(c['r']+g)*s)<0: ev.append(('pass',k))
    return ev
def prims(R,n,phi,cr,h=30):
    out=[f"+ arc{n} {R:g} {-h} {h} {phi:.4f} 0 0 0 0 0"]
    for c in cr:
        # the offset is along the cross's own y, its axis turned az
        dx,dy=-c['off']*S(c['az']),c['off']*C(c['az'])
        out.append(f"{c['op']} arc{c['n']} {c['r']:.4f} {c['a']:g} {c['b']:g} {c['spin']:.4f} 90 {c['az']:.4f} {dx:.5f} {dy:.5f} {c['z']:g}")
    return out
def draw(rng,want,R=10,rs=(3,6.2),narcs=(1,6),ncross=(1,2),ops='+-',eq=False):
    while True:
        n=rng.randint(*narcs); phi=rng.uniform(0,360); t=rng.uniform(.3,1.4); m=rng.randint(*ncross); cr=[]
        for k in range(m):
            op=rng.choice(ops); thr=rng.random()<.4; r=R if eq else rng.uniform(*rs)
            back=(not thr) and rng.random()<.5
            a,b=(-30,30) if thr else ((-30,0) if back else (0,30))
            cr.append(dict(op=op,r=r,n=rng.randint(1,4),a=a,b=b,sides=(1,-1) if thr else ((-1,) if back else (1,)),
                spin=rng.uniform(0,360),az=rng.uniform(0,360),off=0 if eq else rng.uniform(-1.5,1.5),z=(k-(m-1)/2)*18))
        ev=events(R,n,phi,cr,t)
        if want(ev,n): return n,phi,t,cr,ev
def fam(seed,count,name,want,**k):
    rng=random.Random(seed); out=[]
    for i in range(count):
        n,phi,t,cr,ev=draw(rng,want,**k)
        mode=['x','x','rb','open','x','rb'][i%6]
        tag='_'.join(sorted(f"{a}{b}" for a,b in ev)) or 'still'
        out.append(f"{name}{i}[{n}arcs,{tag},{mode}];{t:.4f};{mode};"+";".join(prims(10,n,phi,cr)))
    return out
if __name__=="__main__":
    N=int(sys.argv[1]) if len(sys.argv)>1 else 1
    o=[]
    o+=fam(1,60*N,"one",lambda e,n:len(e)==1)
    o+=fam(2,60*N,"many",lambda e,n:len(e)>=2 and n>=3,narcs=(3,6))
    o+=fam(3,24*N,"passes",lambda e,n:any(x[0]=='pass' for x in e))
    o+=fam(4,24*N,"three",lambda e,n:len(e)>=2,ncross=(3,3),rs=(3,5.5)) if False else []
    o+=fam(5,24*N,"still",lambda e,n:not e)
    o+=fam(6,18*N,"holes",lambda e,n:len(e)>=2,ops='-',ncross=(2,2))
    print("\n".join(o))
