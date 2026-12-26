import subprocess,re,sys,os
src=open('names_docs.py').read().split('cross=[')[0].split('lump("11609"')[0]
exec(src)
a,b=int(sys.argv[1]),int(sys.argv[2])
for seed in range(a,b):
    try: o=subprocess.run(["target-fate/debug/examples/zz_h","wlong",str(seed),str(seed+1)],env={"REVIEW_SHOW":"1"},capture_output=True,text=True,timeout=60).stderr
    except subprocess.TimeoutExpired: continue
    m=re.search(r"rots (\[.*?\])",o)
    if not m: continue
    rots=eval(m.group(1)); body=re.sub(r"\s+","",o[o.index("\n["):]); body=body[:body.index(",),]")+3]
    lump(f"w{seed}",wed(eval(body+"]"),rots),rots[0]%4)
open(sys.argv[3],"w").write("".join(x for x in out if "intersect" in x.split("\n")[1]))
