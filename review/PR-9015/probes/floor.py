import sys,collections
src=open('oracle.py').read().replace('\nmain()\n','\n'); ns={}; exec(src,ns); judge=ns['judge']; resid=ns['resid']; fl=ns['fl']
for fn in sys.argv[1:]:
    mx=collections.defaultdict(float)
    for l in open(fn):
        r=l.rstrip('\n').split('\t')
        if r[0]!='ray' or not r[16].startswith('two') or r[6] not in('0','1000') or r[13]!='about': continue
        if float(r[5])<0.1: continue
        j=judge(r)
        for h in r[16][4:].split(','):
            k=(r[3],'D='+r[6]); mx[k]=max(mx[k],float(abs(resid(j,fl(h)))))
    print(fn.split('/')[-1],{k:'%.1e'%v for k,v in sorted(mx.items())})
