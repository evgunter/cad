"""land.py <shapes>...: does a face name that main gave ever sit on another face in the head's table of the same order?"""
import sys,collections
exec(open('cmp.py').read().split("b,h=")[0])
C=collections.Counter(); bad=[]
for a in sys.argv[1:]:
    n,e=a.split(':'); b,h=rd(f'{n}.base.{e}.out'),rd(f'{n}.head.{e}.out')
    for s in h:
        for o in h[s]:
            x,y=b[s].get(o),h[s][o]
            if not x or x[0][:1]!=' ' or y[0][:1]!=' ': continue
            T=lambda t:{(l.split('] ',1)[1].replace(' TIE','')):None for l in t}
            def M(t):
                d=collections.defaultdict(set)
                for l in t:
                    p,q=l.replace(' TIE','').split('] ',1); d[q].add(p)
                return d
            X,Y=M(x),M(y)
            for q,p in X.items():
                r=Y.get(q)
                if r is None: C['gone']+=1
                elif r==p: C['same']+=1
                elif r<p: C['tie narrowed']+=1; bad.append((s,o,q,p,r,'narrowed'))
                else: C['LANDS ELSEWHERE']+=1; bad.append((s,o,q,p,r,'lands'))
print(dict(C)); [print(z) for z in bad[:6]]
