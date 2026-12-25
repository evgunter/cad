import json,random,sys,re
r=json.load(open(sys.argv[1])); r=[(s,o) for s,o in r if o]
print(len(r),'scenes',sum(len(o) for _,o in r),'cells')
def sh(j):
    if isinstance(j,str): j=json.loads(j)
    return '·'.join(seg(x) for x in j['path'])+'@'+str(j['node']).split(':')[0]
def seg(x):
    if isinstance(x,str): return x
    k,v=next(iter(x.items()))
    if k=='From': return 'From('+sh(v['of'])+')'
    return k+'('+val(v)+')'
def val(v):
    if isinstance(v,dict) and 'path' in v: return sh(v)
    if isinstance(v,dict): return ','.join(f'{a}={val(b)}' for a,b in v.items())
    if isinstance(v,list): return '['+' ; '.join(val(b) for b in v)+']'
    return str(v)
q=random.Random(7); 
from collections import Counter
print(Counter(k for _,o in r for k,*_ in o))
for s,o in q.sample(r,10):
    k,p,b,h=q.choice(o); print('\n##',*s,'renamed here',len(o),k,[round(x,3) for x in p]); print(' MAIN',sh(b)); print(' HEAD',sh(h))
print('\n=== kinds')
def top(n): return '·'.join(next(iter(x)) if isinstance(x,dict) else x for x in json.loads(n)['path'])
c=Counter(); ex={}
for s,o in r:
    for k,p,b,h in o:
        t=(k,top(b),top(h)); c[t]+=1; ex.setdefault(t,set()).add(' '.join(s))
for t,v in c.most_common(): print(v,*t,sorted(ex[t])[:5])
print('=== more')
for want in (('E','Merged','From·Fragment'),('E','Seam','Seam·Fragment'),('F','SectionFace·Fragment','SectionFace·Fragment'),('F','SplitFragment·Fragment','SplitFragment·Fragment'),('F','Merged','Merged')):
    l=[(s,p,b,h) for s,o in r for k,p,b,h in o if (k,top(b),top(h))==want]
    s,p,b,h=l[0]; print('##',*s,want[0],[round(x,3) for x in p]);print(' MAIN',sh(b)[:900]);print(' HEAD',sh(h)[:900])
