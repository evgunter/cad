import numpy as np
eps=1e-9;K=10
def verdict(theta,R):
    m=np.sin(theta)*R
    return 'reads' if m<=eps else ('refuses: not parallel' if m>=K*eps else 'undecided')
print('cap 10mm sq, tilt 4.1e-8:',verdict(4.1e-8,0.005*2**.5), 'Zero up to R=',eps/4.1e-8,'decided off from R=',K*eps/4.1e-8)
# disc turned vs extruded: place & sensitivity to lean about disc middle
R=0.05
for name,place,arm in [('PR turned (corners mean r/2)',R/2,1.5*R),('PR extruded (centre)',0,R),('centroid',0,R)]:
    print(name,'d/dlean =',-place*1e3,'mm/rad; Zero up to lean',eps/arm,'rad')
# flange over 1mm plate, lean 8..14 eps/m
for lean in (8e-9,1e-8,1.4e-8):
    print('flange lean',lean,'| PR-turned ball(arm~0.1):',verdict(lean,0.1),'| read=plate R=0.71mm:',verdict(lean,0.000707),'| read=flange R=50mm:',verdict(lean,0.05))
# pins: 10 mm apart, lean 1e-6 toward, length L
for L in (0.01,0.02,0.05):
    th=1e-6; print('pins L',L,'parallel over window:',verdict(th,L/2),'meet at',0.010/np.tan(th),'m; tip closes by',th*L)
# boss at end of 2 m beam, tilt t
for t in (1e-9,4.1e-8,2e-7):
    print('boss tilt',t,'hull(R=1m):',verdict(t,1.0),'| read boss R=3.5mm:',verdict(t,0.0035),'| read beam R=1m:',verdict(t,1.0),'| role-swap difference',t*1.0,'m (centroids 1 m apart)')
# chamfer 0.1mm on 100mm plate: centroid shift
a=1e-4;S=0.1;A=S*S;cut=a*a/2;cc=np.array([S/2-a/3,S/2-a/3]);shift=-cut*cc/(A-cut);print('chamfer centroid shift m',shift, 'vs corners-mean shift', (np.array([S/2,S/2])*-1+0)[0]*0+ (0.05*3+ (0.05-a)+0.05)/5- 0.0 )
# plane read check: offset of centroid differs by theta*(place error)
