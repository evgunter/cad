import os,re,collections
S='/tmp/claude-0/s/919140844830/scratchpad';d=S+'/runs/sbase1'
tm={}
for l in open(d+'.log'):
    m=re.match(r'\s+(PASS|FAIL|TIMEOUT|SIG\w+) \[\s*>?\s*([\d.]+)s\] \([^)]*\) (\S+) (\S+)',l)
    if m: tm[(m[3],m[4])]=(m[1],float(m[2]))
keep=collections.defaultdict(list);nod=0;long=[]
door=set()
for f in os.listdir(d):
    t=None
    for l in open(os.path.join(d,f)):
        w=l.split()
        if w and w[0]=='T' and len(w)>2:t=(w[1],w[2])
        if w and w[0]=='D' and t: door.add(t);break
for t,(k,s) in tm.items():
    if k!='PASS' or s>12: long.append((t,k,s))
    elif t in door: keep[t[0]].append(t[1])
    else: nod+=1
e=' | '.join(f"(binary_id({b}) & ({' | '.join('test(='+x+')' for x in v)}))" for b,v in keep.items())
p='/home/user/cad-switch/.config/nextest.toml';s=open(p).read()
s=re.sub(r"\n# picked\n.*",'',s,flags=re.S)
s+="\n# picked\n[profile.picked]\ninherits = \"ci\"\ndefault-filter = '''"+e+"'''\nslow-timeout = { period = \"60s\", terminate-after = 1 }\n"
open(p,'w').write(s)
print('rows',len(tm),'kept',sum(map(len,keep.values())),'no door',nod,'long',len(long))
for x in sorted(long,key=lambda x:-x[2]): print(x)
