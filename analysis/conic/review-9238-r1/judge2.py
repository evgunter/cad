import sys,collections
U=2**-53
rows=[]
for fn in sys.argv[1:]:
    eps=float(fn.split('_')[-1][:-4])
    for l in open(fn):
        p=l.split(); d=dict(x.split('=',1) for x in p[2:])
        d={k:(float(v) if k!='verdict' else v) for k,v in d.items()}
        d['eps']=eps; d['id']=p[0]; d['tag']=p[1]; d['var']=p[1].split('|')[0]; d['fn']=fn.split('/')[-1]
        rows.append(d)
print(len(rows),'cases')
print('== wrong certifications (cert and true > eps):')
for d in rows:
    if d['verdict']=='cert' and d['true']>d['eps']: print('  ',d['fn'],d['id'],d['tag'],'true=%.3e env=%.3e'%(d['true'],d['env']))
print('== certs with true > env (envelope below truth on a certificate):')
n=0
for d in rows:
    if d['verdict']=='cert' and d['true']>d['env']:
        n+=1
print('   count',n,'of',sum(1 for d in rows if d['verdict']=='cert'))
for key in ['env','own','mean']:
    for scale_name in ['arc','arc+img']:
        hist=collections.Counter(); worst=[]
        for d in rows:
            if d[key]<d['true']:
                sc=max(d['rel'],d['abs'],1.0) + (d['simg'] if scale_name=='arc+img' else 0)
                r=(d['true']-d[key])/(U*sc)
                b=0 if r<1 else 1 if r<4 else 2 if r<16 else 3 if r<64 else 4
                hist[(d['var'] in('minted','along','beta','u0','t0','all','sense','ladder0'),b)]+=1
                worst.append((r,d))
        print(key,scale_name,'deficit in u*scale buckets [<1,<4,<16,<64,>=64] Along-kind:',[hist[(True,i)] for i in range(5)],'Free-kind:',[hist[(False,i)] for i in range(5)])
        worst.sort(key=lambda x:-x[0])
        for r,d in worst[:6]:
            print('    %.1f u*scale: %s %s %s true=%.4e %s=%.4e rel=%.2e abs=%.2e simg=%.2e w=%.2e %s'%(r,d['fn'],d['id'],d['tag'],d['true'],key,d[key],d['rel'],d['abs'],d['simg'],d['w'],d['verdict']))
