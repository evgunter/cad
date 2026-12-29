"""zn_orders.py <dir> <build> <set>..: do the names of the touch points follow the member order"""
import sys,glob,re,collections
d,w,*S=sys.argv[1:]
f=lambda n:re.sub(r'node <\d+>$','node <#>',re.sub(r'at node <\d+>','at #',re.sub(r'of node <(\d\d+|\d)> *(?=$|,|and|meets|enter)',lambda m:m[0],n)))
for s in S:
    T=collections.defaultdict(dict)
    for p in glob.glob(f'{d}/o-{w}-{s}-?.txt'):
        for l in open(p):
            q=l.rstrip('\n').split('\t')
            if q[0]=='N' and q[5].startswith('V') and re.match('=I',q[2]):
                at=[tuple(map(float,x[2:-1].split(','))) for x in q[5].split('|')]
                n=re.sub(r'<\d+>',lambda m:m[0] if int(m[0][1:-1])<9 else '<#>',q[4])
                T[q[1],''.join(sorted(q[2][2:]))].setdefault(q[2],{})[n]=q[5]
    touch=lambda v:any(abs(float(a.split(',')[1]))+abs(float(a.split(',')[2][:-1]))<1e-6 and abs(float(a[2:].split(',')[0]))>.55 for a in v.split('|'))
    c=collections.Counter(); ex=[]
    for k,o in T.items():
        t=[{n:v for n,v in names.items() if touch(v)} for names in o.values()]
        if len(t)>1 and any(t): c['same at the touch' if all(x==t[0] for x in t) else 'DIFFERS at the touch']+=1; (all(x==t[0] for x in t)) or ex.append(k)
        if len(t)>1: x=list(o.values()); c['all vertices same' if all(y==x[0] for y in x) else 'some vertex differs']+=1
    print(w,s,dict(c),ex[:5])
