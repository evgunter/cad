"""Second-reviewer readout 1: rows.json -> results.json. Seeded; intervals are 90%, unit-level bootstrap.
FF pairs are symmetrised: the two Fables are exchangeable, so 'what a second Fable adds' is the mean of the two directions."""
import json, sys, numpy as np
H=sys.argv[1] if len(sys.argv)>1 else '.'
rng=np.random.default_rng(20261222); N=20000
rows=json.load(open(f'{H}/rows.json'))
SHIPPED={'wrong-behaviour','unsound-or-false-refusal','performance','design'}
C=[r for r in rows if r['mode']=='concurrent']
fair=[r for r in C if r['counted']]
def side(r,want):  # slots by role
    ff=r['arm']=='FF'
    s={v['slot']:v for v in r['reviews']}
    if ff: return ['R1','R2']
    return [k for k in ('R1','R2') if (want in s[k]['model'])]
def uni(r,slots,f):
    k={'R1':'uni_r1','R2':'uni_r2'}
    return float(np.mean([f(r,s,k[s]) for s in slots]))
F={'major':lambda r,s,k:r['pair'][k+'_major'],
   'major_shipped':lambda r,s,k:sum(m['slot']==s and m['kind'] in SHIPPED for m in r['uni_majors']),
   'minor':lambda r,s,k:r['pair'][k+'_minor'],
   'minor_behaviour':lambda r,s,k:sum(m['slot']==s for m in (r['uni_minors_behaviour'] or [])),
   'demo':lambda r,s,k:r['pair'][k+'_demo'],
   'all':lambda r,s,k:r['pair'][k],
   'any_major':lambda r,s,k:float(r['pair'][k+'_major']>0)}
def boot(x):
    x=np.array(x,float); b=x[rng.integers(0,len(x),(N,len(x)))].mean(1)
    return dict(n=len(x),mean=float(x.mean()),total=float(x.sum()),lo=float(np.quantile(b,.05)),hi=float(np.quantile(b,.95)))
def run(rs):
    FO=[r for r in rs if r['arm']=='FO']; FF=[r for r in rs if r['arm']=='FF']
    o={'n_FO':len(FO),'n_FF':len(FF)}
    for m,f in F.items():
        a=np.array([uni(r,side(r,'Opus'),f) for r in FO]); b=np.array([uni(r,['R1','R2'],f) for r in FF]); c=np.array([uni(r,side(r,'Fable'),f) for r in FO])
        d=b[rng.integers(0,len(b),(N,len(b)))].mean(1)-a[rng.integers(0,len(a),(N,len(a)))].mean(1)
        o[m]={'opus_adds_to_fable':boot(a),'fable_adds_to_fable':boot(b),'fable_adds_to_opus':boot(c),
              'FFminusFO':dict(est=float(b.mean()-a.mean()),lo=float(np.quantile(d,.05)),hi=float(np.quantile(d,.95)),p_gt0=float((d>0).mean()))}
        # permutation test of the arm label
        z=np.concatenate([a,b]); obs=b.mean()-a.mean(); p=0
        for _ in range(5000):
            q=rng.permutation(z); p+= (q[len(a):].mean()-q[:len(a)].mean())>=obs-1e-12
        o[m]['perm_p_one_sided']=p/5000
    # share of all known MAJOR-graded issues one report contains
    def share(rs,which):
        num=den=0
        B=np.array([r['pair']['bilateral_major'] for r in rs],float); U=np.array([[r['pair']['uni_r1_major'],r['pair']['uni_r2_major']] for r in rs],float)
        own=np.array([np.mean([U[i][0 if s=='R1' else 1] for s in side(r,which)]) for i,r in enumerate(rs)])
        n=B+own; t=B+U.sum(1); idx=rng.integers(0,len(rs),(N,len(rs)))
        v=n[idx].sum(1)/t[idx].sum(1)
        return dict(num=float(n.sum()),den=float(t.sum()),est=float(n.sum()/t.sum()),lo=float(np.quantile(v,.05)),hi=float(np.quantile(v,.95)))
    o['contains']={'fable_in_FF':share(FF,'Fable'),'fable_in_FO':share(FO,'Fable'),'opus_in_FO':share(FO,'Opus')}
    o['majors_per_review']={'fable_FF':boot([np.mean([v['major'] for v in r['reviews'][:2]]) for r in FF]),
      'fable_FO':boot([next(v['major'] for v in r['reviews'] if 'Fable' in v['model']) for r in FO]),
      'opus_FO':boot([next(v['major'] for v in r['reviews'] if 'Opus' in v['model']) for r in FO])}
    return o
