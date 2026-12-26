import re,sys
import numpy as np
S='@S@'
l=[x for x in open(S+'/out/tw3.txt') if x.startswith('W 3.1.0')][0]
st=np.array(eval(re.search(r'st=(\[.*?\]) deg',l)[1])); p=3
z,a,b=st.T; n=len(z)
# parameters by mean chord over the wall's two rails
d=(np.hypot(np.diff(z),np.diff(a))+np.hypot(np.diff(z),np.diff(b)))/2
u=np.r_[0,np.cumsum(d)]/d.sum()
U=np.r_[[0]*(p+1),[u[i:i+p].mean() for i in range(1,n-p)],[1]*(p+1)]
def B(i,k,t):
    if k==0: return ((U[i]<=t)&(t<U[i+1])).astype(float) if U[i+1]<1 else ((U[i]<=t)&(t<=U[i+1])).astype(float)
    r=0
    if U[i+k]>U[i]: r=r+(t-U[i])/(U[i+k]-U[i])*B(i,k-1,t)
    if U[i+k+1]>U[i+1]: r=r+(U[i+k+1]-t)/(U[i+k+1]-U[i+1])*B(i+1,k-1,t)
    return r
M=np.array([B(i,p,u) for i in range(n)]).T
C=np.linalg.solve(M,st)
t=np.linspace(0,1,4001); Z,A,Bb=(np.array([B(i,p,t) for i in range(n)]).T@C).T
# wall: y=(A+B)/2+(B-A)/2 x ; the top y=1.115+.33x ; on it x=(1.115-(A+B)/2)/((B-A)/2-.33)
w,k=(A+Bb)/2,(Bb-A)/2
x=(1.115-w)/(k-.33)
for zz in np.arange(-.15,.96,.05):
    i=np.argmin(abs(Z-zz)); print(f"z={zz:.2f} x of top∩wall={x[i]:+.3f} wall-top at x=.035 {w[i]+k[i]*.035-1.115-.33*.035:+.4f} at .307 {w[i]+k[i]*.307-1.115-.33*.307:+.4f}")
