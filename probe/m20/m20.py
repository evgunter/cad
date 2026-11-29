import sys,re,collections,ast
T='/root/.local/share/cad-work/boxfinish-m4/tr21/'
def load(tag):
    R=dict(leaf={},nodes={},doors=collections.defaultdict(list),ties=collections.defaultdict(list),calls={},zero={},parted={},final=collections.defaultdict(list),member={},drives=[],bad=0)
    for l in open(T+tag+'.m20',errors='replace'):
        p=l.rstrip('\n').split('\t')
        try:
            k=p[0]
            if k in ('DOOR','TIE0') and p[1] in R['nodes'] and not p[1].endswith('|w'): R['late']=R.get('late',0)+1; continue
            if k=='NOTE':
                if p[1]=='LEAF': R['leaf'][p[2]]=dict(spans=p[3],ms=float(p[4]),verdict=p[5],first=p[6] if len(p)>6 else '')
                elif p[1]=='DRIVE': R['drives'].append(p[2:])
            elif k=='DOOR': R['doors'][p[1]].append(dict(node=p[2],row=p[3],site=p[4].split('/crates/')[-1],n=int(p[5]),names=p[6],margin=p[7],zero=float(p[8]),esc=float(p[9]),invalid=p[10]))
            elif k=='TIE0': R['ties'][p[1]].append(dict(node=p[2],row=p[3],site=p[4].split('/crates/')[-1],name=p[5]))
            elif k=='CALLS':
                d=R['calls'].setdefault(p[1],collections.Counter())
                for row,a,b,c in re.findall(r'"(\w+)": \[(\d+), (\d+), (\d+)\]',p[2]): d[row]+=int(a)
            elif k=='NODES': R['nodes'][p[1]]=dict(x.rsplit(':',1) for x in p[2].split(',') if x); R['nodes'][p[1]]['_evals']=p[3] if len(p)>3 else ''
            elif k=='ZERO': R['zero'][p[1]]=p[2]
            elif k=='PARTED': R['parted'][p[1]]=(p[2],p[3])
            elif k=='FINAL': R['final'][p[1]].append(dict(cls=p[2],spans=p[3],vol=float(p[4]),mass=float(p[5]),detail=p[6] if len(p)>6 else ''))
            elif k=='MEMBER': R['member'][(p[1],p[2])]=(int(p[3].split('=')[1]),int(p[4].split('=')[1]))
        except Exception as e:
            R['bad']+=1
    return R
def K(d): return (d['row'],d['site'],','.join(sorted(re.findall(r'"(\w+)"',d['names']))) if d['row']!='F41' else 'clearance engine')
def kind(ctx): 
    t=ctx.rsplit('|',1)[-1]; return 'leaf' if t.startswith('l') else t
