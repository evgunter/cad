import json,statistics as st,datetime as D,collections
r=json.load(open('/root/work/ci/runs.json'))
P=lambda s:D.datetime.fromisoformat(s.replace('Z','+00:00'))
def q(x,p): x=sorted(x); return x[min(len(x)-1,int(p*len(x)))] if x else float('nan')
for n in('ci','closure','probe'):
    by=collections.defaultdict(list); c=collections.Counter()
    for u in r[n]['runs']:
        day=u['created_at'][:10]; c[(day,u['event'],u['conclusion'])]+=1
        if u['status']=='completed' and u['conclusion'] in('success','failure') and u['run_attempt']==1:
            by[(day,u['event'])].append((P(u['updated_at'])-P(u['created_at'])).total_seconds()/60)
    print(n)
    for k in sorted(by): print('  ',k,len(by[k]),'med %.1f p75 %.1f p90 %.1f'%(q(by[k],.5),q(by[k],.75),q(by[k],.9)),{x[2]:v for x,v in c.items() if x[:2]==k})
