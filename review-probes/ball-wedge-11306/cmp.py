import sys,glob,re,collections
def L(pat):
    d={}
    for f in glob.glob(pat):
        for l in open(f,errors='replace'):
            if l.startswith('R '):
                p=l.rstrip().split(' ',3); d[p[1],p[2]]=p[3] if len(p)>3 else ''
    return d
a,b,*gs=sys.argv[1:]
for g in gs:
    x,y=L(a.format(g)),L(b.format(g)); c=collections.Counter(); ok=lambda z:z[:2]=='ok' or z=='empty'; v=lambda z:re.sub(r' geom.*','',z)
    for k in y:
        if k not in x or k[1] in 'AT': continue
        if ok(y[k]) and not ok(x[k]): c['LOST']+=1; print('LOST',*k,x[k][:200])
        elif ok(x[k]) and not ok(y[k]): c['gain']+=1
        elif ok(x[k]): c['both']+=1; c['DIFF']+=v(x[k])!=v(y[k]); (v(x[k])!=v(y[k])) and print('DIFF',*k,v(x[k]),'|',v(y[k]))
        else: c['neither']+=1
    print(g,dict(c))
