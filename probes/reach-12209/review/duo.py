import subprocess,sys,os,re,time
fam,seed,a,b=sys.argv[1],sys.argv[2],int(sys.argv[3]),int(sys.argv[4]); lim=int(sys.argv[5]); envs=sys.argv[6].split(","); extra=sys.argv[7:]
for i in range(a,b):
    P=[]
    for e in envs:
        env=dict(os.environ,RV_LOG="1"); 
        if "=" in e: k,v=e.split("="); env["RV_"+k]=v
        f=open(f"duo.{os.getpid()}.{e}","w+"); P.append((e,f,subprocess.Popen(["timeout",str(lim),"./reach-12209-mut3",fam,seed,str(i),"1"]+extra,stdout=f,stderr=subprocess.STDOUT,env=env)))
    for e,f,p in P:
        rc=p.wait(); f.seek(0); s=f.read(); l=s.strip().splitlines()[-1] if s.strip() else ""
        os.remove(f.name)
        if rc==124: l=f"{fam} {seed}:{i} TIMEOUT {lim}"
        print(f"{e:10}",l[:190],"| wf",s.count("RVLOG whole-"),"near",s.count("bounded=true"),"cut",s.count("cut-open"),flush=True)
