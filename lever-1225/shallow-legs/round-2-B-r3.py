from r2 import *
def runsum(p):
    # heading held as the sum of its angles, one sine and cosine
    f=lane('i'); th=None; x=y=ux=uy=None
    def sc(t):
        a,b=f.sc(t.l),f.sc(t.h); m=t.w()
        return [I(min(q.l,r.l)-0.0,max(q.h,r.h)) for q,r in zip(a,b)]
    for op,*a in p:
        if op=='at': x,y=I(a[0]),I(a[1])
        elif op=='angle': th=I(a[0]); uy,ux=sc(th)
        elif op=='turn': th=th+I(a[0]); uy,ux=sc(th)
        elif op=='toward':
            dx,dy=I(a[0]),I(a[1]); n=(dx*dx+dy*dy).sqrt(); ux,uy=dx/n,dy/n
        elif op=='line': L=I(a[0]); x,y=x+ux*L,y+uy*L
        elif op=='aty': L=(I(a[0])-y)/uy; x=x+ux*L
    return x
print("---- summed angles")
for scale in(1,5,25,45):
    for fall in(200,5000):
        W=[];E=[]
        for sd in range(100):
            p=trav(20,scale,fall,sd,1); x=runsum(p); f=run(p,'f',True)[-1][0]; W.append(max(x.h-f,f-x.l)/1e-9)
        W.sort(); print(f"turns summed, ~{scale} m 1:{fall}: enclosed median {W[50]:.2g} worst {W[-1]:.2g} eps, >9: {sum(w>9 for w in W)}/100")
