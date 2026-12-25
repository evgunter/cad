import json,sys
S=sys.argv[1]
def L(m,w): return json.load(open(f'{S}/r/{m}-{w}.json'))
for m in('t1','t1e','t5'):
    h,b=L(m,'head'),L(m,'base'); both=lost=gain=0
    for n in b:
        for q in set(h[n])|set(b[n]):
            if q in('vol','ERR'): continue
            x,y=h[n].get(q),b[n].get(q); D=lambda z:isinstance(z,(dict,list)) or z=='empty'
            if n.startswith('pat'): print(n,q,x==y if D(x)==D(y) else (x,str(y)[-160:])) if m=='t5' else 0
            if D(y) and not D(x): lost+=1; print('LOST',m,n,q,x,y)
            elif D(x) and not D(y): gain+=1
            elif D(x): both+=1; 
            if isinstance(x,dict) and isinstance(y,dict) and x.get('tied',0)>y.get('tied',0): print('TIE',m,n,q,x,y)
    print(m,len(b),'both',both,'gain',gain,'lost',lost)
import glob
h,b=[json.load(open(f'{S}/r/all1/{w}.json')) for w in('head','base')]
for k in h:
    if 'ties' in h[k] and 'ties' in b[k] and sum(h[k]['ties'])>sum(b[k]['ties']): print('TIE',k,h[k]['ties'],b[k]['ties'],h[k]['fev'],b[k]['fev'])
