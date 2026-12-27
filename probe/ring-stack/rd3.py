import re,collections
from mini import docs
T=("\n"+open('pinch3.old').read()).split("\n== ")[1:]; P=docs('pinch3.docs')
tot=collections.Counter()
for t in T:
    h,*ls=t.split('\n'); 
    if not h.strip(): continue
    q=h.split()[0]; ps=[l.split() for l in P[q] if l.startswith('prism')]; slab=ps.pop(); at=float(q.split('@')[1]); n=len(ps)
    # node ids of prism i's profile: read off its own row; a wedge's own vertex says which wedge a leaf names
    blocks=re.split(r'\n(?=\d+ (?:prism|union))','\n'.join(ls))
    leaf={}; res=[]
    for b in blocks:
        m=re.match(r'(\d+) (prism|union)\d+ @"(@node\d+)"',b)
        V=re.split(r'\n?  VERTEX ',b)[1:]
        if m[2]=='union':
            out=[]
            for v in V:
                nm=v.split('\n')[1]; lv=re.findall(r'V\{\((@node\d+)\), path: \[CapVertex\((\w+), Piece \{ step: StepId\((@id\d+)\)',nm)
                out.append((nm.split()[0],[f'{a[5:]}{e}{s[3:]}' for a,e,s in lv], 'Merged' in nm, len(re.findall('EdgeCross|Seam|Crossing',nm)), v.count('        to ')))
            res.append(out)
    touch=['abcd'[i]+('>' if float(p[1])==at else '<') for i,p in enumerate(ps) if at in(float(p[1]),float(p[2]))]
    thru=['abcd'[i] for i,p in enumerate(ps) if float(p[1])<at<float(p[2])]
    print(q,'ends',touch,'through',thru); [print('    union',i,len(r),'vertices:',*[f'{a} {l} seam{c} deg{e}' for a,l,b,c,e in r],sep='  ') for i,r in enumerate(res)]
