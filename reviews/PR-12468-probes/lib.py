import subprocess, math, random
from mpmath import mp, mpf, sin, cos, sqrt, tan, atan2, acos
mp.prec = 200
S='/tmp/claude-0/s/322391445694/scratchpad/rev-b'
BIN={'head':'/home/user/lever-rev-b-target/release/replay','base':'/home/user/lever-rev-b-base-target/release/replay'}
def run(which, progs, mode='f64', every=1, eps=None):
    import os
    env=dict(os.environ)
    if eps: env['CAD_TOLERANCE_EPS']=eps
    text=''.join('\n'.join(p)+'\nE\n' for p in progs)
    o=subprocess.run([BIN[which],mode,str(every)],input=text,capture_output=True,text=True,env=env)
    assert o.returncode==0,o.stderr[-2000:]
    out=[];cur=[]
    for l in o.stdout.splitlines():
        if l=='E': out.append(cur);cur=[]
        else: cur.append(l.split(' ',2) if l[0]=='R' else [float(v) if i else int(v) for i,v in enumerate(l.split())])
    return out
M=lambda s: mpf(float(s))
def ref(prog):
    """exact corner after each drawing line: {index:(x,y)}"""
    out={}; x=y=None; u=None; h=None
    def rot(u,a): c,s=cos(a),sin(a); return (u[0]*c-u[1]*s,u[0]*s+u[1]*c)
    for k,l in enumerate(prog):
        w=l.split(); o=w[0]
        if o=='P': x,y=M(w[1]),M(w[2])
        elif o=='A': u=(cos(M(w[1])),sin(M(w[1])))
        elif o=='U': u=rot(u,M(w[1]))
        elif o=='W':
            a,b=M(w[1]),M(w[2]); n=sqrt(a*a+b*b); u=(a/n,b/n)
        elif o=='T': pass
        elif o=='L': t=M(w[1]); x+=t*u[0]; y+=t*u[1]; out[k]=(x,y)
        elif o=='X': t=(M(w[1])-x)/u[0]; x=M(w[1]); y+=t*u[1]; out[k]=(x,y)
        elif o=='Y': t=(M(w[1])-y)/u[1]; y=M(w[1]); x+=t*u[0]; out[k]=(x,y)
        elif o in 'SC':
            r=M(w[1]); a=M(w[3]) if o=='S' else M(w[3])/r
            sg=1 if w[2]=='L' else -1
            d=rot(u,sg*a/2); c=2*r*sin(a/2); x+=d[0]*c; y+=d[1]*c; u=rot(u,sg*a); out[k]=(x,y)
        elif o=='F':
            r=M(w[1]); qx,qy=M(w[2]),M(w[3]); a,b=M(w[4]),M(w[5]); n=sqrt(a*a+b*b); v=(a/n,b/n)
            cr=u[0]*v[1]-u[1]*v[0]; dt=u[0]*v[0]+u[1]*v[1]
            s=((qx-x)*v[1]-(qy-y)*v[0])/cr
            cx,cy=x+s*u[0],y+s*u[1]; sb=r*abs(cr)/(1+dt)
            x,y=qx,qy; u=v; out[k]=(x,y)
    return out
def off(rows,rf):
    return [(r[0],float(sqrt((mpf(r[1])-rf[r[0]][0])**2+(mpf(r[2])-rf[r[0]][1])**2))) for r in rows if r[0]!='R' and r[0]!='N']
