import numpy as np
r=np.radians; t=1.
print('lean a | Q rim, Q least distance land-to-face, Q ray at edge | P dip, P overhang past the edge | flat rim | area moved from overhang to rim, both ways')
for a in (1,5,10,20,30,45,60,80):
    s,c=np.sin(r(a)),np.cos(r(a)); w=(1-s)/c
    q=.5*w*w*s/c                               # Q has, P has not: under the rim, above P's end
    y=-w*s/c; p=.5*(y+1)*(c-w)                 # P has, Q has not: right of the land
    print(a,*(round(float(v),3) for v in (w,w*c,1/(1+s),s,c,1/c,q,p)))
print('re-entrant: kept face rising from the opened one at angle g; where the end sits left of the edge / below the opened plane')
for g in (5,20,45,70,90,120):
    G=r(g); print(g,'P foot',(round(-np.sin(G),2),round(-np.cos(G),2)),'closed-hollow foot x',round(-np.tan(G/2),2),'flat x',round(-1/np.sin(G),2),
      'thickness of the wall 0.5t from the edge if columns run to the plane',round(min(1,.5*np.sin(G)),2))
print('tray depth 1.5t / 2.01t, side 20 in: rim if read off the hollow',round(1/np.cos(r(20)),2),round((1-np.sin(r(20)))/np.cos(r(20)),2))
print('two opened faces sharing an edge, angle phi inside; kept wall leaning a1,a2; where each side plane crosses the shared edge')
def two(a1,a2,phi):
    p=r(phi); m1=np.array([0,0,1.]); m2=np.array([0,np.sin(p),-np.cos(p)])  # outward normals; shared edge along x
    # n (inward) with n.m1=-sin a1, n.m2=-sin a2
    M=np.array([m1,m2]); b=-np.array([np.sin(r(a1)),np.sin(r(a2))]); n=np.linalg.lstsq(M,b,rcond=None)[0]; n[0]=np.sqrt(1-n@n)
    out=[]
    for m in (m1,m2):
        # plane through {n.p=1, m.p=-1} containing m : normal n-(n.m)m ; value there
        N=n-(n@m)*m; val=1+(n@m); out.append(val/N[0])
    f=1/n[0]; return [round(float(v),3) for v in out+[f]]
for phi in (60,90,135):
    for A in ((0,0),(15,0),(15,5),(15,15),(15,-10)): print(phi,A,two(*A,phi))
print('re-shell by t2=.3: depth at which side plane and moved wall meet, by lean',[(a,round(1-.3*np.tan(r(a)/2),4)) for a in (0,5,10,15)])
