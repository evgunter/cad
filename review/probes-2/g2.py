"classify the excused with a far crossing: args files"
from g1 import *
import glob,re
def bend(s,t=None):
    if s[0]=='L': return 0.
    if s[0]=='A': return 1/s[7]
    p,q=s[7],s[8]; return p*q/(p*p*math.sin(t)**2+q*q*math.cos(t)**2)**1.5
def extreme(a,b,V):
    "nearest extreme of b's distance off a beside V: signed place along b's leg direction and height; by scan+golden (f64 on mp heights)"
    tv=par(b,V); b0,b1=rng(b)
    if b[0]!='L': tv=b0 if abs(tv-b0)<abs(tv-b1) else b1
    return tv
if __name__=='__main__':
    C=collections.Counter(); rows=[]
    for f in sys.argv[1:]:
        for c in pickle.load(open(f,'rb')):
            if c[0]=='PANIC': print('PANIC',c); continue
            k,eps,sh,A,B,oh,ol,turn,x=c; d,deep,far=x[-1]
            rmax=0
            tv=float(par(B,(mpf(A[3]),mpf(A[4])))) if True else 0
            V=(B[1],B[2]) if sh[1]=='0' else (B[3],B[4])
            ka=bend(A,float(par(A,V))) ; kb=bend(B,float(par(B,V))); fl=min(ka,kb); 
            cls='round' if deep<4e-15*max(1,*(abs(v) for v in A[1:7]),*(abs(v) for v in B[1:7])) else 'deep'
            rise=d*d*fl/2/eps
            rows.append((cls,rise,d/eps,deep/eps,far/eps,k,c)); C[k,cls]+=1
    print(dict(C)); r=sorted([x for x in rows if x[0]=='deep'],key=lambda x:-x[1])
    print('deep: rise/eps by flatter bend at V, dist/eps, depth/eps, height past/eps')
    for x in r[:12]: print(['%.3g'%v for v in x[1:5]],x[5],'off',x[6][5]/x[6][1],x[6][6]/x[6][1],'turn %.3g'%x[6][7],[f'{y[0]:.2e}' for y in x[6][8]])
    print('zero rise'); 
    for x in sorted(r,key=lambda x:-x[3])[:8]: print(['%.3g'%v for v in x[1:5]],x[5],x[6][5]/x[6][1],x[6][6]/x[6][1],'turn %.3g'%x[6][7])
    for x in sorted(rows,key=lambda x:-x[2])[:5]: print('far',x[0],['%.3g'%v for v in x[1:5]],x[5])
