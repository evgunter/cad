# scanq.py <file of sweep tests> <threads> <cap s> <out>: the gate's real behaviour, findings logged
import json,re,subprocess,os,sys,time,threading
from concurrent.futures import ThreadPoolExecutor
S='/tmp/claude-0/s/804891962778/scratchpad/'; D='/home/user/census-target-merge/debug/deps/'
BINS={}
for u,p in re.findall(r'Executable (\S+ ?\S*) \((\S+)\)',re.sub(r'\x1b\[[0-9;]*m','',open(S+'build-merge.log').read())):
    n=p.split('/')[-1].rsplit('-',1)[0]
    if u.startswith('unittests src/lib.rs'): BINS[n.replace('_','-')]=p
    elif 'tests/all' in u: BINS[open('/home/user/census-target-merge/names').read() if 0 else 'ALL'+p]=p
out=S+sys.argv[4]; done=set()
if os.path.exists(out): done={json.loads(l)[0] for l in open(out)}
lk=threading.Lock()
for k in [k for k in BINS if k.startswith('ALL')]:
    p=BINS.pop(k); o=subprocess.run([p,'--list'],capture_output=True,text=True).stdout
    for name,mark in (('sweep::all','germ_radial_hole::'),('topo::all','recourse_roster::'),('mesh::all','one_division::'),('step-import::all','tier_gate::')):
        if '\n'+mark in '\n'+o: BINS[name]=p
print(BINS,flush=True)
def go(l):
    b,t=l.split()
    env=dict(os.environ,CAD_GATE_LOG=f'{S}{sys.argv[4]}.tsv',NEXTEST_TEST_NAME=t,NEXTEST_BINARY_ID=b,RUST_MIN_STACK='8388608'); env.pop('CAD_GATE_PASS',0)
    s=time.time(); o=''
    try:
        r=subprocess.run([BINS[b],'--exact',t],cwd='/home/user/census-merge/crates/'+b.split('::')[0],env=env,capture_output=True,text=True,timeout=float(sys.argv[3])); st='PASS' if r.returncode==0 else 'FAIL'; o=r.stdout+r.stderr
    except subprocess.TimeoutExpired: st='TIMEOUT'
    m=re.search(r'panicked at.*',o,re.S)
    with lk: open(out,'a').write(json.dumps([l,st,round(time.time()-s,1),m[0][:3000] if m else ''])+'\n')
with ThreadPoolExecutor(int(sys.argv[2])) as p: list(p.map(go,[t for t in open(S+sys.argv[1]).read().split('\n') if t.strip() and t not in done]))
print('scandone')
