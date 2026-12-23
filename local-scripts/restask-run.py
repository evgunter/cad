"""run <binary> <binary_id> <crate dir> <outprefix> <threads> <fast|slow|file:LIST> [ENV=..]: each test in its own process, timed."""
import subprocess,sys,os,re,time,json
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0,'/home/user/cad/scripts')
import slow_set
b,bid,cwd,out,thr,which=sys.argv[1:7]
env=dict(os.environ); 
for kv in sys.argv[7:]:
    k,v=kv.split('=',1); env[k]=v
f=slow_set.ci_filter(open('/home/user/cad/.config/nextest.toml').read())
slow={n for i,n in slow_set.entries(f) if i==bid}
names=[l[:-6] for l in subprocess.run([b,'--list','--format','terse'],capture_output=True,text=True,cwd=cwd).stdout.splitlines() if l.endswith(': test')]
ign={l[:-6] for l in subprocess.run([b,'--list','--ignored','--format','terse'],capture_output=True,text=True,cwd=cwd).stdout.splitlines() if l.endswith(': test')}
names=[n for n in names if n not in ign]
if which=='fast': names=[n for n in names if n not in slow]
elif which=='slow': names=[n for n in names if n in slow]
else:
    w=set(open(which[5:]).read().split()); names=[n for n in names if n in w]
done=set(open(os.environ['SKIP']).read().split()) if 'SKIP' in os.environ else set(); names=[n for n in names if n not in done]
env['RESTASK_LOG']=out+'.log'
if os.path.exists(out+'.log'): os.remove(out+'.log')
def one(n):
    e=dict(env); e['NEXTEST_TEST_NAME']=n
    t=time.time()
    try: r=subprocess.run([b,'--exact',n,'--nocapture'],capture_output=True,text=True,cwd=cwd,env=e,timeout=float(env.get('CAP','1200'))); c=r.returncode; o=r.stdout[-3000:]+r.stderr[-6000:]
    except subprocess.TimeoutExpired: c='timeout'; o=''
    return n,c,time.time()-t,o
res=[]
with open(out+'.jsonl','w') as h, ThreadPoolExecutor(int(thr)) as ex:
    from concurrent.futures import as_completed
    for r in (f.result() for f in as_completed([ex.submit(one,n) for n in names])):
        h.write(json.dumps(r)+'\n'); h.flush(); res.append(r)
bad=[r for r in res if r[1]!=0]
print(len(res),'run',len(bad),'bad',round(sum(r[2] for r in res)),'s'); print('\n'.join(f'{r[0]} {r[1]} {r[2]:.1f}' for r in bad))
