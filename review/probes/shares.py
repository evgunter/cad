# MAJOR 1's size: a vertex 0.9 eps outside its circle, over turns; which arms
from geo import *
e=1e-9
for r in (1.,10.):
  for t in (1e-1,1e-2,1e-3,2e-4,1e-4):
    V=(r+.9*e,0.); H=arc((r*math.cos(1),-r*math.sin(1)),V,(0.,0.),r,1.0); L=r*t
    for name,leg in (('line',line(V,(V[0]-L*math.sin(t),-L*math.cos(t)))),('circle',None),('ellipse',None)):
        if name=='circle':
            q=3*r; c=(V[0]-q*math.cos(t),q*math.sin(t)); s=-L/q; w=(V[0]-c[0],V[1]-c[1]); leg=arc(V,(c[0]+w[0]*math.cos(s)-w[1]*math.sin(s),c[1]+w[0]*math.sin(s)+w[1]*math.cos(s)),c,q,s)
        if name=='ellipse':
            q=3*r; T=0; P,Q=q,q*.9; th=0.; s=t; 
            # ellipse turned so that its tangent at angle 0 heads (-sin t, -cos t)
            c=(V[0]-P*math.cos(t),V[1]+P*math.sin(t)); leg=ell(c,P,Q,-t,-L/Q,0.,b=V); 
        sh='11' if name=='ellipse' else '10'
        o=[ask([(e,10.0,sh,H,leg)],lane=l)[0] for l in 'fi']
        x=crossings(H,leg) if name!='ellipse' else []
        d=min([float(hypot(p[0]-V[0],p[1]-V[1])) for p in x],default=float('nan'))
        print(f'r={r} turn={t} {name}: crosses {d:.2e} m from V;',['EXCUSED' if excused(z,sh) else z[:60] for z in o])
