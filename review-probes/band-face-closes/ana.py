import sys,json,re
from orc import *
f=sys.argv[1]; meta=json.load(open(f+'.json')); eps=1e-9
cases=[];cur=None
for l in open(f+'.out'):
    if l.startswith('CASE '): cur=[l[5:].strip(),[]];cases.append(cur)
    elif cur and l.startswith('  '): cur[1].append(l.strip())
from collections import Counter
C=Counter(); ks=Counter()
for h,ls_ in cases:
    cid=h.rsplit(' ',1)[0]; v0=float(h.rsplit('=',1)[1]); name,verb,tag,size=cid.split('|'); size=float(size)
    m=meta[name]; lim=m['lim']; r=size/lim if lim else 0; inband=abs(size-lim)<20*eps
    head=next((l for l in ls_ if 'HEAD' in l),None); main=next((l for l in ls_ if ' MAIN ' in ' '+l),None)
    def good(l):
        b=[]
        if 'valid=ok' not in l: b.append('INVALID')
        if 'mesh=ok' not in l: b.append('NOMESH')
        x=re.search(r'vol=(\S+) pm=(\S+)',l); t=moved(m['loops'],m['mvs'],size,verb) if r<1 else None
        if t is None: b.append('OVER')
        elif abs(v0-float(x[1])-t)>float(x[2])+1e-7: b.append(f'VOL {v0-float(x[1])} vs {t}')
        return b
    if head is None: print('NOHEAD',cid,ls_); C['nohead']+=1; continue
    if 'HEAD OK' in head:
        b=good(head); C['ok' if not b else 'BADBUILD']+=1
        if b: print('BADBUILD',cid,f'{r:.6f}',b,head[:200])
        continue
    k=re.sub(r'\s*\|.*','',head.split('ERR ')[1]); kk=re.sub(r'[\d.]+','',k)[:55]
    under='under' if r<1 else 'over'
    ks[(under,kk)]+=1
    if kk.startswith(('CLOSES','APART')):
        b=float(k.split()[1])
        if abs(b-lim)>1e-4*lim: print('TOLD',cid,f'{r:.4f}',b,'limit',lim)
    if main:
        ks['main: '+(main.split('MAIN ')[1][:30] if 'ERR' in main else 'OK '+str(good(main)))]+=1
        if r<1 and 'MAIN OK' in main and not good(main): print('FALSEREFUSAL',cid,f'{r:.9f}',head[:160])
    if r<1: C['refused under']+=1
    else: C['refused over']+=1
print(C); [print(v,k) for k,v in ks.most_common()]
