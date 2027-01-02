import math,random,sys,time
sys.path.insert(0,sys.argv[1]); from sim import run
random.seed(8); out={}; T=time.time(); n=0
while time.time()-T<60:
    n+=1
    b=random.choice([.1,.2,.3,.4,.5,.6,.75]); t0=round(random.uniform(0,6.28),2); f=random.choice([.9,.95,.97,.99,.999,1.0,1.01,1.001]); s,c=math.sin(t0),math.cos(t0); sp2=s*s+b*b*c*c; R=sp2**1.5/b; m=math.sqrt(sp2)
    q=(round(c-f*R*b*c/m,3),round(b*s-f*R*s/m,3)); sd=round(t0+random.uniform(-.3,.3),2); W=random.choice([0,1e-6,1e-4,1e-3,1e-2])
    r=run(1.0,b,q,sd,W)
    if r[2]!=r[3]:
        k=(r[2] and r[2][1],r[3] and r[3][1]); out.setdefault(k,[]).append((b,q,sd,W,r))
print(n)
for k,v in out.items(): print("now falls",k[0],"before",k[1],len(v),v[:3])
