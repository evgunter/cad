import sys,re,collections
def load(f):
    d={}
    for l in open(f):
        m=re.match(r'PROBE (.*) (q=\S+) d=\S+ => (\S+?)(\(.*\))?(part|faces)? #ms=(\d+)',l)
        if m: d[(m.group(1),m.group(2))]=(m.group(3),int(m.group(6)),(m.group(4) or ''))
    return d
a=load(sys.argv[1]); b=load(sys.argv[2])
moves=collections.Counter(); ex={}
ta=tb=0
for k in sorted(set(a)&set(b)):
    ta+=a[k][1]; tb+=b[k][1]
    if a[k][0]!=b[k][0]:
        side='past' if float(k[1][2:])>1 else 'inside'
        mv=(side,b[k][0]+' -> '+a[k][0]); moves[mv]+=1; ex.setdefault(mv,k)
print('common',len(set(a)&set(b)),'only-head',len(set(a)-set(b)),'only-other',len(set(b)-set(a)))
print('total ms head',ta,'other',tb)
for mv,n in moves.items(): print(n,mv,'e.g.',ex[mv])
# in-band cost
ia=sum(v[1] for k,v in a.items() if float(k[1][2:])<1 and k in b); ib=sum(b[k][1] for k,v in a.items() if float(k[1][2:])<1 and k in b)
print('inside-band ms head',ia,'other',ib)
