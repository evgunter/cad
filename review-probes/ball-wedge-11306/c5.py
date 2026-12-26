import sys,re,collections,glob
S=sys.argv[1]
def L(w,g):
    d={}
    for f in glob.glob(f'{S}/o-{w}-{g}-?.txt'):
        for l in open(f):
            if l.startswith('R '):
                p=l.rstrip().split(' ',3); d[(p[1],p[2])]=p[3] if len(p)>3 else ''
    return d
for g in sys.argv[2:]:
    h,b=L('head',g),L('base',g); c=collections.Counter()
    for k in b:
        if k[1] in('A','T') or k not in h: continue
        x,y=h[k],b[k]; ok=lambda z:z.startswith('ok') or z=='empty'
        if ok(y) and not ok(x): c['LOST']+=1; print('LOST',*k,x[:200],'| main',y[:60])
        elif ok(x) and not ok(y): c['gain']+=1
        elif ok(x):
            c['both']+=1; v=lambda z:re.sub(r' geom.*','',z)
            if v(x)!=v(y): c['DIFF']+=1; print('DIFF',*k,v(x),'| main',v(y))
        else: c['neither']+=1
    print(g,dict(c))
