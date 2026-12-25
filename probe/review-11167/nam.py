import re,sys,collections
L={};c=collections.Counter()
for l in open(sys.argv[1]):
    p=l.rstrip('\n').split(' ',2)
    if len(p)==3: L[p[0],p[1]]=p[2]
for (t,o),r in L.items():
    if '/rfalse' not in t or not r.startswith('BODY'): continue
    q=L.get((t.replace('rfalse','rtrue'),o),'')
    if not q.startswith('BODY') or q.split()[1].split('/')[0]!=r.split()[1].split('/')[0]: continue
    a,b=[re.search(r'U(\d+)S(\d+)D(\d+)',x).groups() for x in(r,q)]
    k='same' if a==b else 'U differs' if a[0]!=b[0] else 'S differs' if a[1]!=b[1] else 'D only'
    c[k]+=1
    if k in('U differs','S differs') and c[k]<4: print(t,o,a,b)
print(sys.argv[1],c)
