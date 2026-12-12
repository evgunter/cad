import sys, json, struct, math, collections
sys.path.insert(0,'.')
from allc import tab
K=10; U=1.11e-16
for e in ('1e-6','1e-9','1e-12'):
    eps=float(e)
    for st in ('R',):
        J=[json.loads(l) for l in open('%s_%s.jsonl'%(st,e))]; H=open('%s_%s.head'%(st,e)).read().split('\n'); B=open('%s_%s.base'%(st,e)).read().split('\n'); Bd=open('%s_%s.bodies'%(st,e)).read().split('\n')
        n=0; attributed=collections.Counter(); ids=[]; basebuilt=0; newly=0
        for i,j in enumerate(J):
            d,o=j['d'],j['o']
            if not H[i].startswith('ERR ESC:fillet_leg_fit') or not o.get('centre'): continue
            ok=True
            for nm in ('in','out'):
                run=o['run_'+nm]; sc=o['rho_'+nm]/o['R_'+nm] if d['t'+nm]=='N' else 1.0
                m=run*sc/eps
                if d['t'+nm]=='N' and o['rho_'+nm] < 1.5*K*eps: ok=False
                if not (m>1.3*K or abs(m)<0.7): ok=False
            if not ok: continue
            n+=1; bb=B[i].startswith('OK'); basebuilt+=bb
            if bb: ids.append(i)
            if Bd[i].startswith('AA'):
                rows=tab(Bd[i],eps)
                why='?'
                for row in rows:
                    if 'fit_head' not in row: continue
                    inband=[1<abs(m)<K for m in row['fit_head']]
                    cornerside=row['reach'][0]>=0 and row['reach'][1]>=0
                    if any(inband): why=('corner-side candidate' if cornerside else 'NON-corner-side candidate')+(' (base reading decided)' if not any(1<abs(m)<K for m in row['fit_base']) else ' (base reading in band too)')
                attributed[why]+=1
            else: attributed['line family (not attributed)']+=1
        print('eps',e,': head ESC:fillet_leg_fit although the designed fillet is decided on both legs by exact geometry:',n,'; of those base BUILT:',basebuilt, dict(attributed), 'e.g.', ids[:6])
