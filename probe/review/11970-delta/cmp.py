import sys,collections
def load(f):
    d={}
    for l in open(f):
        if l.startswith(' ') or '|' not in l: continue
        i,_,t=l.partition(' | '); d[i.split(' ')[0]]=(i,t.strip())
    return d
def k(t):
    w=t.split()
    if w[0]=='ok': return 'ok '+w[1]+' '+w[2]
    return ' '.join(w[:2])[:70]
a,b=load(sys.argv[1]),load(sys.argv[2]); c=collections.Counter(); ex={}
for i in a:
    if i in b:
        p=(k(a[i][1]),k(b[i][1])); c[p]+=1; ex.setdefault(p,[]).append(i)
ok=lambda s:s.startswith('ok right')
print('poses',sum(c.values()),'main right',sum(n for p,n in c.items() if ok(p[0])),'head right',sum(n for p,n in c.items() if ok(p[1])),'LOST',sum(n for p,n in c.items() if ok(p[0]) and not ok(p[1])),'head wrong',sum(n for p,n in c.items() if 'WRONG' in p[1]),'main wrong',sum(n for p,n in c.items() if 'WRONG' in p[0]))
for p,n in c.most_common():
    if p[0]!=p[1] or 'WRONG' in p[1] or 'PANIC' in p[1]: print(n,p,ex[p][:5])
