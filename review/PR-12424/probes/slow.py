import glob,re,subprocess,os
S='/tmp/claude-0/s/796556516440/scratchpad/'
r=[]
for f in glob.glob(S+'out/Ctip2*.txt')+glob.glob(S+'out/Ctip2*.tmp'):
    m=re.search(r'Ctip2-(\w+)-(1e-\d|1\.37e-12)-(\d)-',f)
    if not m: continue
    for l in open(f):
        for t in re.findall(r'\| ok [^|]*@(\d+)ms',l): r.append((int(t),m[1],m[2],m[3],l.split()[0],l.split()[2]))
r.sort(reverse=True); seen=set()
for t,k,e,mode,i,d in r:
    if (k,e,mode,i) in seen: continue
    seen.add((k,e,mode,i))
    if len(seen)>6: break
    for tr in('base2','tip2'):
        o=subprocess.run(['timeout','40','./cube-'+tr,k,i,'1','1','0',mode],env=dict(os.environ,CAD_TOLERANCE_EPS=e),capture_output=True,text=True).stdout
        print('batch',t,k,e,mode,i,d,tr,[(a[:22],b) for a,b in re.findall(r'\| (.*?) @(\d+)ms',o)],flush=True)
