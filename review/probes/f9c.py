# two arcs that share a vertex on circles near each other (a cusp or a smooth joint), read in SPACE by base and head
from geo import *
R=random.Random(int(sys.argv[1])); cases=[]
for i in range(int(sys.argv[2])):
    eps=R.choice([1e-9,1e-6,1.37e-12]); f=R.choice([0,0,700.]); V=(f+R.uniform(-1,1),.6*f+R.uniform(-1,1)); h=R.uniform(0,6)
    r=lu(R,.05,10); r2=R.choice([r*(1+R.choice([1,-1])*lu(R,1e-10,.3)),lu(R,.05,10)]); t=R.choice([0,0,R.choice([1,-1])*lu(R,1e-13,1e-3)])
    def leg(h,r,g,L):
        c=(V[0]-g*r*math.sin(h),V[1]+g*r*math.cos(h)); w=(V[0]-c[0],V[1]-c[1]); s=g*min(L/r,3)
        return arc(V,(c[0]+w[0]*math.cos(s)-w[1]*math.sin(s),c[1]+w[0]*math.sin(s)+w[1]*math.cos(s)),c,r,s)
    s=R.random()<.6; a=leg(h,r,1,lu(R,1e-2,1)); b=leg(h+t,r2,1,lu(R,1e-2,1)) if s else leg(h+t+math.pi,r2,-1,lu(R,1e-2,1))
    cases.append((eps,10.0,'',a,b))
for lane in 'fi':
    n,o=[ask(cases,w,lane,'space') for w in('head','base')]; T=collections.Counter(); ex={}
    for c,x,y in zip(cases,n,o):
        X,Y=x.split('|'),y.split('|'); k='same' if X[:2]==Y[:2] else f'base {Y[0]} {Y[1] if Y[0]=="R" else Y[1].count(";")+1} -> head {X[0]} {X[1] if X[0]=="R" else X[1].count(";")+1}'
        T[k]+=1; ex.setdefault(k,[]).append((c,x,y))
    print(lane,dict(T))
    for k,v in ex.items():
        if k!='same':
            c,x,y=v[-1]; print(k,c[0],text(c[3]),text(c[4]),'\n  head',x[:300],'\n  base',y[:300])
    bad=[z for k,v in ex.items() if k.startswith('base P') and 'head R' in k for z in v]; J=collections.Counter(); keep=None
    for c,x,y in bad:
        V=(mpf(c[3][1]),mpf(c[3][2])); j=[q for q in judge(c[3],c[4],V) if q[0]>10*c[0]]; J['two cross again' if j else 'no other crossing']+=1
        if not j: keep=keep or (c,x)
        if not j and c[0]==1e-9 and abs(c[3][1])<5: keep=(c,x)
    print(lane,'answered before, refuses now:',dict(J)); 
    if keep: print('   sound:',keep[0][0],text(keep[0][3]),text(keep[0][4]),keep[1][:200])
