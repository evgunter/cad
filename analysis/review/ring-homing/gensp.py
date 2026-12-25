"""gensp.py <seed> <n> <out> <walls> : walls with holes, split by a plane"""
import sys
src=open('/home/user/genw.py').read(); sys.argv=sys.argv[:5]+['D','sw']; exec(src.split("    n=int(sys.argv[2])")[0].replace("if __name__=='__main__':","if 1:"))
S=open(sys.argv[3]+'.txt','w'); j=0
while j<int(sys.argv[2]):
    k=r(walls); R,B,bands=prof(k); H=[]; KB=min(B(y) for y in np.linspace(max(bands[0][0]+.05,.35 if k.startswith('cup') else 0),bands[-1][1]-.05,40))
    for _ in range(80):
        if len(H)>=r([2,3,4]): break
        h=tool(k,Rn.random()<.3)
        y=yr(h); x=0 if h[0]=='w' else max(map(abs,xr(h)))
        if not(bands[0][0]+.04<=y[0] and y[1]<=bands[-1][1]-.04 and all(R(q)>x+.05 for q in (y[0],y[1],(y[0]+y[1])/2))) or (k.startswith('cup') and y[0]<.36): continue
        if all(clear(k,h,g) for g in H): H.append(h)
    if not H: continue
    a=math.radians(r([0,0,10,45,90,90,100,180,137])); tl=r([0,0,0,.2,-.5,1.5]); d=r([0,0,0,.1,-.15,.3,.6]) 
    n=(math.sin(a),tl,math.cos(a)) if Rn.random()<.8 else (0,1,0)
    V=own(k)-sum(shared(k,h) for h in H)
    S.write(f"{k.replace(':','')}_{sys.argv[1]}-{j}; {k}; {'m' if Rn.random()<.1 else '0'}; {' '.join(H)}; k:{n[0]:.12g},{n[1]},{n[2]:.12g},{d}; S; {V:.9f}; ; 0\n"); j+=1
