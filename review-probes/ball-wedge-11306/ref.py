import sys,glob,re,collections
def L(w,g):
    d={}
    for f in glob.glob(f'n/o-{w}-{g}-?.txt'):
        for l in open(f,errors='replace'):
            if l.startswith('R '):
                p=l.rstrip().split(' ',3); d[p[1],p[2]]=p[3] if len(p)>3 else ''
    return d
sh=lambda x:'ok' if x[:2]=='ok' or x=='empty' else re.sub(r'[0-9a-f]*v?\d[\d.e-]*','#',x.replace('REFUSED ',''))[:130]
for g in sys.argv[1:]:
    h,m=L('H',g),L('M',g); c=collections.defaultdict(list)
    for k in h:
        if k[1][:3] in('Sub','Int','Uni'): c[sh(m.get(k,'?'))[:60],sh(h[k])].append(k)
    print('==',g)
    for (a,b),v in sorted(c.items(),key=lambda x:-len(x[1])):
        if b!='ok' and a!='?': print(len(v),'| main:',a,'| PR:',b,'|',*v[0],*(v[-1]))
