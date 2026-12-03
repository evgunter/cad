import re,sys,numpy as np
phi,psi,q=0.031,0.4,0.052
n=np.array([np.sin(phi)*np.cos(psi),np.cos(phi),np.sin(phi)*np.sin(psi)])
g=lambda p:(p-np.array([0,q,0]))@n
ha=1.4940244355251187; apex=np.array([0,0.14615384615384616,0])
X,Y=np.array([1.,0,0]),np.array([0,1.,0]); W=np.cross(Y,X)
def wall(u,v):
    u=np.asarray(u)[...,None]; v=np.asarray(v)[...,None]
    return apex+v*(np.cos(ha)*Y+np.sin(ha)*(np.cos(u)*X+np.sin(u)*W))
cap_ax=np.array([-0.028548317812482307,-0.999519538478809,-0.012070035177499392]); cap_ur=np.array([0.38941834230865047,0,-0.9210609940028851])
PL={'6v1':(np.array([1.9,0,0]),X,W),'7v3':(np.array([0,q,0]),cap_ur,np.cross(cap_ax,cap_ur)),'2v1':(np.array([0,0.11,0]),X,W)}
def plane(f,u,v):
    o,ur,w=PL[f]; u=np.asarray(u)[...,None]; v=np.asarray(v)[...,None]; return o+u*ur+v*w
def pt(f,u,v): return wall(u,v) if f=='3v1' else plane(f,u,v)
def margin(f,p):
    x,y,z=p[...,0],p[...,1],p[...,2]; r=np.hypot(x,z)
    if f=='3v1': return np.minimum.reduce([y,0.11-y,g(p)])
    if f=='6v1': return np.minimum(1.9-r,g(p))
    if f=='2v1': return np.minimum(0.47-r,g(p))
    if f=='7v3': return np.minimum.reduce([1.9-13*y-r,y,0.11-y])
if __name__=='__main__':
    seen=set(); bad=0; worst=-9; cnt=0
    for l in open(sys.argv[1]):
        m=re.search(r'TMPN (outside-[ab]) d=\d+ a=FaceKey\((\S+)\) b=FaceKey\((\S+)\) au=\((.*?)\) av=\((.*?)\) bu=\((.*?)\) bv=\((.*?)\)',l)
        if not m: continue
        f,u,v=(m.group(2),m.group(4),m.group(5)) if m.group(1)[-1]=='a' else (m.group(3),m.group(6),m.group(7))
        if (f,u,v) in seen: continue
        seen.add((f,u,v)); cnt+=1
        U,V=np.meshgrid(np.linspace(*map(float,u.split(',')),41),np.linspace(*map(float,v.split(',')),41))
        mm=margin(f,pt(f,U,V)).max(); worst=max(worst,mm); bad+=mm>0
    print('Outside cells',cnt,'with a face point:',bad,'max margin',worst)
