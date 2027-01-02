from lib import *
import sys
import re
kind=lambda m: re.sub(r'-?[\d.]+(e-?\d+)?','#',m[-1][2])
def gen(r,kind):
    sc=10**r.uniform(-3,2.7)
    off_=10**r.uniform(-3,2.8)*r.choice([0,1,1])
    x,y=round(r.uniform(-1,1)*off_,6),round(r.uniform(-1,1)*off_,6)
    p=[f'P {x!r} {y!r}']; th=r.uniform(-3,3); p.append(f'A {th!r}')
    X,Y=x,y; n=r.choice([3,8,20,60]); wanted=True
    for k in range(n):
        if k and not p[-1].startswith('F'):
            if r.random()<.3 : p.append('T')
            else:
                d=r.choice([r.uniform(-2.5,2.5),math.pi/2,-math.pi/2,10**r.uniform(-4,-1)]); p.append(f'U {d!r}'); th+=d
        s=10**r.uniform(-3,0)*sc
        c=r.random()
        if c<.45 or kind=='lines' and c<.8:
            p.append(f'L {s!r}'); X+=s*math.cos(th);Y+=s*math.sin(th)
        elif c<.8:
            sweep=r.choice([10**r.uniform(-3,0),r.uniform(.5,6.0),math.pi,math.pi/2]); rad=min(s/sweep*r.choice([1,1,3]),900)
            sd=r.choice('LR'); sg=1 if sd=='L' else -1
            if r.random()<.5:
                p.append(f'S {rad!r} {sd} {sweep!r}')
            else:
                p.append(f'C {rad!r} {sd} {rad*sweep!r}')
            ch=2*rad*math.sin(sweep/2); X+=ch*math.cos(th+sg*sweep/2);Y+=ch*math.sin(th+sg*sweep/2); th+=sg*sweep
        elif c<.92:
            ax=r.choice('XY'); rate=math.cos(th) if ax=='X' else math.sin(th)
            if abs(rate)<1e-3: p.append(f'L {s!r}'); X+=s*math.cos(th);Y+=s*math.sin(th); continue
            to=round((X if ax=='X' else Y)+s*rate,9)
            t=(to-(X if ax=='X' else Y))/rate
            p.append(f'{ax} {to!r}'); X+=t*math.cos(th);Y+=t*math.sin(th)
            if ax=='X':X=to
            else: Y=to
        else:
            d=r.uniform(.3,2)*r.choice([1,-1]); cx,cy=X+s*math.cos(th),Y+s*math.sin(th); th+=d
            qx,qy=cx+s*math.cos(th),cy+s*math.sin(th); rad=.3*s/math.tan(abs(d)/2)
            p.append(f'F {rad!r} {qx!r} {qy!r} {math.cos(th)!r} {math.sin(th)!r}')
            sb=rad*math.tan(abs(d)/2); X,Y=qx,qy
    return p
if __name__=='__main__':
    for eps in sys.argv[1:]:
        r=random.Random(7); ps=[gen(r,r.choice(['lines','mix'])) for _ in range(6000)]
        H,B=run('head',ps,eps=eps),run('base',ps,eps=eps)
        rows=[];diff=0;rh=rb=0;ex=[]; tot=[0,0]
        for p,h,b in zip(ps,H,B):
            fh,fb=h[-1][0]=='R',b[-1][0]=='R'; rh+=fh; rb+=fb
            if fh!=fb or len(h)!=len(b) or fh and kind(h)!=kind(b):
                diff+=1; ex.append((len(h),len(b),h[-1][2][:90] if fh else '-',b[-1][2][:90] if fb else '-'))
            rf=ref(p); oh,ob=off(h,rf),off(b,rf); big=0
            u=0
            for (k,eh),(k2,eb) in zip(oh,ob):
                u=max(abs(float(rf[k][0])),abs(float(rf[k][1]))); ul=math.ulp(u)
                tot[0]=max(tot[0],eh);tot[1]=max(tot[1],eb)
                rows.append(((eh-eb)/ul,eh,eb,u,k,p))
        rows.sort(key=lambda t:-t[0])
        print(eps,'refused head',rh,'base',rb,'different refusal',diff,ex[:4]); print('worst abs head %.2e base %.2e'%tuple(tot))
        for t in rows[:6]: print('  head worse by %.1f ulp: %.2e vs %.2e at %.3g, step %d; start %s'%(*t[:5],t[5][0]))
        rows.sort(key=lambda t:t[1]-t[2]); print('  most gained: %.2e vs %.2e'%rows[0][1:3],' most lost: %.2e vs %.2e'%rows[-1][1:3], 'better %d worse %d'%(sum(t[1]<t[2] for t in rows),sum(t[1]>t[2] for t in rows)))
