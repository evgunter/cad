from geo import *
R=random.Random(5); cases=[]
for i in range(6000):
    eps=R.choice([1e-9,1e-6,1.37e-12]); V=(R.uniform(-1,1),R.uniform(-1,1)); h=R.uniform(0,6)
    def leg(h,r,L):
        if r is None: return line(V,(V[0]+L*math.cos(h),V[1]+L*math.sin(h)))
        g=1 if r>0 else -1; r=abs(r); c=(V[0]-g*r*math.sin(h),V[1]+g*r*math.cos(h)); w=(V[0]-c[0],V[1]-c[1]); s=g*min(L/r,3)
        return arc(V,(c[0]+w[0]*math.cos(s)-w[1]*math.sin(s),c[1]+w[0]*math.sin(s)+w[1]*math.cos(s)),c,r,s)
    r=lu(R,.05,10); r2=R.choice([None,r*(1+R.choice([1,-1])*lu(R,1e-10,.3)),lu(R,.05,10)])
    cases.append((eps,10.0,'00',leg(h,r,lu(R,1e-2,1)),leg(h+R.choice([0,R.choice([1,-1])*lu(R,1e-13,1e-1)]),r2,lu(R,1e-2,1))))
def shape(x):
    p=x.split('|'); return p[0]+(p[1] if p[0]=='R' else f"{p[1].count('E')+p[1].count('X')} {p[2].count('@')}")
f,d=ask(cases,lane='f'),ask(cases,lane='d'); print('dual vs f64: same answer text',sum(a==b for a,b in zip(f,d)),'of',len(f),'same shape',sum(shape(a)==shape(b) for a,b in zip(f,d)))
print('named',sum('@' in a for a in f),'refused',sum(a[0]=='R' for a in f))
# two lines whose shared ends stand 5 eps apart, declared one vertex
e=1e-9
for gap in (0.9,5.,9.):
    A=line((-1.,0.),(0.,0.)); s=1e-6; B=line((0.,gap*e),(-.5,gap*e-.5*s))
    x=crossings(A,B)[0]; print('lines, ends %gε apart, cross %.3g m from the vertex: sharing'%(gap,float(hypot(*x))),ask([(e,10.0,'10',A,B)])[0],'| unsaid',ask([(e,10.0,'-',A,B)])[0])
