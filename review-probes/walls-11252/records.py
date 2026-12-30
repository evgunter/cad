"""records.py <pr> <main> <set>..: contact records, PR against main and order against order: where the two cells stand, and the member cells cited"""
import sys,glob,re,collections
n=lambda s:re.sub(r'at node <\d+>|of node <(1[2-9]|[2-9]\d)>','',re.sub(r'through read [0-9a-f]{12}','r',s))
def L(b,s):
    R=collections.defaultdict(list); ok={}
    for f in glob.glob(f'o-{b}-{s}-?.txt'):
        for l in open(f):
            p=l.rstrip('\n').split('\t')
            if p[0]=='R': R[p[1],p[2]].append((p[3],n(p[4])))
            if p[0]=='B': ok[p[1],p[2]]=re.sub(r'vol=\S+ ','',p[3])
    return R,ok
c=collections.Counter()
for s in sys.argv[3:]:
    (H,ho),(M,mo)=L(sys.argv[1],s),L(sys.argv[2],s)
    for k in ho:
        if k in mo:
            c['both']+=1; same=ho[k]==mo[k]; a,b=sorted(H[k]),sorted(M[k])
            c['records']+=len(a)
            if a==b: c['same']+=1
            elif [x[0] for x in a]==[x[0] for x in b]: c['same places, other cites']+=1; print('CITES',s,k,[x for x in a if x not in b][:1],'| main',[x for x in b if x not in a][:1])
            else:
                c['other places'+('' if same else ' (body differs)')]+=1
                if same: print('PLACES',s,k,len(a),len(b),[x for x in a if x not in b][:2],'| main',[x for x in b if x not in a][:2])
print(dict(c))
