# scanl.py: the merged gate's slow set here, untraced: 900 s and 4.8 GB per test, 3 at a time
import json,re,subprocess,os,time,threading,resource
from concurrent.futures import ThreadPoolExecutor
S='/tmp/claude-0/s/804891962778/scratchpad/'
B=json.load(open(S+'bins-m.json')); out=S+'sl.jsonl'
done={json.loads(l)[0] for l in open(out)} if os.path.exists(out) else set()
T=[t for t in open(S+'todo-m.txt').read().split('\n') if t and t not in done]
H=set(open(S+'half1.txt').read().split('\n')); T.sort(key=lambda t:(3 if t in H else 0) if t.startswith('sweep') else 1 if t.startswith('topo') else 2)
lk=threading.Lock()
def cap():
    os.setpgrp(); resource.setrlimit(resource.RLIMIT_AS,(4800<<20,4800<<20))
def go(l):
    b,t=l.split(' ',1)
    env=dict(os.environ,NEXTEST='1',NEXTEST_TEST_NAME=t,NEXTEST_BINARY_ID=b,RUST_MIN_STACK='8388608')
    s=time.time(); p=subprocess.Popen([B[b],'--exact',t],cwd='/home/user/census-merge/crates/'+b.split('::')[0],env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace',preexec_fn=cap)
    try: o,_=p.communicate(timeout=900); r=p.returncode; st='PASS' if r==0 else 'FAIL' if r==101 else ('OOM' if 'memory allocation' in o else f'KILLED{r}')
    except subprocess.TimeoutExpired: os.killpg(p.pid,9); o,_=p.communicate(); st='TIMEOUT'
    if st=='PASS' and '1 passed' not in o: st='NOTRUN'
    m=re.search(r'panicked at.*',o,re.S)
    with lk: open(out,'a').write(json.dumps([l,st,round(time.time()-s,1),(m[0] if m else o[-600:] if st!='PASS' else '')[:3000]])+'\n')
with ThreadPoolExecutor(3) as x: list(x.map(go,T))
open(S+'sl.done','w').write('done')
