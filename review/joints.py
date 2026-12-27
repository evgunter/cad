"""python3 joints.py SEED COUNT > faces. Sound faces whose consecutive edges meet at their vertex in every way that is allowed:
thin tips, smooth joints (to one side and in an S), sides split along one circle, sectors at a pole (a half turn among them),
sides near a whole turn, a zone with its seam, two edges that share both vertices, one that nearly reaches the other's far end."""
from lib import *
import sys
rng=random.Random(int(sys.argv[1])); count=int(sys.argv[2])
rv=lambda:unit(V(*[rng.gauss(0,1) for _ in range(3)]))
def turn(v,ax,th): c,s=mp.cos(th),mp.sin(th); return add(add(mul(v,c),mul(cross(ax,v),s)),mul(ax,dot(ax,v)*(1-c)))
def run(P,T,rad,th):
    """from P in the direction T, round a circle of angular radius rad on the left (rad<0: right), by the turn th"""
    m=add(mul(P,mp.cos(rad)),mul(cross(P,T),mp.sin(rad))); s=1 if rad>0 else -1
    Q=turn(P,m,s*th); return Arc(P,Q,mul(m,s)),Q,turn(T,m,s*th)
def between(A,B,b):
    g=unit(cross(A,B)); mid=unit(add(A,B)); return Arc(A,B,add(mul(g,mp.cos(b)),mul(mid,mp.sin(b))))
