import sys,re,collections as C
# every name (faces, edges, vertices) alike in every order that builds? ALLNAMES run
cur=None;d=C.defaultdict(list);buf=[];
def flush():
    if cur and buf and not buf[0].startswith(('REF','PAN')): d[cur].append((frozenset(re.sub(r'^(  %\S+ \S+) .*?(Tied|Unique).*',r'\1 \2',x) for x in buf),n))
n=0
for l in open(sys.argv[1]):
    l=l.rstrip('\n')
    if l.startswith('== '): flush(); buf=[]; cur=l.split()[1]
    elif l.startswith('-- n='): flush(); buf=[]; n=l.split(' ')[2:]
    else: buf.append(l)
flush()
bad=0
for s,v in d.items():
    k={t for t,_ in v}
    if len(k)>1:
        bad+=1; a,b=list(k)[:2]; print(s,len(k),'name sets; differ by',sorted(a^b)[:4])
print(len(d),'shapes,',bad,'with more than one name set')
