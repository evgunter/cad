import json,subprocess,os,re,time,sys
S="/tmp/claude-0/s/247852690265/scratchpad/rev-doc/"; R=os.path.expanduser("~/.local/share/cad-work/review-doc/cad/")
env=dict(os.environ,CARGO_TARGET_DIR="/home/user/review-doc-target",CARGO_INCREMENTAL="0")
os.chdir(R); t0=time.time(); done=json.load(open(S+"m2.done")) if os.path.exists(S+"m2.done") else {}
def run():
    p=subprocess.run("cargo test -p editor-core --test probe_doc -- a_draft_is datum_carriage --skip probes",shell=True,capture_output=True,text=True,env=env)
    o=p.stdout+p.stderr
    f=re.findall(r"^test (\S+) \.\.\. FAILED",o,re.M); r=re.findall(r"^test result.*",o,re.M)
    return ("KILLED" if f else "SURVIVED" if r and p.returncode==0 else "BUILD "+ "|".join(re.findall(r"^error.*",o,re.M))[:300]), [x.split("::")[-1] for x in f], r[-1][:60] if r else ""
L=[("BASELINE",None,"","")]+json.load(open(S+"m2.json"))
for n,f,a,b in L:
    if n in done: continue
    if time.time()-t0>int(sys.argv[1]): break
    if f:
        s=open(f).read(); assert s.count(a)==1,n; open(f,"w").write(s.replace(a,b))
    try: done[n]=run()
    finally:
        if f: open(f,"w").write(s)
    print(n,done[n],int(time.time()-t0),flush=True); json.dump(done,open(S+"m2.done","w"))
