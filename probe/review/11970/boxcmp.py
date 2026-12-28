import sys,collections
def rd(f):
    d={}
    for l in open(f):
        t=l.split(' | ')
        if len(t)<3: continue
        for x in t[1].split(' ; '):
            n,s=x.split(':',1); d[t[0],n]=('closes' if s.startswith('closes') else 'PARTS' if s.startswith('PARTS') else s[:20]), s
    return d
a,b=rd(sys.argv[1]),rd(sys.argv[2]); c=collections.defaultdict(list)
for k in a:
    if k in b: c[k[1],a[k][0],b[k][0]].append(k[0])
    if k in b and a[k][0]==b[k][0]=='closes' and a[k][1]!=b[k][1]: c['closes otherwise'].append((k,a[k][1],b[k][1]))
for k,v in sorted(c.items(),key=str): print(k,len(v),v[:5] if k=='closes otherwise' or k[1]!=k[2] else '')
