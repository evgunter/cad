import json,glob,re
for f in sorted(glob.glob('out2/*.jsonl')):
    test=None
    for l in open(f):
        d=json.loads(l)
        if d['k']=='proc': test=[a for a in d['args'] if '::' in a][0].split('::')[0]; continue
        for w,f6 in zip(d['wide'],d['f64']):
            if not (w[2]=='failed' and f6[2]=='ok'): continue
            encs=re.findall(r'Enclosure \{ lo: ([-0-9.e]+), hi: ([-0-9.e]+)',(w[3] or ''))
            preds=re.findall(r'predicate: Some\("(\w+)"\)',(w[3] or ''))
            p=preds[0]
            row=[]
            for m in d['members']:
                vals=[a for a in m['small'] if a['p']==p]
                mx=max([max(abs(a['enc'][0]),abs(a['enc'][1])) for a in vals],default=None)
                outs=sorted(set(a['o'] for a in vals))
                nok=sum(n[1]!='ok' for n in m['nodes'])
                row.append('%+.0e:%s%s%s'%(m['m'],'%.2g'%mx if mx is not None else '-', '/'+','.join(o[:4] for o in outs), '' if nok==0 else ' FAIL%d'%nok))
            print(test, d['wide_n'], w[1], p, encs[0], '\n     ', ' | '.join(row))
