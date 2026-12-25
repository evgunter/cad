import re,sys,collections
c=collections.Counter(); fl=collections.defaultdict(collections.Counter)
for l in open(sys.argv[1]):
    if 'FALSEOPEN' not in l: continue
    p=re.search(r'first=Some\(\(Some\("([^"]+)',l).group(1); r=re.search(r'read=(\d+) floor=(\d+)',l)
    c[p]+=1; fl[p][int(r.group(2))]+=1
for p in c: print(p,c[p],'floor leaves:',dict(sorted(fl[p].items())))
print('open boxes',sum('false)) dmin' in l for l in open(sys.argv[1])))
