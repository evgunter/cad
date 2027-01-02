"""Surfaces, faces and vertices of a STEP solid: how many distinct surfaces meet at each vertex, and the closed edges."""
import re,sys,collections
def read(p):
    t=open(p).read(); E=dict((int(a),b) for a,b in re.findall(r'#(\d+) = (.*?);\n',t,re.S)); ref=lambda s:[int(x) for x in re.findall(r'#(\d+)',s)]
    vs=collections.defaultdict(set); ef=collections.defaultdict(list)
    for i,b in E.items():
        if b.startswith('ADVANCED_FACE'):
            r=ref(b); surf=r[-1]
            for bd in r[:-1]:
                for oe in ref(E[ref(E[bd])[0]]):
                    e=ref(E[oe])[0]; ef[e].append(surf)
                    for v in ref(E[e])[:2]: vs[v].add(surf)
    closed=[e for e in ef if len(set(ref(E[e])[:2]))==1]
    return E,ref,vs,ef,closed
if __name__=='__main__':
    n=collections.Counter(); k=collections.Counter()
    for p in sys.argv[1:]:
        E,ref,vs,ef,closed=read(p)
        for v in vs: n[len(vs[v])]+=1
        k[len([1 for e in closed if len(set(ef[e]))==2 and 'B_SPLINE' in E[ref(E[e])[2]]])]+=1
    print('vertices by surfaces there',dict(n),'| files by closed spline rims',dict(k))
