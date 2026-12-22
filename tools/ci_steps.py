"""ci_steps.py <job-name prefix> [n]: median minutes of each step over the n newest successful runs of a ci.yml job."""
import json,subprocess,sys,datetime as D,collections,statistics as st,concurrent.futures as F
P=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00'))
pre=sys.argv[1]; n=int(sys.argv[2]) if len(sys.argv)>2 else 25
js=json.load(open('/root/work/ci/jobs.json'))
ids=[i for w,i,j in js if w=='ci' and any(x['name'].startswith(pre) and x['conclusion']=='success' for x in j)][:n]
def g(i): return json.loads(subprocess.run(['gh','api',f'repos/evgunter/cad/actions/runs/{i}/jobs?per_page=100'],capture_output=True,text=True).stdout)['jobs']
d=collections.defaultdict(list)
with F.ThreadPoolExecutor(8) as p:
    for jobs in p.map(g,ids):
        for j in jobs:
            if j['name'].startswith(pre) and j['conclusion']=='success':
                for s in j['steps']:
                    if s['conclusion']=='success' and s['started_at'] and s['completed_at']: d[s['name']].append((P(s['completed_at'])-P(s['started_at'])).total_seconds()/60)
print(pre,len(ids),'runs')
for k,v in sorted(d.items(),key=lambda kv:-st.median(kv[1])):
    if st.median(v)>=0.15: print(f'  {st.median(v):5.1f} max {max(v):5.1f} n={len(v)} {k[:100]}')
