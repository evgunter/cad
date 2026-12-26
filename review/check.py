"""Independent read of the review files, in 50 digits: python3 check.py DIR. Shares no code with the writer or its tests.
Curve by de Boor over the file's own knots; the surface by Rodrigues; the normal by central differences of S."""
import sys,glob,re,os
import mpmath as mp
mp.mp.dps=50; M=mp.mpf
def V(a): return [M(x) for x in a]
def add(a,b,s=1): return [x+s*y for x,y in zip(a,b)]
def dot(a,b): return sum(x*y for x,y in zip(a,b))
def mul(a,s): return [x*s for x in a]
def crs(a,b): return [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
def nrm(a): return mp.sqrt(dot(a,a))
def unit(a): return mul(a,1/nrm(a))
def load(f):
    R={}
    for l in open(f):
        m=re.match(r"#(\d+) = (.*);$",l.strip())
        if m: R[int(m[1])]=m[2]
    return R
def ids(s): return [int(x) for x in re.findall(r"#(\d+)",s)]
def tri(R,i): return V(re.search(r"\(([^()]*)\)\)$",R[i])[1].split(", "))
def curve(R,i):
    t=R[i]
    if t.startswith("ELLIPSE"):
        pl=ids(t)[0]; a,b=re.search(r"#\d+, ([^,]+), ([^)]+)\)",t).groups(); c,z,x=[tri(R,j) for j in ids(R[pl])]
        z=unit(z); x=unit(add(x,mul(z,dot(x,z)),-1)); y=crs(z,x); a=M(a);b=M(b)
        return (lambda v: add(add(c,mul(x,a*mp.cos(v))),mul(y,b*mp.sin(v)))),-mp.pi/2,mp.pi/2,"E"
    d=int(re.search(r"B_SPLINE_CURVE\((\d+)",t)[1]); P=[tri(R,j) for j in ids(t)]
    mu,kn=re.search(r"WITH_KNOTS\(\(([^)]*)\), \(([^)]*)\)",t).groups(); W=V(re.search(r"RATIONAL_B_SPLINE_CURVE\(\(([^)]*)\)",t)[1].split(", "))
    U=[M(k) for m,k in zip(mu.split(", "),kn.split(", ")) for _ in range(int(m))]
    assert len(U)==len(P)+d+1 and all(w>0 for w in W)
    H=[mul(p,w)+[w] for p,w in zip(P,W)]
    def at(v):
        k=max(j for j in range(d,len(P)) if U[j]<=v and U[j]<U[j+1]); D=[H[j+k-d] for j in range(d+1)]
        for r in range(1,d+1):
            for j in range(d,r-1,-1):
                a=(v-U[j+k-d])/(U[j+1+k-r]-U[j+k-d]); D[j]=add(mul(D[j-1],1-a),mul(D[j],a))
        return mul(D[d][:3],1/D[d][3])
    return at,U[0],U[-1],"S"
def rot(w,k,u): return add(add(mul(w,mp.cos(u)),mul(k,dot(k,w)*(1-mp.cos(u)))),mul(crs(k,w),mp.sin(u)))
worst={}
for f in sorted(glob.glob(sys.argv[1]+"/*.step")):
    R=load(f); side=[l.split() for l in open(f[:-5]+".txt")]; ratio=float(side[0][1]); S=[s for s in side if s[0]=="sph"]
    faces=[R[i] for i in sorted(R) if R[i].startswith("ADVANCED_FACE")]
    faces=[t for t in faces if R[ids(t)[-1]].startswith("SURFACE_OF_REVOLUTION")]
    assert len(faces)==len(S),(f,len(faces),len(S)); assert not any("PCURVE" in x or "SEAM" in x for x in R.values())
    for t,s in zip(faces,S):
        o,k,x=V(s[1:4]),V(s[4:7]),V(s[7:10]); a,c=M(s[10]),M(s[11]); sense=s[12]=="true"; k=unit(k);x=unit(x);y=crs(k,x)
        cu,ax=ids(R[ids(t)[-1]]); C,v0,v1,form=curve(R,cu); al,ad=[tri(R,j) for j in ids(R[ax])]; ad=unit(ad)
        same=t.endswith(".T.)"); assert form==("E" if c>a else "S"),f
        def Sf(u,v): return add(al,rot(add(C(v),al,-1),ad,u))
        wp=wn=M(0); size=max(a,c)+nrm(o)
        for i in range(9):
            for j in range(5):
                v=v0+(v1-v0)*M(i)/8; u=2*mp.pi*M(j)/5+M(1)/7; p=Sf(u,v); w=add(p,o,-1); h=dot(w,k)
                r=[dot(w,x),dot(w,y)]; rr=mp.sqrt(r[0]**2+r[1]**2)
                # first-order distance to the kernel's spheroid, with the turn away from the kernel's azimuth
                g0=mp.sqrt((rr/a**2)**2+(h/c**2)**2); off=abs((rr/a)**2+(h/c)**2-1)/(2*g0)
                turn=abs(-r[0]*mp.sin(u)+r[1]*mp.cos(u))
                wp=max(wp,(off+turn)/size)
                if 0<i<8:
                    e=M(10)**-20; n=unit(crs(add(Sf(u+e,v),Sf(u-e,v),-1),add(Sf(u,v+e),Sf(u,v-e),-1)))
                    g=unit([(r[0]*x[m]+r[1]*y[m])/a**2+h*k[m]/c**2 for m in range(3)])
                    sg=dot(n,g)*(1 if same else -1)*(1 if sense else -1); assert sg>0,(f,"inside out"); wn=max(wn,abs(sg-1))
        key=(os.path.basename(f).split("-")[1],form,ratio); old=worst.get(key,(0,0)); worst[key]=(max(old[0],float(wp)),max(old[1],float(wn)))
for k,v in sorted(worst.items()): print("pose %s %s ratio %-22r worst off/size %.1e  1-cos %.1e"%(*k,*v))
