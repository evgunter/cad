import sys
from collections import Counter
S=sys.argv[1]; ref=sys.argv[2]
for p in ('probe_dump','probe_dump_more'):
  for e in ('1e-9','1.3681e-12'):
    a=[l.split(' ;; ') for l in open(f'{S}/d-{ref}-{p}-{e}.txt')]; b=[l.split(' ;; ') for l in open(f'{S}/d-new-{p}-{e}.txt')]
    for k,name in ((0,'f64'),(1,'box')):
        c=Counter(); eg={}
        for x,y in zip(a,b):
            assert x[2]==y[2]
            kind=x[0][0]; g=x[k].split('one ')[-1].split('box ')[-1]; h=y[k].split('one ')[-1].split('box ')[-1]
            gp,gm,go=g.rsplit('|',2); hp,hm,ho=h.rsplit('|',2)
            tag=None
            if gm!='None' and hm=='None': tag='ANSWERED->REFUSED'
            elif gm=='None' and hm!='None': tag='refused->answered'
            elif gm!=hm and not (kind=='R'): tag='COUNT CHANGED'
            elif go=='0' and ho!='0': tag='CLOSED->OPEN '+('answer' if hm!='None' else 'refusal')
            elif go!='0' and ho=='0': tag='open->closed'
            elif gp!=hp: tag='class changed'
            if tag:
                key=(kind,tag, gp+'->'+hp if tag in('ANSWERED->REFUSED','COUNT CHANGED') or tag.startswith('CLOSED') or kind=='R' else '')
                c[key]+=1; eg.setdefault(key,x[2][:260].strip())
        print('==',ref,p,e,name)
        for key,n in sorted(c.items()): print('  ',n,*key, ('   eg '+eg[key]) if key[1].isupper() or key[1].startswith(('CLOSED','ANSW','COUNT')) else '')
