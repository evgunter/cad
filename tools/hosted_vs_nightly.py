import re,glob,collections,sys
exec(open('cmp.py').read().split("N={}")[0])
want=sys.argv[1:]
g=collections.defaultdict(lambda:[0,0.,0.,0.,''])
for e in('default','least','1E-06'):
    n=load(glob.glob(f'/root/work/ci/ni/0101-*eps{e}shard*.log'))
    for f in glob.glob('l/*.log'):
        i=f[2:-4]; nm=J[i][3] if i in J else i; fe={'1e-6':'1E-06'}.get(eps(nm),eps(nm))
        if fe!=e: continue
        for k,v in load([f]).items():
            if k in n:
                x=g[(e,k.split()[0],nm[:30])]; x[0]+=1;x[1]+=v[0];x[2]+=n[k][0]
                if v[0]>x[3]: x[3]=v[0];x[4]=k.split(' ',1)[1]
    if e=='default':
        c=collections.defaultdict(lambda:[0,0.,0.,''])
        for k,v in n.items():
            b=k.split()[0]; c[b][0]+=1;c[b][1]+=v[0]
            if v[0]>c[b][2]: c[b][2]=v[0];c[b][3]=k.split(' ',1)[1]
        for b,x in sorted(c.items(),key=lambda t:-t[1][1]): print(f'opt2 {b:30} {x[0]:6} {x[1]:8.1f}s max {x[2]:6.1f} {x[3][:70]}')
for k,x in sorted(g.items()):
    if any(w==k[1] for w in want): print(k,x[0],f'opt0 {x[1]:.0f}s opt2 {x[2]:.0f}s max {x[3]:.1f} {x[4][:70]}')
