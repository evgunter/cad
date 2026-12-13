import re, sys, collections, mpmath as M
M.mp.dps=50
num=r'(-?[0-9.]+(?:e-?[0-9]+)?|NaN|-?inf)'
viol=collections.Counter(); cur=None; worst=collections.defaultdict(float); arg={}; nbad=0; tot=0; rbad=0
def F(t,o,kind):
    ct,st=M.cos(t),M.sin(t)
    X=c0*(ct-1)-s0*st; Y=s0*(ct-1)+c0*st
    dX=[X, -c0*st-s0*ct, -c0*ct+s0*st, c0*st+s0*ct]
    dY=[Y, -s0*st+c0*ct, -s0*ct-c0*st, s0*st-c0*ct]
    P=[[ (A[i]-o[i] if k==0 else 0) + U[i]*a*dX[k] + V[i]*b*dY[k] for i in range(3)] for k in range(4)]
    if kind=='h': return [sum(P[k][i]*N[i] for i in range(3)) for k in range(4)]
    d=lambda x,y: sum(x[i]*y[i] for i in range(3))
    return [d(P[0],P[0]), 2*d(P[0],P[1]), 2*(d(P[1],P[1])+d(P[0],P[2])), 2*(3*d(P[1],P[2])+d(P[0],P[3]))]
N=[M.mpf('0.3'),M.mpf('-0.2'),M.mpf('0.9')]
N=[M.mpf(0.3),M.mpf(-0.2),M.mpf(0.9)]
for line in open(sys.argv[1]):
    f=line.split()
    if f[0]=='C':
        v=list(map(M.mpf,f[2:13])); A=v[0:3]; U=v[3:6]; a,b=v[9],v[10]; An=float(M.sqrt(sum(x*x for x in A)))
    elif f[0]=='P': c0,s0=M.mpf(f[1]),M.mpf(f[2]); ph=round(float(M.atan2(s0,c0)),2)
    elif f[0]=='V': V=list(map(M.mpf,f[1:4]))
    elif f[0]=='J':
        oi=int(f[1]); t=M.mpf(f[2]); o=[0,0,0] if oi==0 else [A[0]+1,A[1]+2,A[2]-1]
        pairs=[(M.mpf(x),M.mpf(y)) for x,y in re.findall(r'\('+num+', '+num+r'\)', line)]
        for kind,js in (('h',pairs[0:4]),('q',pairs[4:8])):
            ex=F(t,o,kind)
            for k in range(4):
                tot+=1
                val,err=js[k]
                r=abs(val-ex[k])/err if err>0 else (0 if val==ex[k] else M.inf)
                key=(kind,k,round(float(b/a),3))
                if r>worst[key]: worst[key]=float(r); arg[key]=(float(t),ph,float(a),An,oi)
                if r>1:
                    nbad+=1; viol[(kind,k,ph,round(float(b/a),3))]+=1
    elif f[0]=='R':
        pass
for k in sorted(worst): print(k,'%.3f'%worst[k],arg[k])
print('violations',nbad,'of',tot)
for k,v in sorted(viol.items()): print('V',k,v)