i=0
while i<count:
    kap=rng.choice([0.01,0.1,0.5,1.0,1.5,10.0,100.0]); a=rng.choice([1.0,1.0,0.1,10.0]); pl=Place(a,kap)
    fam=rng.choice(['tip','osc','fillet','ess','split','sector','round','seam','bigon','reach']); held=[]; c=rv(); r=10**rng.uniform(-2,-0.2); x='%g'%r
    if fam=='tip': # a corner of a small angle, its two sides then well apart
        ang=10**rng.uniform(-6,-0.5); T=unit(cross(c,rv())); 
        if ang*r*min(1,kap)*a<3e-8: continue
        A=c; B=run(A,T,mp.pi/2,mpf(r))[1]; C=run(A,turn(T,A,mpf(ang)),mp.pi/2,mpf(r)*mpf(rng.uniform(.7,1)))[1]; lp=[between(A,B,mpf(0)),between(B,C,mpf(0)),between(C,A,mpf(0))]; x='%.2g:%.2g'%(r,ang)
    elif fam=='osc': # two circles tangent at the tip, of different bend
        T=unit(cross(c,rv())); r1,r2=mpf(rng.uniform(.6,1.5)),mpf(rng.uniform(.1,.5)); L=mpf(10**rng.uniform(-2,-0.3))
        e1,B,_=run(c,T,r1,L); e2,C,_=run(c,T,r2,L*rng.uniform(.6,1.)); 
        if norm(sub(B,C))*min(1,kap)*a<3e-8: continue
        back=reverse([[e2]])[0][0]; lp=[e1,between(B,C,mpf(0)),back]; x='%.2g'%float(L)
    elif fam in('fillet','ess'): # smooth joints all round
        T=unit(cross(c,rv())); R,q=mpf(rng.uniform(.5,1.4)),mpf(10**rng.uniform(-2,-0.6)); s=1 if fam=='fillet' else -1
        e1,B,T1=run(c,T,R,mpf(rng.uniform(.2,.6))/mp.sin(R)); e2,C,T2=run(B,T1,s*q,mpf(rng.uniform(.3,2))); lp=[e1,e2]
        D=run(c,mul(cross(c,T),1),mp.pi/2,mpf(rng.uniform(.5,.9)))[1]; lp+=[between(C,D,mpf(0)),between(D,c,mpf(0))]; x='%.2g'%float(q)
    elif fam=='split': # a cap's rim or a rectangle's side in several arcs of one circle
        m=c; d=mpf(rng.uniform(-.9,.9)); e=unit(cross(m,rv())); f=cross(m,e); rr=mp.sqrt(1-d*d); P=lambda t:add(mul(m,d),add(mul(e,rr*mp.cos(t)),mul(f,rr*mp.sin(t))))
        n=rng.choice([2,3,4,5]); cuts=sorted(mpf(rng.uniform(0,6.28)) for _ in range(n)); 
        if min([(cuts[(j+1)%n]-cuts[j])%(2*mp.pi) for j in range(n)])*rr<0.01: continue
        Q=[P(t) for t in cuts]; lp=[Arc(Q[j],Q[(j+1)%n],m) for j in range(n)]; held=[p for p in(NP,SP) if dot(p,m)>d]; x='%d'%n
    elif fam=='sector': # from the pole down to a parallel
        u=rng.choice([math.pi,math.pi+1e-9,math.pi-1e-7,rng.uniform(.01,6.2),math.pi+10**rng.uniform(-8,-2),2*math.pi-10**rng.uniform(-3,-1)]); s=rng.uniform(-.999,.99); lp=chart([(0,s),(u,s),(u,1),(0,1)]); x='%.10g:%.3g'%(u,s)
    elif fam=='round': # a parallel's side of nearly a whole turn
        s=sorted([rng.uniform(-.99,.99) for _ in range(2)]); u=2*math.pi-10**rng.uniform(-5,-1)
        if s[1]-s[0]<.01 or (2*math.pi-u)*min(math.sqrt(1-t*t) for t in s)*a<3e-8: continue
        lp=chart([(0,s[0]),(u,s[0]),(u,s[1]),(0,s[1])]); x='%.2g'%(2*math.pi-u)
    elif fam=='seam':
        s=sorted([rng.uniform(-.99,.99) for _ in range(2)]); 
        if s[1]-s[0]<.01: continue
        A,B=sph(0,s[0]),sph(0,s[1]); up=meridian(0,s[0],s[1]); dn=meridian(0,s[1],s[0])
        lp=[Arc(A,A,K,full=True),up,Arc(B,B,mul(K,-1),full=True),dn]
    elif fam=='bigon':
        A,B=c,run(c,unit(cross(c,rv())),mp.pi/2,mpf(r))[1]; b=[mpf(rng.uniform(-1,1)) for _ in range(2)]
        if b[0]+b[1]>-1e-4: continue
        lp=[between(A,B,b[0]),between(B,A,b[1])]; lp=[between(A,B,-b[0]),between(B,A,-b[1])] if False else reverse([lp])[0]; x='%.2g:%.2g'%(r,float(b[0]+b[1]))
    else: # two sides from one corner whose circles meet again a little past where they stop
        b=mpf(rng.uniform(.1,.6)); A,X=c,run(c,unit(cross(c,rv())),mp.pi/2,mpf(max(r,.05)))[1]; short=10**rng.uniform(-6,-1)
        e1,e2=between(A,X,b),between(A,X,-b)
        def stop(e,f):
            m=e.m; d=dot(m,e.A); f1=sub(e.A,mul(m,d)); f2=cross(m,f1); t=mp.atan2(dot(e.B,f2),dot(e.B,f1))*(1-mpf(f)); return add(mul(m,d),add(mul(f1,mp.cos(t)),mul(f2,mp.sin(t))))
        B,C=stop(e1,short),stop(e2,short*rng.uniform(.3,1))
        if norm(sub(B,C))*min(1,kap)*a<3e-8: continue
        lp=[Arc(A,B,e1.m),between(B,C,mpf(0)),Arc(C,A,mul(e2.m,-1))]; x='%.2g'%short
    if fam not in('split','sector','round','seam'): held=[p for p in(NP,SP) if inside(lp,p)==1 and dot(p,c)>0]
    loops=[lp]
    if rng.random()<.3: loops=reverse(loops); held=[p for p in(NP,SP) if p not in held and not any(norm(sub(e.A,p))<1e-20 for e in lp)]; fam+='R'
    if fam=='seamR': continue
    try: print(line('%s:%d:1:%g:%g:%s'%(fam,i,kap,a,x),pl,loops,held))
    except Exception as ex: print(fam,ex,file=sys.stderr); continue
    i+=1
