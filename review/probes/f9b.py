from geo import *
# two lines meeting near an end, crossing at an angle: base against head in space
R=random.Random(int(sys.argv[1])); cases=[]
for i in range(int(sys.argv[2])):
    eps=R.choice([1e-9,1e-6,1.37e-12]); f=R.choice([0,0,700.]); P=(f+R.uniform(-1,1),.6*f+R.uniform(-1,1)); h=R.uniform(0,6)
    L,M=lu(R,1e-3,3),lu(R,1e-3,3); x=R.choice([0,R.uniform(-12,12)*eps]); y=R.choice([R.uniform(0,1)*M,0,R.uniform(-12,12)*eps]); g=h+R.choice([-1,1])*lu(R,1e-10,1.5)
    a=(P[0]+x*math.cos(h),P[1]+x*math.sin(h)); b=(P[0]-y*math.cos(g),P[1]-y*math.sin(g))
    A=line(a,(a[0]+L*math.cos(h),a[1]+L*math.sin(h))); B=line(b,(b[0]+M*math.cos(g),b[1]+M*math.sin(g)))
    cases.append((eps,10.0,'',A,B))
for lane in 'fi':
    n,o=[ask(cases,w,lane,'space') for w in('head','base')]; T=collections.Counter(); ex={}
    for c,x,y in zip(cases,n,o):
        X,Y=x.split('|'),y.split('|'); k='same' if X[:2]==Y[:2] else f'base {Y[0]} {Y[1] if Y[0]=="R" else Y[1].count(";")+1} -> head {X[0]} {X[1] if X[0]=="R" else X[1].count(";")+1}'
        T[k]+=1; ex.setdefault(k,(c,x,y))
    print(lane,T)
    for k,(c,x,y) in ex.items():
        if k!='same': print(k,c[0],text(c[3]),text(c[4]),'\n  head',x,'\n  base',y)
