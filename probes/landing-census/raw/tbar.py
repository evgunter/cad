import re,json,collections
main=json.load(open('main.json'))
J={'kernel eb80d42a811':'logs/j_kernel.txt','app 82398c8202 (mesh only)':'logs/tb_157979495865.txt','closure 82398c8202':'logs/tb_157978434040.txt','app eb80d42a811':'logs/j_app.txt'}
out={}
for n,f in J.items():
    t=open(f).read(); S={}
    for x in re.finditer(r'^(?:SLOW \[.*?\] |\s+|##\[error\])(\S+ \S+) costs ([\d.]+) s \(.*?; bar: (.*?): ([\d.]+) s\)',t,re.M): S[x[1]]=(float(x[2]),x[3],float(x[4]))
    out[n]=S; print('==',n,len(S),collections.Counter(v[1] for v in S.values()))
    rows=[]
    for k,(c,b,l) in S.items():
        m=[v[1] for v in (main.get(k+'|default') or {}).values() if v[0]=='PASS']; rows.append((k,c,l,min(m) if m else None))
    known=[r for r in rows if r[3] is not None]
    over=[r for r in known if r[3]>=r[2]]; 
    print('  cost',round(sum(r[1] for r in rows)),'s; with a main time',len(known),'; main (parallel) at or over the bar',len(over),'; main total',round(sum(r[3] for r in known)),'; cost over 2x main',sum(r[1]>2*r[3] for r in known))
    for r in sorted(rows,key=lambda r:-r[1])[:12]: print('    %.1f'%r[1],r[3],r[0])
json.dump(out,open('tbar.json','w'))
