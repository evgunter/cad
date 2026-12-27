import re,sys,math
# swap the chord's two vertices' points, or move A onto B; coarse uncertainty
f=sys.argv[1]; t=open(f).read()
P={int(i):(tuple(map(float,c.split(',')))) for i,c in re.findall(r"#(\d+)\s*=\s*CARTESIAN_POINT\s*\([^,]*,\s*\(([^)]*)\)\s*\)",t)}
V={int(i):int(p) for i,p in re.findall(r"#(\d+)\s*=\s*VERTEX_POINT\s*\([^,]*,\s*#(\d+)\s*\)",t)}
vs=list(V); b=None
for i in vs:
  for j in vs:
    if i<j:
      d=math.dist(P[V[i]],P[V[j]])
      if b is None or d<b[0]: b=(d,i,j)
d,i,j=b; print(f,'closest',d,i,j,file=sys.stderr)
print(re.findall(r".*UNCERTAINTY.*",t)[0][:160],file=sys.stderr)
def rep(t,k,v): return re.sub(r"(#%d\s*=\s*VERTEX_POINT\s*\([^,]*,\s*)#\d+"%k,lambda m:m.group(1)+"#%d"%v,t)
o=f[:-5]
open(o+'-AonB.step','w').write(rep(t,i,V[j]))
open(o+'-BonA.step','w').write(rep(t,j,V[i]))
open(o+'-swap.step','w').write(rep(rep(t,i,V[j]),j,V[i]))
