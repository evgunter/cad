import sys,glob,re,collections
def L(w,g):
    d=collections.defaultdict(dict);F={}
    for f in glob.glob(f'n/o-{w}-{g}-?.txt'):
        for l in open(f,errors='replace'):
            if l.startswith('R '):
                p=l.rstrip().split(' ',3); d[p[1]][p[2]]=p[3] if len(p)>3 else ''
    return d
for g in sys.argv[1:]:
    h,m=L('H',g),L('M',g); c=collections.Counter(); R=collections.Counter()
    for n,r in m.items():
        if 'PANIC' in r.get('?',''):
            c['main panics: '+r['?'][6:50]]+=1
            for o,x in h[n].items():
                if o in r or not re.match('(Sub|Inter|Union)_',o): continue
                k='built' if x[:2]=='ok' or x=='empty' else 'refused'; c['new '+k]+=1
                if k=='refused': R[re.sub(r'[0-9a-f]*v?\d[\d.e-]*','#',x)[8:200]]+=1
    for n,r in h.items():
        if 'PANIC' in r.get('?',''): c['PR panics: '+r['?'][6:50]]+=1; print(n,r['?'][:120])
    print(g,dict(c)); 
    for k,v in R.most_common(): print('   ',v,k)
