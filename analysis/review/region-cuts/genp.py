"""genp.py <seed> <n> <out> : a long prism with a corner of any angle at one end; tori at the corner, on its faces, and far off"""
import random,sys,math
R=random.Random(int(sys.argv[1])); r=R.choice; S=open(sys.argv[3]+'.txt','w'); j=0
def dist(p,q): return math.hypot(p[0]-q[0],p[1]-q[1])
while j<int(sys.argv[2]):
    L=r([20,40,80,200,500,880]); H=r([4,6,12]); W=r([6,12])
    th=math.radians(r([90,90,90,60,120,30,150,170,176,177.5,179,45,12]))
    # corner at the origin between the top edge (along -x) and an edge leaving at interior angle th
    E=(math.cos(math.pi+th),math.sin(math.pi+th)); h=H/max(.2,abs(E[1])) 
    e=(E[0]*h,E[1]*h) if abs(E[1])>.2 else (E[0]*H,E[1]*H)
    q=e if e[1]>-H+1e-9 else (e[0],-H)
    P=[(-L,-H*1.5),(q[0],-H*1.5),q,(0.0,0.0),(-L,0.0)]
    if q[0]<-L*.6 or abs(q[1]+H*1.5)<.3: continue
    T=[]; s=r([1,1,1,.1,.02])
    def tor(sc): m=r([.5,1,2])*sc; return round(m,6),round(m*r([.1,.25,.4]),6)
    def add(big,x,z):
        if all(dist((x,z),(t[2],t[3]))>big[0]+big[1]+t[0]+t[1]+.02 for t in T): T.append((*big,round(x,6),round(z,6))); return True
    t=tor(s); add(t,r([0,.3,-.4,.8,-1])*t[0],r([0,.2,-.6,.5])*t[0])                 # astride the corner
    if R.random()<.7: t=tor(r([s,1])); add(t,-R.uniform(.7,.97)*L,r([0,.3,-.5])*t[0])   # far on the top
    if R.random()<.5: t=tor(r([s,1])); add(t,-R.uniform(.15,.6)*L,r([0,.3,-.5])*t[0])
    if R.random()<.4: t=tor(s); u=R.uniform(.4,.8); add(t,q[0]*u,q[1]*u)              # on the other face
    if R.random()<.3: t=tor(s); add(t,-L+r([0,.3])*t[0],-H*.75)                       # at the far end
    if len(T)<2 or any(2*b>W-.5 or a+b>H*.7 for a,b,_,_ in T): continue
    if max(abs(q[0]),L)>950: continue
    pose=r(['0','0','0.3,-0.5,0.8,40,30,-20,10','1,2,-0.5,133,-60,45,80','0.2,1,0.1,71,3,2,1']) if L>300 else r(['0','0.3,-0.5,0.8,40,600,-300,400','1,2,-0.5,133,-60,45,80'])
    S.write(f"g{sys.argv[1]}-{j}; {r('UD')}; {W}; {' '.join('%.9g,%.9g'%p for p in P)}; {' '.join('%g,%g,%g,%g'%t for t in T)}; {pose}\n"); j+=1
