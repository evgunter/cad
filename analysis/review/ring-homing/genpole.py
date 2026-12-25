"""genpole.py <seed> <n> <out> : balls, bored balls and tori drilled, cut by wedges and slabs that run over both poles, sides at and off the seam"""
import sys
src=open('/home/user/genw.py').read(); out=sys.argv[3]; seed,n=sys.argv[1],int(sys.argv[2]); sys.argv=['',seed,'1',out,'sphere,ball:0.4,torus:0.4,rod,cone','D I U V E','sw']; exec(src.split("    n=int(sys.argv[2])")[0].replace("if __name__=='__main__':","if 1:"))
S=open(out+'.txt','w'); j=0; OPS='D I U V E'
while j<n:
    k=r(walls); R,B,bands=prof(k); KB=min(B(y) for y in np.linspace(bands[0][0]+.05,bands[-1][1]-.05,40))
    a=r([0,0,0,-20,20,5,-45,45,90,180,-180,1e-7]); w=r([20,30,60,90,100,120]); 
    T=f"w:{a:.9g},{a+w:.9g},-0.5,2.5" if Rn.random()<.75 else f"s:{r([0,0,90,4])},{r([0,-.2,-.1,.1])},{r([.2,.3,.45])},-0.5,2.5,{r([1,2])}"
    H=[]
    if Rn.random()<.35 and T[0]=='w': b=a+180 if Rn.random()<.6 else a+w+r([20,40,90]); H.append(f"w:{b:.9g},{b+r([20,w,40]):.9g},-0.5,2.5")   # an earlier cut over the poles
    if H and not clear(k,H[0],T): H=[]
    for _ in range(80):
        if len(H)>=3: break
        h=tool(k,False); y=yr(h); x=0 if h[0]=='w' else max(map(abs,xr(h)))
        if not(bands[0][0]+.04<=y[0] and y[1]<=bands[-1][1]-.04 and all(R(q)>x+.05 for q in (y[0],y[1],(y[0]+y[1])/2))): continue
        if any(not clear(k,h,g) for g in H): continue
        if inside(h,T) or clear(k,h,T): H.append(h)
    if not H: continue
    V=own(k)-sum(shared(k,h) for h in H); X=shared(k,T)-sum(shared(k,h) for h in H if inside(h,T)); t=tv(T)
    e={'D':V-X,'I':X,'U':V+t-X,'V':V+t-X,'E':t-X}
    S.write(f"{k.replace(':','')}_{seed}-{j}; {k}; {'m' if Rn.random()<.15 else '0'}; {' '.join(H)}; {T}; {OPS}; {V:.9f}; {' '.join('%s=%.9f'%(o,e[o]) for o in OPS.split())}; 0\n"); j+=1
