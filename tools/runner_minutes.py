"""Runner-minutes and queue waits by workflow, and hourly occupancy. Change the created= window and the day in the last loop."""
import subprocess,json,datetime as d,concurrent.futures as cf,collections,sys
P=lambda s:d.datetime.fromisoformat(s.replace('Z','+00:00'))
def api(u):
    for _ in range(3):
        r=subprocess.run(['gh','api',u],capture_output=True,text=True)
        if r.returncode==0: return json.loads(r.stdout)
    return {}
runs=[]
with cf.ThreadPoolExecutor(8) as ex:
    pages=list(ex.map(lambda p:api(f"repos/evgunter/cad/actions/runs?per_page=100&page={p}&created=2026-12-22T14:00:00Z..2026-12-22T23:59:00Z"),range(1,11)))
for p in pages: runs+=p.get('workflow_runs',[])
print('runs',len(runs), min(r['created_at'] for r in runs))
def jobs(r):
    return r,api(f"repos/evgunter/cad/actions/runs/{r['id']}/jobs?per_page=100").get('jobs',[])
now=d.datetime.now(d.timezone.utc)
out=[]
with cf.ThreadPoolExecutor(12) as ex:
    for r,js in ex.map(jobs,runs):
        for j in js:
            if j['conclusion']=='skipped' or not j['started_at'] or j['status']=='queued' or not j.get('runner_name'): continue
            s=P(j['started_at']); e=P(j['completed_at']) if j['completed_at'] else now
            out.append([r['name'],r['event'],r['head_branch'],j['name'],j['created_at'],j['started_at'],e.isoformat(),j['conclusion']])
json.dump(out,open('/tmp/occ.json','w'))
c=collections.Counter(); w=collections.defaultdict(list)
for o in out:
    m=(P(o[6])-P(o[5])).total_seconds()/60; c[o[0]]+=m; w[o[0]].append(((P(o[5])-P(o[4])).total_seconds()/60))
tot=sum(c.values()); import statistics as st
for k,v in c.most_common(): print(f"{k:14}{v:8.0f} min {100*v/tot:5.1f}%  jobs {len(w[k])} queue median {st.median(w[k]):.0f} p90 {sorted(w[k])[int(.9*len(w[k]))]:.0f}")
# hourly occupancy
for h in range(14,24):
    a=d.datetime(2026,12,22,h,tzinfo=d.timezone.utc); b=a+d.timedelta(hours=1); q=collections.Counter()
    for o in out:
        s,e=max(a,P(o[5])),min(b,P(o[6]))
        if e>s: q[o[0]]+=(e-s).total_seconds()/3600
    print(h, round(sum(q.values()),1), {k:round(v,1) for k,v in q.most_common(5)})