def drive(ctx): return ctx.rsplit('|',1)[0]
if __name__=='__main__':
    tag=sys.argv[1]; R=load(tag)
    zleaf={c:v for c,v in R['leaf'].items() if kind(c)!='leaf'}; R['leaf']={c:v for c,v in R['leaf'].items() if kind(c)=='leaf'}
    leaves=R['leaf']; cert={c for c,v in leaves.items() if v['verdict']=='CERTIFIED'}
    print(tag,'drives',len(R['drives']),'leaves',len(leaves),'certified',len(cert),'bad lines',R['bad'],'zero replays',collections.Counter(v.split(' at ')[0] for v in R['zero'].values()))
    evals=collections.Counter(v.get('_evals') for v in R['nodes'].values()); print('evals per leaf',dict(evals))
    # per row/site/pred
    tab=collections.defaultdict(lambda:collections.Counter()); least={}
    zsites=collections.defaultdict(set); wsites=collections.defaultdict(set)
    for ctx,ds in R['doors'].items():
        for d in ds:
            key=K(d)
            if kind(ctx)=='z': zsites[drive(ctx)].add(key)
            if kind(ctx)=='w': wsites[drive(ctx)].add(key)
    certhold=collections.defaultdict(set); certany=set()
    for ctx,ds in R['doors'].items():
        kd=kind(ctx)
        for d in ds:
            key=K(d); t=tab[key]
            least[key]=d['esc']<1e-300
            t[kd]+=1
            if d['invalid']=='invalid=true': t['invalid']+=1
            if kd=='leaf':
                st=R['nodes'].get(ctx,{}).get(d['node'],'?')
                t['built' if st.startswith('ok') else 'notbuilt:'+st]+=1
                t['zalso' if key in zsites[drive(ctx)] else 'znot']+=1
                t['walso' if key in wsites[drive(ctx)] else 'wnot']+=1
                if ctx in cert: certhold[key].add(ctx); certhold[d['row']].add(ctx); certany.add(ctx)
    tab_other=collections.Counter()
    print('\nDOOR undecided: row | site | predicates | least | leaf total built notbuilt | zero-width also/not | witness(f64) also/not | in z, w, m ctx | invalid | certified leaves holding')
    for key,t in sorted(tab.items(),key=lambda kv:-kv[1]['leaf']):
        if not (t['leaf'] or t['z'] or t['w'] or t['m']): tab_other[key[0]]+=1; continue
        nb=sum(v for k,v in t.items() if k.startswith('notbuilt'))
        print(' | '.join(map(str,[key[0],key[1],key[2],'least' if least[key] else 'band',f"{t['leaf']} {t['built']} {nb}",f"{t['zalso']}/{t['znot']}",f"{t['walso']}/{t['wnot']}",f"{t['z']},{t['w']},{t['m']}",t['invalid'],len(certhold[key])])))
    per=collections.defaultdict(lambda:collections.defaultdict(set)); dl=collections.defaultdict(set)
    for c in leaves: dl[drive(c)].add(c)
    for ctx,ds in R['doors'].items():
        if kind(ctx)=='leaf':
            for d in ds: per[K(d)][drive(ctx)].add(ctx)
    print('\npersistence: key: drives with it, drives where every leaf holds it, leaves holding / leaves in those drives, narrowest-volume leaves holding / all narrowest')
    def volof(c):
        v=1.0
        for lo,hi in re.findall(r'=\[([^,]+),([^\]]+)\]',leaves[c]['spans']): v*=max(float(hi)-float(lo),1e-300)
        return v
    for key,dd in per.items():
        allh=sum(1 for dr,cs in dd.items() if cs>=dl[dr]); hold=sum(len(cs) for cs in dd.values()); tot=sum(len(dl[dr]) for dr in dd)
        nh=nt=0
        for dr,cs in dd.items():
            vs={c:volof(c) for c in dl[dr]}; m=min(vs.values()); nar={c for c,v in vs.items() if v<=m*1.0001}
            nt+=len(nar); nh+=len(nar&cs)
        print(key,len(dd),allh,f'{hold}/{tot}',f'{nh}/{nt}')
    print('keys only outside a drive (no context):',dict(tab_other))
    rows=sorted({k for k in certhold if isinstance(k,str)})
    print('\ncertified leaves holding a dropped undecided outcome: any',len(certany),'of',len(cert),'; per row',{r:len(certhold[r]) for r in rows})
    # ties (zero)
    tt=collections.defaultdict(collections.Counter)
    for ctx,ds in R['ties'].items():
        for d in ds:
            t=tt[(d['row'],d['site'],d['name'])]; kd=kind(ctx); t[kd]+=1
            if kd=='leaf':
                st=R['nodes'].get(ctx,{}).get(d['node'],'?'); t['built' if st.startswith('ok') else 'notbuilt']+=1
    print('\nTIE0 (choose decided Zero): row | site | name | leaf built notbuilt | z w m')
    for key,t in sorted(tt.items(),key=lambda kv:-kv[1]['leaf']): print(' | '.join(map(str,[*key,f"{t['leaf']} {t['built']} {t['notbuilt']}",f"{t['z']} {t['w']} {t['m']}"])))
    calls=collections.Counter()
    for ctx,c in R['calls'].items():
        for r,n in c.items(): calls[(r,kind(ctx))]+=n
    print('\ndoor calls by row,kind',dict(sorted(calls.items())))
    # members for certified leaves holding
    bysp={}
    for c in cert: bysp[(drive(c),leaves[c]['spans'])]=c
    mem=collections.defaultdict(lambda:[0,0,0,0])
    for (dr,sp),(eq,df) in R['member'].items():
        c=bysp.get((dr,sp)); 
        if c is None: mem['?'][0]+=1; continue
        ks=['all']+(['holding']+sorted({d['row'] for d in R['doors'].get(c,[])}) if c in certany else ['clean'])
        for k in ks: mem[k][0]+=1; mem[k][1]+=eq; mem[k][2]+=df; mem[k][3]+=(df>0)
    print('\nmembers: group: leaves, replays equal, differ, leaves with a differing member',dict(mem))
    print('parted (record differs, no turned decision):',len(R['parted']),collections.Counter(bool(v[1]) for v in R['parted'].values()))
    fin=collections.defaultdict(lambda:[0,0.0,0.0])
    for dr,fs in R['final'].items():
        for f in fs:
            k=f['cls']+('/'+f['detail'].split(' ')[0].split('{')[0] if f['cls']=='Budget' else '')
            fin[k][0]+=1; fin[k][1]+=f['vol']; fin[k][2]+=f['mass']
    nd=len(R['final'])
    print('\nfinal leaves over',nd,'drives: class: n, volume sum, mass sum',{k:(v[0],round(v[1],4),round(v[2],4)) for k,v in sorted(fin.items())})
