# fastset.py <tree> <target dir> <out>: the ci profile's fast set on built binaries, by libtest, one process a binary.
import sys,subprocess,re,glob,os,time
from pathlib import Path
tree,tgt,out=sys.argv[1:]; sys.path.insert(0,tree+'/scripts'); import slow_set
slow=set(slow_set.entries(slow_set.ci_filter(Path(tree,slow_set.CONFIG).read_text())))
log=open(tgt+'.binlog').read() if os.path.exists(tgt+'.binlog') else ''
bins=[l.split('=',1) for l in open(sys.argv[2]+'.bins').read().split()]
res=open(out,'w')
for bid,b in bins:
    crate=bid.split('::')[0]
    names=[l[:-6] for l in subprocess.run([b,'--list'],capture_output=True,text=True).stdout.split('\n') if l.endswith(': test')]
    fast=[n for n in names if (bid,n) not in slow]
    t=time.time(); fails=ok=ign=0
    p=subprocess.run([b,'--exact','--test-threads','4',*fast],capture_output=True,text=True,cwd=f'{tree}/crates/{crate}',env={**os.environ,'RUST_MIN_STACK':'8388608','CARGO_MANIFEST_DIR':f'{tree}/crates/{crate}'})
    for m in re.finditer(r'^test (\S+)(?: - should panic)? \.\.\. (\w+)',p.stdout,re.M): res.write(f'{bid} {m[1]} {m[2]}\n')
    print(bid,'listed',len(names),'fast',len(fast),re.findall(r'test result.*',p.stdout),round(time.time()-t,1),p.returncode,flush=True)
    if p.returncode: res.write('== '+bid+'\n'+p.stdout[-6000:]+p.stderr[-2000:])
