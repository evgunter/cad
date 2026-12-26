import glob,re,collections
S='@S@/out/'
def load(t):
    d={}
    for f in glob.glob(S+f'cap-{t}-*.txt'):
        for l in open(f):
            if ' | ' in l:
                h,v=l.rstrip('\n').split(' | ',1); d[h.split()[1]]=(h,v)
    return d
def k(v):
    if v.startswith('OK'): return 'OK '+v.split()[-1]
    m=re.search(r'verdict: (\w+)',v); s=re.search(r'predicate: Some\("([^"]*)',v)
    return ' '.join(v.split()[:2])+(' '+m[1] if m else '')+(' '+s[1].split('::')[-1] if s else '')
a,b=load('mut2'),load('m2'); ks=sorted(a.keys()&b.keys(),key=lambda x:tuple(map(int,x.split('.')))) if a else []
print(len(a),len(b),len(ks))
for x,n in collections.Counter((k(a[q][1]),k(b[q][1])) for q in ks).most_common(): print(n,x)
ok=lambda v:v.startswith('OK') and v.endswith(' ok')
lost=[q for q in ks if ok(b[q][1]) and not ok(a[q][1])]; print('LOST',len(lost),'GAINED',sum(ok(a[q][1]) and not ok(b[q][1]) for q in ks))
c=collections.Counter(re.search(r'\.(\d)',q)[1]+' '+re.search(r'bump=\S+',a[q][0])[0] for q in lost); print(sorted(c.items()))
for q in lost[:14]: print(a[q][0],'|',a[q][1][:330],'\n    main:',b[q][1])
