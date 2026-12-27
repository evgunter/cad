from mini import *
def parse(b):
    ps=[l for l in b if l.startswith('prism')]; return ps[:-1],ps[-1],b[0]
def build(ps,slab,z,o='intersect'):
    L=[z]+ps+[slab]; n=len(ps); at=0
    for i in range(1,n): L.append(f'op union {at} {i}'); at=n+i
    L.append(f'op {o} {at} {n}'); return L
def rot(p,t): q=p.split(); c=q[3:]; return ' '.join(q[:3]+c[t:]+c[:t])
def reduce(ps,good):
    ps=list(ps); ch=True
    while ch:
        ch=False
        c={str(i):ps[:i]+ps[i+1:] for i in range(len(ps)) if len(ps)>2}
        for i,q in c.items():
            if good(q): ps=q; ch=True; break
    return ps
def pair(w,ps,slab,z,i,t):
    key=ps[i]
    def good(q):
        if key not in q: return False
        j=q.index(key); r=list(q); r[j]=rot(key,t)
        x=run(w,{'a':build(q,slab,z),'b':build(r,slab,z)}); s={x.get('a'),x.get('b')}
        return len(s)==2 and 'x' not in s and None not in s
    assert good(ps),(w,i,t); return reduce(ps,good),key
D=docs()
if __name__=="__main__":
  for q,w,i,t in(('w2036','stack',5,2),('w269','main',4,1),('w858','main',6,1),('w9','main',2,1)):
      ps,slab,z=parse(D[q+'v0']); r,key=pair(w,ps,slab,z,i,t)
      print('==',q,w,'turned',r.index(key),'by',t); print('\n'.join(r))
      o={}
      for n,p in enumerate(itertools.permutations(r)):
          if n<24:
              j=p.index(key); s=list(p); s[j]=rot(key,t); o[f'a{n}']=build(list(p),slab,z); o[f'b{n}']=build(s,slab,z)
      for ww in('main','stack'): x=run(ww,o); print(ww,'orders: as written',[x.get(f'a{n}') for n in range(len(o)//2)],'turned',[x.get(f'b{n}') for n in range(len(o)//2)])
  