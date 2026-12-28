import sys,collections
a,b=({l.split('|')[0].split(' ')[0]:l for l in open(f)} for f in sys.argv[1:3])
def k(l):
    t=l.split('|')[1].split()
    if t[0]!='ok': return ' '.join(t[:3])[:60]
    return 'ok '+' '.join(x for x in t if x in('right','WRONG'))
c=collections.Counter(); ex={}
for i in a:
    if i in b and '|' in a[i] and '|' in b[i]:
        p=(k(a[i]),k(b[i])); c[p]+=1; ex.setdefault(p,[]).append(i)
        if p[0].startswith('ok') and p[1].startswith('ok') and a[i].split('|')[1]!=b[i].split('|')[1]: c['ok but text differs']+=1; ex.setdefault('ok but text differs',[]).append(i)
for p,n in c.most_common():
    if p=='ok but text differs' or p[0]!=p[1]: print(n,p,ex[p][:6])
print('same:',sum(n for p,n in c.items() if isinstance(p,tuple) and p[0]==p[1]),'of',sum(n for p,n in c.items() if isinstance(p,tuple)))
