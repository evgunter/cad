from n1 import *
import sys,collections
def full(mk,op='union'):
    k=len(mk(Doc())); g=collections.defaultdict(list)
    ex={}
    for o in permutations(range(k)):
        d=Doc(); ms=mk(d); n=d.insert(getattr(Node,op)([ms[i] for i in o])); w,e=where(d,n)
        if e: g['ERR '+re.sub(r'\d+v\d+|[0-9a-f]{12}','#',e[e.find('failed'):])[:110]].append(''.join(map(str,o)))
        else:
            f=sum(len(v) for a,v in w.items() if '"Face"' in a[:16]); ed=sum(len(v) for a,v in w.items() if '"Edge"' in a[:16])
            key=(f,ed,hash(frozenset(w))%9973); g[key].append(''.join(map(str,o))); ex[key]=w
    return g,ex
if __name__=='__main__':
    cases={'col3':lambda d:[col(d,0,0),col(d,90,2),col(d,30,4),K(d,-2,1.5,7)],
     'col3same':lambda d:[col(d,0,0),col(d,0,2),col(d,0,4),K(d,-2,1.5,7)],
     'col3top':lambda d:[col(d,0,0),col(d,90,2),col(d,30,4),K(d,-2,3.5,7)],
     'col3thru':lambda d:[col(d,0,0),col(d,90,2),col(d,30,4),K(d,-2,-1,7)],
     'col3mid':lambda d:[col(d,0,0),col(d,90,2),col(d,30,4),K(d,-2,1.5,4.5)],
     'cone':lambda d:[con(d,0,0,1.2,1.),con(d,0,2,1.,.8),box(d,(-2,0),(1.5,5),(0,2))]}
    up=lambda d,y,h=2:cyl(d,1.,h,axes_at((0,y,0),(0,0,1),(1,0,0)))
    cases['ext3']=lambda d:[up(d,0),up(d,2),up(d,4),K(d,-2,1.5,7)]
    cases['ring3']=lambda d:[R(d,0),box(d,(-1.6,-.5),(-.45,.35),(-.5,.5)),box(d,(.5,1.6),(-.41,.37),(-.52,.47)),box(d,(-.43,.36),(.5,1.6),(-.54,.46))]
    cases['ext2']=lambda d:[up(d,0),up(d,2),K(d,-2,1.5,7)]
    c=sys.argv[1]; g,ex=full(cases[c])
    for k,v in g.items(): print(c,k,len(v),v[:8])
    if len(sys.argv)>2:
        ks=[k for k in g if isinstance(k,tuple)]
        a,b=ex[ks[0]],ex[ks[1]]
        for x in sorted(set(a)-set(b))[:4]: print(' -',a[x],x.replace('"','')[:330])
        for x in sorted(set(b)-set(a))[:4]: print(' +',b[x],x.replace('"','')[:330])
