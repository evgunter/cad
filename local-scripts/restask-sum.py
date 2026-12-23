import sys,re,collections
f=sys.argv[1]
q=[];rest=collections.defaultdict(lambda:[set(),0,''])
bodies=collections.defaultdict(lambda:[0,0])
cur=[]
for l in open(f,errors='replace'):
    p=l.rstrip('\n').split('\t',1)
    if len(p)<2: continue
    t,x=p
    if x.startswith('Q '): q.append((t,[float(v) for v in x.split()[1:]]))
    if x.startswith('ASK'):
        pass
    if x.startswith('V '): bodies[t][0]+=1; bodies[t][1]+=('Embedded' in x[:14])
    if x.startswith(('REST','NOREST')):
        kind=x.split('(')[0].split(' EdgeKey')[0]
        m=re.search(r'EdgeKey\(\w+\) (\w+) vs FaceKey\(\w+\) (\w+)',x); m2=re.search(r'trims (\[.*?\]) why (\[.*\]) spline',x)
        stops=set(re.findall(r'stop: Some\((\w+)\)',x))
        why=re.findall(r'"((?:[^"\\]|\\.)*)"',m2.group(2)) if m2 else []
        why=tuple(sorted({re.sub(r'[\d.e+-]+','#',w.split(' low')[0])[:40] for w in why}))
        k=(kind, m.groups() if m else None, tuple(sorted(set(sum([s.split('+') for s in re.findall(r'"([^"]*)"',m2.group(1))],[]))-{''})) if m2 else None, tuple(stops), why)
        r=rest[k]; r[0].add(t); r[1]+=1; r[2]=x
for k,v in sorted(rest.items(),key=lambda z:-z[1][1]): print(v[1],len(v[0]),k, sorted(v[0])[0])
s=lambda i:sum(b[i] for _,b in q)
print('questions',len(q),'total',round(s(0),1),'heads',round(s(1),1),'rests',round(s(3),1),'n',int(s(5)),'slowest head',max(b[2] for _,b in q),'slowest rest',max(b[4] for _,b in q))
print(sorted(((round(b[0],1),round(b[1],1),round(b[3],1),int(b[5]),t) for t,b in q),reverse=True)[:8])
