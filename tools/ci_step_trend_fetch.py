# Steps of the successful and failed pull-request runs of ci.yml, 25 at most per three hours, a day range:
#   ci_step_trend_fetch.py 2026-12-24 2026-12-28   -> /root/work/ci/trend.json, read by ci_step_trend.py
import sys,json,subprocess,datetime as D,collections,statistics as st,concurrent.futures as F
P=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00'))
def api(u,jq='.'):
    o=subprocess.run(['gh','api',u,'--jq',jq],capture_output=True,text=True).stdout
    return json.loads(o) if o.strip() else None
ids=[]
A,B=map(D.date.fromisoformat,sys.argv[1:3])
for day in (A+D.timedelta(n) for n in range((B-A).days+1)):
  for h in range(0,24,3):
    a=f'{day}T{h:02d}:00:00Z'; b=f'{day}T{h+2:02d}:59:59Z'
    r=api(f'repos/evgunter/cad/actions/workflows/ci.yml/runs?event=pull_request&created={a}..{b}&per_page=100','[.workflow_runs[]|{id,created_at,conclusion}]') or []
    ids+=[(x['created_at'],x['id']) for x in r if x['conclusion'] in('success','failure')][:25]
print(len(ids))
def g(x): return x[0],x[1],api(f'repos/evgunter/cad/actions/runs/{x[1]}/jobs?per_page=100','[.jobs[]|{name,id,steps:[.steps[]|{name,conclusion,started_at,completed_at}]}]') or []
d=collections.defaultdict(list); raw=[]
with F.ThreadPoolExecutor(12) as p:
  for t,i,js in p.map(g,ids):
    for j in js:
      for s in j['steps']:
        if s['conclusion']=='success' and s['started_at'] and s['completed_at']:
          m=(P(s['completed_at'])-P(s['started_at'])).total_seconds()/60
          raw.append((t,i,j['name'],j['id'],s['name'],m))
json.dump(raw,open('/root/work/ci/trend.json','w'))
