import sys
for fn in sys.argv[1:]:
    c={}
    for b in open(fn).read().split('\n'+fn.split('/')[-1][:0]):
        pass
    cur=None; par=''; rows=[]; pend=None
    for l in open(fn):
        if l.startswith('   head'):
            pend=l.strip()
            if ' par |' in l: par=l.strip()
        elif l.startswith('   base') and pend and ' par |' not in l:
            x,y=pend,l.strip(); st=x.split()[1]
            k=lambda s:'ERR' if 'ERR' in s else 'PANIC' if 'PANIC' in s else 'ok'
            if k(x)!=k(y):
                c[(st,k(x),k(y))]=c.get((st,k(x),k(y)),0)+1
                rows.append((k(x)+'<-'+k(y),cur,st,par[11:],(x if k(x)!='ok' else y).split('|')[1][:105]))
        elif l[0]!=' ' : cur=' '.join(l.split()[:3])
    print(fn,c)
    for r in rows: print('  ',*r)
