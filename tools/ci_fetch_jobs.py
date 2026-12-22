import json,subprocess,sys,concurrent.futures as F,os
r=json.load(open('/root/work/ci/runs.json'))
ids=[]
for n in('ci','probe','closure'):
    for u in r[n]['runs']:
        if u['created_at']>=os.environ['SINCE_JOBS'] and u['status']=='completed' and u['conclusion']!='skipped': ids.append((n,u['id']))
ids=ids[:600]
def g(x):
    n,i=x
    o=subprocess.run(['gh','api',f'repos/evgunter/cad/actions/runs/{i}/jobs?per_page=100','--jq','[.jobs[]|{name,conclusion,created_at,started_at,completed_at,labels}]'],capture_output=True,text=True)
    try: return [n,i,json.loads(o.stdout)]
    except Exception: return [n,i,None]
with F.ThreadPoolExecutor(12) as p: out=list(p.map(g,ids))
json.dump(out,open('/root/work/ci/jobs.json','w'))
print(len(ids),sum(x[2] is None for x in out))