R={'population':dict(rows=len(rows),concurrent=len(C),fair=len(fair),excluded=[(r['pr'],r['arm'],r['exclusion_reason']) for r in C if not r['counted']],sequential=len(rows)-len(C),
     programs=len({r['program'] for r in rows}),dates=[min(r['date'] for r in rows),max(r['date'] for r in rows)])}
R['main']=run(fair)
R['sens_drop_restarted']=run([r for r in fair if r['pr'] not in (9529,9591)])
R['sens_all']=run(C)
# cost, time
def med(x): x=[y for y in x if y is not None]; return dict(n=len(x),median=float(np.median(x)),mean=float(np.mean(x))) if x else None
rv=[(r,v) for r in fair for v in r['reviews'][:2]]
R['cost']={m:med([v['cost_usd'] for r,v in rv if m in v['model']]) for m in('Opus','Fable')}
R['minutes']={m:med([v['minutes'] for r,v in rv if m in v['model']]) for m in('Opus','Fable')}
def pr(r,k):
    a,b=[v[k] for v in r['reviews'][:2]]; return (a,b) if a is not None and b is not None else None
lat={}
for arm in('FO','FF'):
    x=[]
    for r in fair:
        if r['arm']==arm and pr(r,'minutes'):
            a,b=pr(r,'minutes')
            base=(a+b)/2 if arm=='FF' else next(v['minutes'] for v in r['reviews'] if 'Fable' in v['model'])
            x.append(max(a,b)-base)
    lat[arm]=med(x)
R['added_wait_min']=lat
ratio=[next(v['cost_usd'] for v in r['reviews'] if 'Opus' in v['model'])/next(v['cost_usd'] for v in r['reviews'] if 'Fable' in v['model']) for r in fair if r['arm']=='FO' and pr(r,'cost_usd')]
R['cost_ratio_opus_over_fable_paired']=dict(n=len(ratio),geo=float(np.exp(np.mean(np.log(ratio)))))
R['kinds']={}
for r in fair:
    for m in r['uni_majors']:
        w=next(v['model'][:5].strip() for v in r['reviews'] if v['slot']==m['slot'])
        key=f"{r['arm']}:{w}"; R['kinds'].setdefault(key,{}); R['kinds'][key][m['kind']]=R['kinds'][key].get(m['kind'],0)+1
S=[r for r in rows if r['mode']=='sequential']
R['sequential']={a:dict(n=sum(r['arm']==a for r in S),ran=sum(r['arm']==a and r['sequential']['second_ran'] for r in S),new_major=sum((r['sequential']['second_new_major'] or 0) for r in S if r['arm']==a),new_minor=sum((r['sequential']['second_new_minor'] or 0) for r in S if r['arm']==a)) for a in('FO','FF')}
e=sum(r['byte']%2==0 for r in rows); R['draws']=dict(even=e,n=len(rows))
R['orch']={m:sum(m in (r['orchestrator'] or '') for r in rows) for m in('Opus','Fable')}
json.dump(R,open(f'{H}/results.json','w'),indent=1)
def show(d,i=0):
    for k,v in d.items():
        if isinstance(v,dict) and any(isinstance(x,dict) for x in v.values()): print(' '*i+k); show(v,i+2)
        else: print(' '*i+k, {a:(round(b,3) if isinstance(b,float) else b) for a,b in v.items()} if isinstance(v,dict) else v)
show({k:v for k,v in R.items() if not k.startswith('sens')})
for s in('sens_drop_restarted','sens_all'): print(s,{k:(round(v['opus_adds_to_fable']['mean'],3),round(v['fable_adds_to_fable']['mean'],3)) for k,v in R[s].items() if isinstance(v,dict) and 'FFminusFO' in v})
