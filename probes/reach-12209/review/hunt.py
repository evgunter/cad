import subprocess,sys,time,os,tempfile
fam,seed,a,b,binn=sys.argv[1],sys.argv[2],int(sys.argv[3]),int(sys.argv[4]),sys.argv[5]
extra=sys.argv[6:]
env=dict(os.environ,RV_LOG="1")
for i in range(a,b):
    f=tempfile.TemporaryFile("w+")
    p=subprocess.Popen(["./"+binn,fam,seed,str(i),"1"]+extra,stdout=f,stderr=subprocess.STDOUT,env=env)
    t=time.time(); note=""
    while p.poll() is None:
        time.sleep(.05); dt=time.time()-t
        f.seek(0); s=f.read()
        if (dt>6 and "whole-" not in s) or dt>240: p.kill(); note="killed"; break
    f.seek(0); s=f.read()
    w=s.count("RVLOG whole-"); n=s.count("bounded=true"); c=s.count("cut-open")
    if w or c:
        print(fam,seed,i,note,"whole-fails",w,"near",n,"cutopen",c,"|",s.strip().splitlines()[-1][:220],flush=True)
print("end",fam,seed,a,b,flush=True)
