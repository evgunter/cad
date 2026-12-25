import sys,collections
def rd(p):
    d={}
    for l in open(p):
        a=l.rstrip('\n').split(' ',2)
        if len(a)==3: d[(a[0],a[1])]=a[2]
    return d
c=collections.Counter(); ex=collections.defaultdict(list)
for m in sys.argv[1:]:
    a,b=rd(m),rd(m[:-1]+'h')
    for k in sorted(set(a)|set(b)):
        x,y=a.get(k),b.get(k); f=k[0].split('/')[0]
        if x is None or y is None: t='follows an earlier step that only one tree builds'
        elif x==y: t='same'
        elif x[:4]=='BODY'==y[:4]: t='BODY differs in its '+('faces' if x.split()[1].split('/')[0]!=y.split()[1].split('/')[0] else 'surface records or counts only')
        else: t=('BODY' if x[:4]=='BODY' else 'refusal' if x[:3]=='ERR' else x[:5])+' -> '+('BODY' if y[:4]=='BODY' else 'refusal' if y[:3]=='ERR' else y[:5])
        c[f,t]+=1; ex[f,t].append(' '.join(k))
for k in sorted(c): print(c[k],*k, '' if k[1]=='same' else ex[k][:7])
