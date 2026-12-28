# Median minutes of each step by day (count), from ci_step_trend_fetch.py's file.
import json,collections,statistics as st
d=collections.defaultdict(list)
for t,i,j,_,s,m in json.load(open('/root/work/ci/trend.json')):
    if j.startswith(('test (','slow','lint','viewer','python','corrupt','mesh')) and m>0.3: d[(j[:14],s[:40])].append((t[5:10],m))
for k,v in sorted(d.items()):
    if max(x[1] for x in v)<2: continue
    print(f'{k[0]:14} {k[1]:40}',' '.join(f"{q}:{st.median([m for x,m in v if x==q]):5.1f}({sum(x==q for x,_ in v)})" for q in sorted({x for x,_ in v})))
