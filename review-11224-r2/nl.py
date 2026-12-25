import glob,collections,re
d=collections.defaultdict(dict)
for p in glob.glob('nl/*'):
    b=p.split('/')[1].split('.')[0]
    for l in open(p):
        f=l.rstrip('\n').split('\t'); r=next(x for x in f if x.startswith(('OK','ERR','PANIC')))
        m='OK '+' '.join(r.split()[1:4]) if r[:2]=='OK' else (re.findall(r'why: (.{0,45})',r) or [r[:60]])[0]
        d[f[0]][b]=m
c=collections.Counter((k.split('/')[0],v.get('main','-'),v.get('head','-')) for k,v in d.items())
for k,n in sorted(c.items()): print(n,k)
