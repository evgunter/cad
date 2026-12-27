from mut import *
src,dst=sys.argv[1:3]; os.makedirs(dst,exist_ok=True)
import glob
for p in glob.glob(src+"/[0-9]*.step"):
    b=os.path.basename(p)[:-5]
    if "." in b: continue
    size=max(np.abs(F(p).pt(i)).max() for i in F(p).r if F(p).kind(i)=="CARTESIAN_POINT") if False else None
    f0=F(p); size=max(np.abs(f0.pt(i)).max() for i in f0.r if f0.kind(i)=="CARTESIAN_POINT")
    for tag,d,u in (("d7",7,2e-7),("d8",8,2e-8),("u6",0,1e-6),("u5",0,1e-5)):
        f=F(p)
        if d: digits(f,d); u*=max(size,.5)*3; 
        unc(f,u); save(f,f"{dst}/{b}-{tag}.step")
