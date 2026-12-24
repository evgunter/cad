# rerun.py <list> <out> <threads> [eps]: tests on the merged gate b000da9d4a; 900 CPU s and 4.8 GB per test
import json,re,subprocess,os,time,threading,resource,sys
from concurrent.futures import ThreadPoolExecutor
S='/tmp/claude-0/s/804891962778/scratchpad/'; D=os.environ.get('RERUN_BIN','/home/user/census-bin-m2/'); W=os.environ.get('RERUN_SRC','/home/user/census-pr/crates/')
marks={'sweep::all':'germ_radial_hole::','topo::all':'contact9_side_codes::','mesh::all':'one_division::','step-import::all':'tier_gate::','editor-core::all':'seat7_sweep_lowering::','step-export::all':'m6_6_sense_gate::'}
B={}
for f in sorted(os.listdir(D)):
    p=D+f
    if not os.access(p,os.X_OK) or os.path.isdir(p): continue
    o='\n'+subprocess.run([p,'--list'],capture_output=True,text=True).stdout
    if f.startswith('all-'): 
        for k,m in marks.items():
            if '\n'+m in o: B[k]=(p,set(re.findall(r'^(\S+): test',o,re.M)))
    else: B[f.rsplit('-',1)[0].replace('_','-')]=(p,set(re.findall(r'^(\S+): test',o,re.M)))
out=S+sys.argv[2]; done={json.loads(l)[0] for l in open(out)} if os.path.exists(out) else set(); lk=threading.Lock()
T=[t for t in open(S+sys.argv[1]).read().split('\n') if t and t not in done]
def cap(): os.setpgrp(); resource.setrlimit(resource.RLIMIT_AS,(int(float(os.environ.get('RERUN_GB','4.6875'))*1024)<<20,)*2); _c=int(os.environ.get('RERUN_CPU','900')); resource.setrlimit(resource.RLIMIT_CPU,(_c,_c+5))
def go(l):
    b,t=l.split(' ',1); w=lambda *a: open(out,'a').write(json.dumps([l,*a])+'\n')
    if b not in B: return
    if t not in B[b][1]:
        with lk: w('GONE',0,''); return
    env=dict(os.environ,NEXTEST='1',NEXTEST_TEST_NAME=t,NEXTEST_BINARY_ID=b,RUST_MIN_STACK='8388608')
    env['CAD_COUNT_LOG']=out+(sys.argv[4] if len(sys.argv)>4 else '')+'.asks.tsv'
    if len(sys.argv)>4 and sys.argv[4]!='-': env['CAD_TOLERANCE_EPS']=sys.argv[4]
    p=subprocess.Popen([B[b][0],'--exact',t],cwd=W+b.split('::')[0],env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace',preexec_fn=cap)
    q=[]; th=threading.Thread(target=lambda:q.append(p.stdout.read())); th.start()
    _,st,ru=os.wait4(p.pid,0); th.join(); o=q[0]; r=os.waitstatus_to_exitcode(st); cpu=round(ru.ru_utime+ru.ru_stime,1)
    s='PASS' if r==0 and '1 passed' in o else 'FAIL' if r==101 else 'TIMEOUT' if cpu>=int(os.environ.get('RERUN_CPU','900'))-5 else 'OOM' if 'memory allocation' in o else 'NOTRUN' if r==0 else f'KILLED{r}'
    m=re.search(r'panicked at.*',o,re.S)
    with lk: w(s,cpu,(m[0] if m else '' if s=='PASS' else o[-600:])[:4000])
if __name__=='__main__':
    print({k:len(v[1]) for k,v in B.items()}); 
    with ThreadPoolExecutor(int(sys.argv[3])) as x:
        for f in [x.submit(go,t) for t in T]: f.result()
    print('done')
