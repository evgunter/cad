from mpmath import mp,mpf,sqrt,asinh,asin
mp.dps=40
def W(k,s):
    m=1-k*k; w=sqrt(k*k*(1-s*s)+s*s); q=sqrt(abs(m)); return (s*w+k*k/q*(asinh(q*s/k) if m>0 else asin(q*s/k)))/2
h=mpf(10)**-15
for k in [1e-4,1e-3,.01,.1,.5,.9,1.1,2,10,100,1e3]:
    k=mpf(k); g=p=r=mpf(0)
    M=W(k,mpf(1)); dM=(W(k+h*k,mpf(1))-W(k-h*k,mpf(1)))/(2*h*k)
    G=lambda s:(W(k,s)-M*s)/(1-s*s)
    S=[mpf(i)/200 for i in range(200)]+[min(k,1)*mpf(i)/20 for i in range(60)]+[1-mpf(10)**(-i/mpf(10))/1 for i in range(10,80)]
    for s in S:
        if s>=1-1e-9: continue
        c=sqrt(1-s*s); Gp=(G(s+h*k)-G(s-h*k))/(2*h*k) if k<1 else (G(s+h)-G(s-h))/(2*h)
        g=max(g,abs(G(s))); p=max(p,c*abs(Gp)); r=max(r,abs(((W(k+h*k,s)-W(k-h*k,s))/(2*h*k)-dM*s)/c))
    print(mp.nstr(k,3),'|G|/|k-1|',mp.nstr(g/abs(k-1),4),' c|G_s|/|k-1|',mp.nstr(p/abs(k-1),4),' c|dG/dk|',mp.nstr(r,4))
