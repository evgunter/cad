# one corner: wall, plane, drill (its tangent plane). Print anywhere within u of each. Can the two planes alone (drill still) bring the corner within u?
import numpy as np
rng=np.random.default_rng(3); u=1.
unit=lambda v:v/np.linalg.norm(v)
for th in (.3,.24,.12,.05):
    act=ok=alls=0;N=400
    for _ in range(N):
        n1=np.array([0,0,1.]); n2=unit(np.array([np.sin(th),0,np.cos(th)])); n3=unit(rng.normal(size=3))
        J=np.array([n1,n2,n3]); 
        if abs(np.linalg.det(J))<.3*np.sin(th): continue
        d=rng.uniform(-1,1,3); v=-np.linalg.solve(J,d); r=np.linalg.norm(v)
        if r<=1: continue
        act+=1
        alls+= max(abs(d))*(1-1/r)<=1     # all three shifted towards the print
        # drill still: v on n3.v=-d3, |v|<=1, best max(|n1.v+d1|,|n2.v+d2|)
        a=-d[2]*n3; t=unit(np.cross(n3,[1,0,0.3])); s=np.cross(n3,t); R=np.sqrt(1-d[2]**2)
        g=np.linspace(-1,1,41)*R; X,Y=np.meshgrid(g,g); m=X**2+Y**2<=R*R
        P=a+X[m][:,None]*t+Y[m][:,None]*s
        ok+= np.maximum(abs(P@n1+d[0]),abs(P@n2+d[1])).min()<=1
    print(th,'active',act,'all three may move: held',alls,'; drill still: held',ok)
