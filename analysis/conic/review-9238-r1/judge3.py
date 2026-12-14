import sys,collections
U=2**-53
rows=[]
for fn in sys.argv[1:]:
    eps=float(fn.split('_')[-1][:-4])
    for l in open(fn):
        p=l.split(); d=dict(x.split('=',1) for x in p[2:])
        d={k:(float(v) if k!='verdict' else v) for k,v in d.items()}
        d['eps']=eps; d['id']=p[0]; d['tag']=p[1]; d['var']=p[1].split('|')[0]; d['fn']=fn.split('/')[-1]
        d['sc']=max(d['rel'],d['abs'],1.0)
        rows.append(d)
along=[d for d in rows if d['simg']==0]
print(len(rows),'cases;',len(along),'Along-kind')
certs=[d for d in rows if d['verdict']=='cert']
print('certs',len(certs),' wrong certs (true>eps):',[(d['fn'],d['id'],d['tag'],'true=%.3e env=%.3e sc=%.2e w=%.2e'%(d['true'],d['env'],d['sc'],d['w'])) for d in certs if d['true']>d['eps']])
inbox=[d for d in along if d['sc']<=1e3]
for key in ['env','envq']:
    for name,S in [('Along in-box(sc<=1e3)',inbox),('Along all',along)]:
        bad=[d for d in S if d[key]<d['true']]
        h=collections.Counter()
        for d in bad:
            r=(d['true']-d[key])/(U*d['sc']); h[0 if r<1 else 1 if r<4 else 2 if r<16 else 3 if r<64 else 4]+=1
        print(key,name,'below true',len(bad),'of',len(S),'buckets u*scale [<1,<4,<16,<64,>=64]:',[h[i] for i in range(5)],
              'max abs deficit %.3e'%max([d['true']-d[key] for d in bad] or [0]), 'max deficit/eps %.3f'%max([(d['true']-d[key])/d['eps'] for d in bad] or [0]))
        bad.sort(key=lambda d:-(d['true']-d[key])/(U*d['sc']))
        for d in bad[:5]:
            print('    %.0f u*sc  %s %s %s true=%.4e env=%.4e envq=%.4e sc=%.2e w=%.2e %s'%((d['true']-d[key])/(U*d['sc']),d['fn'],d['id'],d['tag'],d['true'],d['env'],d['envq'],d['sc'],d['w'],d['verdict']))
