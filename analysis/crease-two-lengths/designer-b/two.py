import random
from fractions import Fraction as F
# margins in eps; form = list of (lo,hi) Bernstein coefficients on a piece
def halves(c):
    row=c[:];L=[row[0]];R=[row[-1]]
    for l in range(1,len(c)):
        row=[((a[0]+b[0])/2,(a[1]+b[1])/2) for a,b in zip(row,row[1:])]
        L.append(row[0]);R.append(row[-1])
    return L,R[::-1]
def bounds(c,s):  # sigma*m : upper bound of sup, lower bound of sup
    if s>0: return max(h for l,h in c), max(c[0][0],c[-1][0],min(l for l,h in c))
    return max(-l for l,h in c), max(-c[0][1],-c[-1][1],min(-h for l,h in c))
def read(cover,depth=20,reads=513):
    ps=[(c,0) for c in cover];spent=len(ps);dmax=0
    while 1:
        B=[{s:bounds(c,s) for s in(1,-1)} for c,_ in ps]
        pos={s:any(b[s][1]>10 for b in B) for s in(1,-1)}
        zero={s:all(b[s][0]<=1 for b in B) for s in(1,-1)}
        if all(pos[s] or zero[s] for s in(1,-1)):
            v={(1,0):'+',(0,1):'-',(1,1):'mixed',(0,0):'touch'}[(int(pos[1]),int(pos[-1]))]
            return v,spent,dmax
        h=[d<depth and any((not pos[s]) and b[s][0]>1 for s in(1,-1)) for (c,d),b in zip(ps,B)]
        n=sum(h)
        if n==0 or spent+2*n>reads: return '?',spent,dmax
        spent+=2*n;q=[]
        for (c,d),k in zip(ps,h):
            if k:
                a,b=halves(c);q+=[(a,d+1),(b,d+1)];dmax=max(dmax,d+1)
            else:q.append((c,d))
        ps=q
P=lambda *a:[(float(x),float(x)) for x in a]
def split(c,x):
    row=c[:];L=[row[0]];R=[row[-1]]
    for l in range(1,len(c)):
        row=[tuple(u*(1-x)+v*x for u,v in zip(a,b)) for a,b in zip(row,row[1:])];L.append(row[0]);R.append(row[-1])
    return L,R[::-1]
if __name__=='__main__':
    ex=lambda h:[[(0.,0.),h],[h,h],[h,(5.,5.)],P(5,100),P(100,100)]
    print('M1 box',read(ex((8.,15.))),'members',[read(ex((v,v)))[0] for v in(8.,9.,11.,13.,15.)])
    k=P(0,1.59,25.5,84.6,200); a,b=split(k,.25)
    print('knot',read([k]),read([a,b]))
    print('A -0.9',read([P(-.9,1000)]),' -2',read([P(-2,1000)]),' -20',read([P(-20,1000)]))
    for rng in(1e3,1e9,1e12):
        for p in(.5,1/3,.7123):
            K=rng; c=P(K*p*p,-K*p*(1-p),K*(1-p)**2)
            print('dip',rng,p,read([c]),'depth10:',read([c],10)[0])
    random.seed(1);bad=0;n=0;cnt={};box=0;cutdiff=0;m=0;false=0
    for t in range(int(__import__("sys").argv[1])):
        k=random.randint(1,6);deg=random.randint(1,4)
        g=lambda:random.choice([0,random.uniform(-1.5,1.5),random.uniform(-14,14),random.uniform(0,200)])
        knots=[g() for _ in range(k+1)];w=random.choice([0,.3,2,8])
        mk=lambda x:(x,x) if random.random()<.5 else (x-w*random.random(),x+w*random.random())
        kn=[mk(x) for x in knots]
        cov=[[kn[i]]+[mk(g()) for _ in range(deg-1)]+[kn[i+1]] for i in range(k)]
        v=read(cov)[0]
        def mem():
            pick=lambda c:(lambda x:(x,x))(random.choice([c[0],c[1],random.uniform(*c)]))
            kk=[pick(c) for c in kn]
            return [[kk[i]]+[pick(c) for c in cov[i][1:-1]]+[kk[i+1]] for i in range(k)]
        for _ in range(6):
            M=mem();r=read(M)[0]
            if v!='?':
                n+=1
                if r!=v: bad+=1
            # truth by sampling
            if r in '+-':
                s=1 if r=='+' else -1
                vals=[]
                for c in M:
                    for j in range(33):
                        x=j/32;row=[z[0] for z in c]
                        while len(row)>1: row=[u*(1-x)+q*x for u,q in zip(row,row[1:])]
                        vals.append(s*row[0])
                if min(vals)<-1-1e-9: false+=1
            # recut
            cut=[]
            for c in M: cut+=list(split(c,random.random())) if random.random()<.5 else [c]
            m+=1; cutdiff+= read(cut)[0]!=r
        cnt[v]=cnt.get(v,0)+1
    print('boxes',cnt,'box-member pairs',n,'disagree',bad,'recut',m,'differ',cutdiff,'false',false)
