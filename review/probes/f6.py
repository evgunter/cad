from geo import *
R=random.Random(int(sys.argv[1])); L=[];M=[]
for i in range(int(sys.argv[2])):
    eps=R.choice([1e-9,1e-6]); V=(1.,0.); host=arc((math.cos(1),-math.sin(1)),V,(0.,0.),1.0,1.0)
    k=R.choice([0,1,1]); 
    def leg(t,r):
        h=math.pi/2+math.pi+(-t); u=(math.cos(h),math.sin(h)); l=.1
        if k==0: return line(V,(V[0]+l*u[0],V[1]+l*u[1]))
        c=(V[0]+r*u[1],V[1]-r*u[0]); w=(V[0]-c[0],V[1]-c[1]); s=-l/r
        return arc(V,(c[0]+w[0]*math.cos(s)-w[1]*math.sin(s),c[1]+w[0]*math.sin(s)+w[1]*math.cos(s)),c,r,s)
    t=R.choice([0,R.choice([1,-1])*lu(R,1e-9,1e-1)]); r=1+R.choice([1,-1])*lu(R,1e-7,.5); dt=R.choice([0,lu(R,1e-13,1e-3)]); dr=0 if k==0 else R.choice([0,lu(R,1e-13,1e-3)])
    m=[leg(t+dt*(2*j-1),r+dr*(2*j-1)) for j in (0,1)]
    L.append(f"{eps!r} 10.0 b plane 10 {text(host)} {text(m[0])} {text(m[1])}"); M.append((eps,host,[leg(t+dt*x,r+dr*y) for x in(-1,0,1) for y in (-1,0,1)],V))
r=subprocess.run([S+'/tp-head/release/reader-head'],input='\n'.join(L),capture_output=True,text=True); O=r.stdout.split('\n')[:-1]; assert len(O)==len(L),r.stderr[-800:]
T=collections.Counter(); bad=[]
for l,(e,h,ms,V),o in zip(L,M,O):
    ex=o=='P|1|0'; T['excused' if ex else o]+=1
    if ex:
        f=ask([(e,10.0,'10',h,m) for m in ms])
        for m,x in zip(ms,f):
            j=[q for q in judge(h,m,V) if q[0]>10*e and q[1]>1e-15]
            T['member '+('excused' if excused(x,'10') else 'NAMED/refused')+(' crosses' if j else '')]+=1
            if j: bad.append((float(j[0][0]/e),float(j[0][1]/e),l,x))
print(T); print(bad[:2])
