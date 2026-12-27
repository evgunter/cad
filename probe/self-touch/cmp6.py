import re,collections,sys
def load(f):
    d={};k={}
    for l in open(f):
        p=l.split()
        if l.startswith('S ') and len(p)>3 and p[2].isdigit(): d[int(p[2])]={x.split('=',1)[0]:re.sub(r'\d+','#',x.split('=',1)[1])[:95] for x in p[3:]}; k[int(p[2])]=p[1]
    return d,k
(o,ko),(n,kn)=load(sys.argv[1]),load(sys.argv[2])
g=lambda s:s.startswith('right') or s.startswith('empty-r')
print(len(o),len(n),'WRONG',sum('WRONG' in x for v in n.values() for x in v.values()), 'kinds differ',sum(ko[i]!=kn.get(i) for i in ko))
a=[l for l in open(sys.argv[1]) if l.startswith('S -')];b=[l for l in open(sys.argv[2]) if l.startswith('S -')]
print('plain lines differing',sum(x!=y for x,y in zip(sorted(a),sorted(b))),len(a),len(b))
S=[i for i in o if ko[i]=='SELF']
for op in ['aUb','bUa','aIb','bIa','a-b','b-a']:
    lost=[i for i in S if g(o[i][op]) and not g(n[i][op])]
    print(op,'before',sum(g(o[i][op]) for i in S),'after',sum(g(n[i][op]) for i in S),'held',sum('HELD' in n[i][op] for i in S),'lost',len(lost),lost[:6])
pat=collections.defaultdict(list)
for i in S: pat[tuple(('ok' if g(n[i][x]) else n[i][x]) for x in ['aUb','bUa','aIb','bIa','a-b','b-a'])].append(i)
for t,ks in sorted(pat.items(),key=lambda x:-len(x[1])): print(len(ks),ks[:4]); [print('     ',x) for x in t]
