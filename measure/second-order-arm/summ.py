import re,collections,sys
def summ(path):
    by=collections.defaultdict(collections.Counter)
    for l in open(path):
        if not l.startswith('TMPGATE'): continue
        t=re.search(r'test=(\S+)',l).group(1).split('::')[-1]
        sc=re.search(r'door=\S+ (\S+)',l).group(1)
        v=re.search(r'verdict=(.*?) receipt',l).group(1)
        if v.startswith('Refused'):
            m=re.search(r'(Uncertified|Budget|\w+) \{.*?shared: (\w+)\(.*?arm: (\w+)',v)
            v='R:'+(f"{m.group(1)}/{m.group(2)}/{m.group(3)}" if m else v[:40])
        elif v.startswith('Crosses'): v='Crosses'
        by[t][sc+' '+v]+=1
    return by
a=summ(sys.argv[1]); b=summ(sys.argv[2])
for t in sorted(set(a)|set(b)):
    if a[t]!=b[t]: print(t,'\n   B',dict(a[t]),'\n   A',dict(b[t]))
