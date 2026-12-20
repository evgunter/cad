import json,glob,sys,collections
for f in sorted(glob.glob('out2/*.jsonl')):
    for l in open(f):
        d=json.loads(l)
        if d['k']=='proc':
            print('=== ',[a for a in d['args'] if '::' in a]); continue
        stops=[w for w,f6 in zip(d['wide'],d['f64']) if w[2]=='failed' and f6[2]=='ok']
        if not stops: continue
        print('-- build wide_n',d['wide_n'])
        for s in stops: print('   STOP',s[1],'|',(s[3] or '')[:120],'...| esc1',(s[4] or '')[-150:])
        wid=[u for u in d['wide_undecided'] if u['o']=='Indeterminate' and u['p'] in d['members'][0]['preds']]
        print('   wide indeterminate on stop preds: n=%d max hi=%s'%(len(wid), max([u['enc'][1] for u in wid],default=None)))
        for m in d['members']:
            c=collections.Counter(); mx=collections.defaultdict(float); mn=collections.defaultdict(lambda:9)
            for a in m['small']:
                lo,hi=a['enc']; v=max(abs(lo),abs(hi)); key=(a['p'],a['o'])
                c[key]+=1; mx[key]=max(mx[key],v)
                if v>0: mn[key]=min(mn[key],v)
            print('   M %+.1e notok=%d '%(m['m'],sum(n[1]!='ok' for n in m['nodes'])) + '; '.join('%s %s x%d max %.3g minnz %.3g'%(k[0],k[1],c[k],mx[k],mn[k]) for k in sorted(c)))
