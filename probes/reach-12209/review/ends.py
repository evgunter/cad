import subprocess,os,sys
ids=open("pass.ids").read().split()[int(sys.argv[1])::3]
for i in ids:
    r=[]
    for b,e in (("main2",None),("mut3",None),("mut3","ENDS"),("mut3","LOOPS")):
        env=dict(os.environ); 
        if e: env["RV_"+e]="1"
        o=subprocess.run(["./reach-12209-"+b,"pin","9",i,"1"],capture_output=True,text=True,env=env).stdout.split()
        r.append("OK" if "OK" in o[:4] and "BAD" not in o[:5] else " ".join(o[2:3]+o[-1:]) if o[2]!="OK" else "BAD")
    print(i,r,flush=True)
