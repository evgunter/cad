import subprocess,json,sys,concurrent.futures as cf,os
SINCE=os.environ['SINCE']  # YYYY-MM-DD, four days back is enough
os.makedirs('/root/work/ci',exist_ok=True)
def api(p):
    for i in range(3):
        r=subprocess.run(['gh','api',p],capture_output=True,text=True)
        if r.returncode==0: return json.loads(r.stdout)
    raise RuntimeError(r.stderr[:300])
wf={'ci':314208420,'closure':442774545,'nightly':340217771,'probe':439360386,'merge-ref':427096602,'interval':363491471}
R='repos/evgunter/cad/actions'
jobs=[]
for n,i in wf.items():
    pages=10 if n in('ci','probe') else 3
    if n=='nightly': pages=1
    for p in range(1,pages+1): jobs.append((n,f'{R}/workflows/{i}/runs?per_page=100&page={p}&created=%3E'+SINCE))
out={}
with cf.ThreadPoolExecutor(8) as ex:
    for (n,_),d in zip(jobs,ex.map(lambda j:api(j[1]),jobs)):
        out.setdefault(n,{'total':d['total_count'],'runs':[]})['runs']+= [ {k:r[k] for k in('id','event','status','conclusion','created_at','run_started_at','updated_at','head_branch','head_sha','run_attempt')} for r in d['workflow_runs']]
for n in out: print(n,out[n]['total'],len(out[n]['runs']), out[n]['runs'][-1]['created_at'] if out[n]['runs'] else '')
json.dump(out,open('/root/work/ci/runs.json','w'))
