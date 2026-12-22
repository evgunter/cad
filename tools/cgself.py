"""cgself.py <callgrind file> [n]: self cost by function, iterations folded out by the caller."""
import subprocess,sys,re
o=subprocess.run(['callgrind_annotate','--inclusive='+(sys.argv[3] if len(sys.argv)>3 else 'no'),'--auto=no','--show-percs=no',sys.argv[1]],capture_output=True,text=True).stdout
n=int(sys.argv[2]) if len(sys.argv)>2 else 40
d={}
for l in o.splitlines():
    m=re.match(r'\s*([\d,]+)\s+(\S+):(.*)',l)
    if m:
        f=re.sub(r'\s*\[.*?release/scn\]$','',m[3]); f=re.sub(r"'\d+$",'',f); v=int(m[1].replace(',',''))
        d[f]=max(d.get(f,0),v) if len(sys.argv)>3 else d.get(f,0)+v
for f,v in sorted(d.items(),key=lambda x:-x[1])[:n]: print(f'{v:14,} {f[:170]}')
