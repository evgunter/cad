import json,statistics as st,datetime as D,collections,re
P=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00'))
out=json.load(open('/root/work/ci/jobs.json'))
runs={u['id']:u for w in json.load(open('/root/work/ci/runs.json')).values() for u in w['runs']}
for wf in('ci','closure','probe'):
    d=collections.defaultdict(list);tot=0;w=[];nr=0
    for n,i,js in out:
        if n!=wf: continue
        nr+=1
        for j in js:
            if not j['started_at'] or not j['completed_at'] or j['conclusion'] in('skipped',None): continue
            run=(P(j['completed_at'])-P(j['started_at'])).total_seconds()/60
            q=(P(j['started_at'])-P(j['created_at'])).total_seconds()/60
            if run<0.02: continue
            tot+=run; 
            if j['conclusion']!='cancelled': d[re.sub(r'\d+/\d+','N',j['name'])].append((run,q))
            w.append(q)
    if not w: continue
    w.sort()
    print(f'== {wf}: runs {nr} job-minutes {tot:.0f} queue med {st.median(w):.1f} p90 {w[int(.9*len(w))]:.1f}')
    for k,v in sorted(d.items(),key=lambda kv:-sum(x[0] for x in kv[1]))[:22]:
        r=sorted(x[0] for x in v); print(f'  {sum(r):7.0f}m n={len(r):3} med {st.median(r):5.1f} max {r[-1]:5.1f} | {k[:90]}')
