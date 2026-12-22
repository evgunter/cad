import json,subprocess,datetime as D
r=json.load(open('/root/work/ci/runs.json')); js=json.load(open('/root/work/ci/jobs.json'))
runs={u['id']:u for u in r['ci']['runs']}
P=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00'))
import collections,statistics as st
last=collections.Counter(); rows=[]
for n,i,j in js:
    if n!='ci': continue
    u=runs[i]
    if u['event']!='pull_request' or u['conclusion'] not in('success','failure') or u['run_attempt']!=1: continue
    c=P(u['created_at']); jj=[x for x in j if x['started_at'] and x['completed_at'] and x['conclusion'] in('success','failure')]
    if not jj: continue
    first=min(P(x['started_at']) for x in jj); g=[x for x in jj if x['name']!='gate ok']
    e=max(g,key=lambda x:P(x['completed_at'])); wall=(P(u['updated_at'])-c).total_seconds()/60
    s=(P(e['started_at'])-c).total_seconds()/60; d=(P(e['completed_at'])-P(e['started_at'])).total_seconds()/60
    rows.append((wall,(first-c).total_seconds()/60,s,d,e['name'],i)); last[e['name']]+=1
rows.sort(); m=lambda k:st.median(x[k] for x in rows)
print(len(rows),'wall %.1f first-job-wait %.1f last-job start %.1f last-job run %.1f'%tuple(m(k) for k in range(4)))
print('p90',[sorted(x[k] for x in rows)[int(.9*len(rows))].__round__(1) for k in range(4)])
for k,v in last.most_common(): print(v,k)
