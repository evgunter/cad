"L/A: excused, crosses >10 eps off, not a touch by exact extreme, and deeper than the judge's 18 half-units; by lane and seg's word"
from g2 import *
def gap(A,B):
    "exact: how far the carriers pass at the nearest extreme, and that extreme's place"
    if A[0]!='L' and B[0]=='L': A,B=B,A
    if A[0]=='L':
        c=(mpf(B[5]),mpf(B[6])); h=off(A,c); t=par(A,c); f=pt(A,t); return abs(abs(h)-mpf(B[7])),f
    c,d,r,q=(mpf(A[5]),mpf(A[6])),(mpf(B[5]),mpf(B[6])),mpf(A[7]),mpf(B[7]); D=hypot(d[0]-c[0],d[1]-c[1]); u=((d[0]-c[0])/D,(d[1]-c[1])/D)
    i,o=abs(D-abs(r-q)),abs(r+q-D)
    s=1 if o<i or r>q else -1
    return min(i,o),(c[0]+s*r*u[0],c[1]+s*r*u[1])
if __name__=='__main__':
    m=pickle.load(open(S+'/g3.meta','rb')); s=open(S+'/g3.seg').read().split('\n'); T=collections.Counter(); ex=[]
    for x,y in zip(m,s):
        eps=x[0]; A,B=x[10][3:5]; g,e=gap(A,B); V=(B[1],B[2]) if x[2][1]=='0' else (B[3],B[4])
        X=[pt(B,t+(0 if B[0]=='L' else 2*pi*mp.nint(((rng(B)[0]+rng(B)[1])/2-t)/(2*pi)))) for t in roots(A,B)]; X=[p for p in X if abs(hypot(p[0]-V[0],p[1]-V[1])-x[6])<1e-3*x[6]]
        r=max(z[7] for z in (A,B) if z[0]=='A'); rise=float(max(hypot(p[0]-e[0],p[1]-e[1]) for p in X)**2/2/r/eps)
        touch=g<=eps*1.001 and rise<=1.001
        cls='round' if x[4]<=18 else 'touch' if touch else 'NEITHER'
        T[eps,x[3],cls,y]+=1
        if cls=='NEITHER': ex.append((x[6]/eps,float(g/eps),rise,y,x))
    for k,v in sorted(T.items()): print(k,v)
    for d,g,r,y,x in sorted(ex,key=lambda z:-z[0])[:14]: print('d/eps %.4g extreme/eps %.3g rise/eps %.3g'%(d,g,r),y,x[3],'eps',x[0],'depth hu %.3g depth/eps %.3g'%(x[4],x[7]),x[2],text(x[10][3]),'|',text(x[10][4]))
    pickle.dump(ex,open(S+'/g6.p','wb'))
