"""zn_moves.py <dir> <build> <set> [skip labels]: names that stand alone at a touch point (|x|=r, y=z=0) in one edit and at the other in another"""
import sys,glob,re,collections
d,w,s,*skip=sys.argv[1:]; nm=collections.defaultdict(dict); ed=collections.defaultdict(set)
f=lambda n:re.sub(r'through read [0-9a-f]+','R',re.sub(r'of the profile step [0-9a-f]+ ','',n))
one=collections.Counter()
for p in glob.glob(f'{d}/o-{w}-{s}-?.txt'):
    for l in open(p):
        q=l.rstrip('\n').split('\t')
        if q[0]=='N' and q[5].startswith('V'):
            at=[tuple(map(float,x[2:-1].split(','))) for x in q[5].split('|')]
            if q[3]=='one' and len(at)>1: print('UNTIED AT TWO',q[1:3])
            a,lab=q[1].rsplit('_',1); ed[a].add(lab)
            if abs(at[0][1])+abs(at[0][2])<1e-6 and abs(at[0][0])>.55 and lab not in skip:
                nm[a,q[2],f(q[4])].setdefault(lab,(q[3],[x[0] for x in at])); one[q[3]]+=1
mv=0
for (a,o,n),t in sorted(nm.items()):
    x={xs[0]>0 for how,xs in t.values() if how=='one'}
    if len(x)>1: mv+=1; print('MOVES',a,o,{k:v for k,v in t.items()},n[:300]) if mv<9 else None
print(s,'names at touch points',len(nm),'that move',mv,dict(one))
