import sys,re,collections,difflib
T='/root/.local/share/cad-work/boxfinish-m4/tr21/'
tag=sys.argv[1]; want=sys.argv[2] if len(sys.argv)>2 else 'CERTIFIED'; REF=sys.argv[3] if len(sys.argv)>3 else 'z'
calls=collections.defaultdict(list); leaf={}; parted=set(); ended=set()
for l in open(T+tag+'.m20',errors='replace'):
    p=l.rstrip('\n').split('\t')
    if p[0] in ('CALL','K') and len(p)>2 and p[1] in ended and not p[1].endswith('|w'): continue
    if p[0]=='NODES': ended.add(p[1]); continue
    if p[0]=='CALL' and len(p)>=8:
        calls[(p[1],p[2])].append(dict(row=p[3],site=p[4],V=p[5],E=p[6],tag=p[7],k=None))
    elif p[0]=='K' and len(p)>=4:
        c=calls.get((p[1],p[2]))
        if c: c[-1]['k']=p[3]
    elif p[0]=='NOTE' and p[1]=='LEAF': leaf[p[2]]=p[5]
    elif p[0]=='PARTED': parted.add(p[1])
def ident(c): return (c['row'],c['site'],c['tag'])
def pred(c): return (c['E'] or c['V']).split(':')[0].split(',')[0]
def wout(c):
    if c['E']: return 'witness undecided (in band) '+c['E'].split(':')[1][:40]
    s=[x.split(':')[1] for x in c['V'].split(',') if x]
    return 'witness '+('/'.join(s[-2:]) if s else 'no decision')
res=collections.Counter(); byface=collections.Counter(); ex={}; nodes=collections.Counter(); leaves=0; kcmp=collections.Counter(); more=collections.Counter()
bynode=collections.defaultdict(dict)
for (ctx,node),cs in calls.items(): bynode[ctx][node]=cs
for ctx,v in leaf.items():
    kind=ctx.rsplit('|',1)[-1]
    if not kind.startswith('l'): continue
    if want=='PARTED':
        if ctx not in parted: continue
    elif not v.startswith(want): continue
    leaves+=1
    wctx=ctx.rsplit('|',1)[0]+'|'+REF
    fctx=ctx.rsplit('|',1)[0]+'|w'
    for node,L in bynode.get(ctx,{}).items():
        if not any(c['E'] for c in L): continue
        W=bynode.get(wctx,{}).get(node,[])
        nodes['nodes with an undecided door']+=1
        a=[ident(c) for c in W]; b=[ident(c) for c in L]
        m={}
        if a==b: m={j:j for j in range(len(b))}; nodes['same call sequence as the witness']+=1
        else:
            nodes['call sequence differs from the witness (%s)'%('leaf longer' if len(b)>len(a) else 'leaf shorter' if len(b)<len(a) else 'same length')]+=1
            for blk in difflib.SequenceMatcher(None,a,b,autojunk=False).get_matching_blocks():
                for d in range(blk.size): m[blk.b+d]=blk.a+d
        for r in ('F23','F31'):
            nl=sum(1 for c in L if c['row']==r); nw=sum(1 for c in W if c['row']==r)
            if any(c['E'] and c['row']==r for c in L): more[(r,'leaf makes more calls' if nl>nw else 'fewer' if nl<nw else 'as many calls')]+=1
        F=bynode.get(fctx,{}).get(node,[])
        for c in L:
            if not c['E']: continue
            if c['row']=='F23':
                outs=sorted({wout(w) for w in F if w['row']=='F23' and w['tag']==c['tag']})
                byface[('F23',pred(c),' or '.join(outs) if outs else 'the f64 witness makes no winding call at that face on this node')]+=1
            else:
                n=sum(1 for w in F if w['site']==c['site'])
                byface[(c['row'],pred(c),'the f64 witness makes %s call from this site on this node'%('no' if n==0 else 'some'))]+=1
        for j,c in enumerate(L):
            if not c['E']: continue
            key=(c['row'],pred(c))
            if j in m:
                w=W[m[j]]; o=wout(w)
                if c['k'] is not None: o+=' | copy k: '+('same as the witness' if c['k']==w['k'] else 'differs')
                if o.startswith('witness undecided'): o='witness undecided (in band)'; ex.setdefault(key,w['E'][:90])
            else: o='no matching call at the witness'
            res[key+(o,)]+=1
print(tag,want,'leaves',leaves,'aligned against',REF,dict(nodes))
print(' calls on nodes with an undecided door of the row:',dict(more))
for k,n in sorted(res.items(),key=lambda kv:(kv[0][0],kv[0][1],-kv[1])): print('  %-4s %-28s %7d  %s'%(k[0],k[1],n,k[2]))
print(' witness in-band examples',ex)
print(' against the f64 witness, by face (F23) or by site (F31):')
for k,n in sorted(byface.items(),key=lambda kv:(kv[0][0],kv[0][1],-kv[1])): print('  %-4s %-28s %7d  %s'%(k[0],k[1],n,k[2]))
