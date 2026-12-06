import sys,collections,os
sys.path.insert(0,'/root/.local/share/cad-work/boxfinish-m4')
import m20
from m20 import kind,drive
T='/root/.local/share/cad-work/boxfinish-m4/tr22/'; m20.T=T
tags=sys.argv[1:]; R={t:m20.load(t) for t in tags}
common=set.intersection(*[set(R[t]['final']) for t in tags]); common={d for d in common if 'width_threshold' not in d}
print('drives in all runs:',len(common),'| missing per run:',{t:sorted(x.split('::')[-1][:60] for x in set(R[tags[0]]['final'])-set(R[t]['final']))[:8] for t in tags[1:]})
for t in tags:
    fin=collections.Counter(); vol=collections.Counter()
    for dr in common:
        for f in R[t]['final'][dr]:
            k=f['cls']+('(turned=0)' if f['cls']=='FlipCrossing' and f['detail'].startswith('turned=0 structure=0') else ''); fin[k]+=1; vol[k]+=f['vol']
    lv=[v for c,v in R[t]['leaf'].items() if kind(c)=='leaf' and drive(c) in common]
    print('%-22s leaves %6d leaf s %5.0f | %s'%(t,len(lv),sum(v['ms'] for v in lv)/1e3,'  '.join('%s %d %.4f'%(k,fin[k],vol[k]) for k in sorted(fin))))
