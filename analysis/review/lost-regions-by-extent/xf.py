"""xf.py <in> <out> tilt|far|scale : rigidly moves every member of a shapes file."""
import sys,math
i,o,k=sys.argv[1:4]
a,b=0.37,0.61
ca,sa,cb,sb=math.cos(a),math.sin(a),math.cos(b),math.sin(b)
def rot(v):
    x,y,z=v; y,z=ca*y-sa*z,sa*y+ca*z; return [cb*x+sb*z,y,-sb*x+cb*z]
f=open(o,'w')
for l in open(i):
    if not l.strip(): continue
    n,m,e=l.split(';'); r=[]
    for x in m.split('&'):
        nm,s=x.strip().split('=',1); p=s.split('/'); V=[[float(v) for v in q.split(',')] for q in p[:3]]
        if k=='tilt': V=[rot(v) for v in V]; V[0]=[c+d for c,d in zip(V[0],(.3,-.2,.7))]
        if k=='far': V[0]=[c+d for c,d in zip(V[0],(100.,-300.,70.))]
        r.append(nm+'='+'/'.join([','.join(map(repr,v)) for v in V]+p[3:]))
    f.write(f"{n}; {' & '.join(r)};{e}")
