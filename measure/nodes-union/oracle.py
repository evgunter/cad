import re,sys
from geo import *
TAU=2*np.pi
def inarc(t,lo):  # t in [lo, lo+pi] mod 2pi, signed margin
    d=(t-lo)%TAU
    return np.minimum(d, np.pi-d)   # >0 inside
def margin(face,p):
    x,y,z=p[...,0],p[...,1],p[...,2]
    if ROD[face]=='A':
        phi=np.arctan2(y,x); h={'3v1':-1,'11v3':-1,'5v3':1,'8v3':1}[face]
        lo={'3v1':0.4,'5v3':0.4,'11v3':np.pi+0.4,'8v3':np.pi+0.4}[face]
        m=np.minimum(h*z-np.abs(y), inarc(phi,lo)); m=np.minimum(m,4-np.abs(z))
    else:
        psi=np.arctan2(z,x); h={'10v5':-1,'4v3':-1,'9v3':1,'16v1':1}[face]
        lo={'4v3':0.4,'9v3':0.4,'10v5':np.pi+0.4,'16v1':np.pi+0.4}[face]
        m=np.minimum(h*y-np.abs(z), inarc(psi,lo)); m=np.minimum(m,4-np.abs(y))
    return m
def cellpts(face,u,v,sgn,N=41):
    U,Vv=np.meshgrid(np.linspace(*u,N),np.linspace(*v,N))
    return unmir(cyl(ROD[face],U,Vv,sgn))
if __name__=='__main__':
    log=sys.argv[1]
    seen=set(); cells=[]
    for l in open(log):
        m=re.search(r'TMPN (outside-[ab]) d=\d+ a=FaceKey\((\S+)\) b=FaceKey\((\S+)\) au=\((.*?)\) av=\((.*?)\) bu=\((.*?)\) bv=\((.*?)\)',l)
        if not m: continue
        w=m.group(1)[-1]
        f,u,v=(m.group(2),m.group(4),m.group(5)) if w=='a' else (m.group(3),m.group(6),m.group(7))
        if f not in ROD: continue
        k=(f,u,v)
        if k in seen: continue
        seen.add(k); cells.append((f,tuple(map(float,u.split(','))),tuple(map(float,v.split(',')))))
    for sgn in (1,-1):
        bad=[(f,u,v,margin(f,cellpts(f,u,v,sgn)).max()) for f,u,v in cells]
        worst=sorted(bad,key=lambda t:-t[3])
        print('sgn',sgn,'cells',len(cells),'with a point inside the face (margin>0):',sum(b[3]>0 for b in bad),'max margin',worst[0][3])
        for b in worst[:3]: print('  ',b)
