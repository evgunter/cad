from mut import *
src,dst=sys.argv[1:3]; os.makedirs(dst,exist_ok=True); import glob
for p in glob.glob(src+"/[0-9]*.step"):
    b=os.path.basename(p)[:-5]
    f0=F(p); size=max(np.abs(f0.pt(i)).max() for i in f0.r if f0.kind(i)=="CARTESIAN_POINT")
    for n in (7,8,9):
        f=F(p); digits(f,n); unc(f,10.0**(np.floor(np.log10(size))+1-n)); save(f,f"{dst}/{b}-n{n}.step")
