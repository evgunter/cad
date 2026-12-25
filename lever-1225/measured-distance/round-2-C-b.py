import numpy as np
r=.025;al=np.radians(20);d=[np.array([0,0,1.]),np.array([np.sin(al),0,np.cos(al)])]
s0=.1
def wall(k,L,n=720):
    a=d[k];e1=np.array([0,1.,0]);e2=np.cross(a,e1);t=np.linspace(0,2*np.pi,n,endpoint=False)
    ring=r*(np.outer(np.cos(t),e1)+np.outer(np.sin(t),e2))
    return np.r_[ring+s0*a,ring+L*a]
print('walls meet out to station',r/np.tan(al/2))
for L in(.3,.5,1.1):
  W=[wall(0,L),wall(1,L)]
  for k in(0,1): 
    s=np.r_[W[0],W[1]]@d[k]; print('L',L,'both-stretch on axis',k,s.min(),s.max())
  P=np.r_[W[0],W[1]]
  # smallest ball along the symmetry (bisector) line
  b=(d[0]+d[1]);b/=np.linalg.norm(b)
  ts=np.linspace(0,1.2,2401);R=[np.linalg.norm(P-t*b,axis=1).max() for t in ts];i=int(np.argmin(R))
  print('   smallest ball centre',ts[i],'R',R[i],'crossing inside',ts[i]<R[i])
# point on both walls, inside both stretches
b=(d[0]+d[1]);b/=np.linalg.norm(b); sB=.12
p=b*(r/np.sin(al/2)); print('extreme pt dist to axes',[np.linalg.norm(np.cross(p,x)) for x in d],'stations',[p@x for x in d])
# ellipse point at smaller station: y nonzero
sta=.12; q=b*(sta/np.cos(al/2)); y=np.sqrt(r*r-np.linalg.norm(np.cross(q,d[0]))**2); q=q+np.array([0,y,0]); print('pt at station .12',[np.linalg.norm(np.cross(q,x)) for x in d],[q@x for x in d])
