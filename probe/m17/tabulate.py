import sys,collections,re,statistics
def norm(c): return re.sub(r'@\d+','',c)
def kind(c):
    if c in('Positive','Negative'): return 'sign'
    if c=='Zero': return 'zero-in-band'
    if c in('sliver','straddles','EMPTY'): return c
    return 'declines'
def msign(v,bz,be):
    if v!=v: return 'NA'
    if v>=be: return 'Positive'
    if v<=-be: return 'Negative'
    if abs(v)<=bz: return 'Zero'
    return 'InBand'
def load(files,ctxre=None):
    rows=[];inv=[];leaves=[];notes=[]
    for f in files:
        for l in open(f,errors='replace'):
            p=l.rstrip('\n').split('\t')
            if p[0]=='NOTE' and len(p)>2 and p[1]=='LEAF': leaves.append(dict(ctx=p[2],box=p[3],ms=float(p[4]),verdict=p[5],first=p[6] if len(p)>6 else '')); continue
            if p[0]=='NOTE': notes.append(p); continue
            if ctxre and len(p)>1 and not re.search(ctxre,p[1]): continue
            if p[0]=='INVALID': inv.append((p[1],p[2],p[4] if len(p)>4 else '',len(rows)+len(inv))); continue
            if p[0]!='ASK3' or len(p)<20: continue
            ms=[float(x) for x in p[15].split(',')]
            rows.append(dict(ctx=p[1],pred=p[2],vlo=float(p[3]),vhi=float(p[4]),bz=float(p[5]),be=float(p[6]),flags=int(p[7]),cls=p[8],rlo=p[9],rhi=p[10],clo=float(p[11]),chi=float(p[12]),radius=float(p[13]),grads=p[14],m=ms,bis=p[16],form=p[17],hw=p[18],ns=int(p[19]),node=p[20] if len(p)>20 else '',seq=len(rows)+len(inv)))
    return rows,inv,leaves,notes
def tightG(r):
    if not r['grads'] or r['radius']!=r['radius']: return False
    for g in r['grads'].split(','):
        lo,hi=map(float,g.split(':'))
        if hi-lo>0.05*max(abs(lo),abs(hi),1e-300): return False
    return (r['chi']-r['clo'])<=0.05*max(r['radius'],1e-300)
def agree(r):
    if tightG(r) and r['clo']-r['radius']<r['be'] and r['chi']+r['radius']>-r['be'] and not (abs(r['clo'])+r['radius']<=r['bz']): return 'corners-cross'
    s=set(msign(v,r['bz'],r['be']) for v in r['m'])
    if 'NA' in s: return 'members-NA'
    return 'members-agree:'+s.pop() if len(s)==1 else 'members-differ'
def table(rows,inv,title):
    print('==',title,': undecided asks reaching the tier',len(rows),'| INVALID margins (never reach it)',len(inv),dict(collections.Counter(x[1] for x in inv).most_common(6)))
    if not rows: return
    free=[r for r in rows if r['flags']&8]; hull=[r for r in rows if r['flags']&1 and not r['flags']&8]; sel=[r for r in rows if r['flags']&2]
    print('   Free in the graph: %d (counted out below); hull-carrying: %d; opaque/unknown node: %d; read through a straddling Select: %d'%(len(free),len(hull),sum(1 for r in rows if r['flags']&16 and not r['flags']&8),len(sel)))
    den=[r for r in rows if not r['flags']&8]
    for name,g in (('all without Free',den),('  of which hull-carrying',hull),('Free in graph',free)):
        if not g: continue
        k=collections.Counter(kind(r['cls']) for r in g)
        why=collections.Counter(norm(r['cls']) for r in g if kind(r['cls'])=='declines')
        b=collections.Counter(('decides' if r['bis'].startswith('both') else 'halves-differ' if r['bis'].startswith('halves-differ') else 'no') for r in g if kind(r['cls']) in('straddles','sliver'))
        print('  centred, %-24s n=%6d sign %6d zero %5d sliver %4d straddles %6d declines %6d EMPTY %d | %.1f us/ask'%(name,len(g),k['sign'],k['zero-in-band'],k['sliver'],k['straddles'],k['declines'],k['EMPTY'],sum(r['ns'] for r in g)/len(g)/1e3))
        print('        declines:',dict(why.most_common(8)),'| one bisection of the reading on the straddles:',dict(b))
    for r in rows:
        if r['cls']=='EMPTY': print('   EMPTY',r['ctx'],r['pred'],(r['vlo'],r['vhi']),(r['rlo'],r['rhi']))
    print('  by predicate (without Free): n | sign zero straddles declines | bisect-decides | straddles: corners-cross/members agree/differ/NA | medians: value width, m(c) width, radius, member range')
    bp=collections.defaultdict(list)
    for r in den: bp[r['pred']].append(r)
    for pred,g in sorted(bp.items(),key=lambda kv:-len(kv[1]))[:12]:
        k=collections.Counter(kind(r['cls']) for r in g)
        st=[r for r in g if kind(r['cls']) in('straddles','sliver')]
        ag=collections.Counter(agree(r).split(':')[0] for r in st)
        why=collections.Counter(norm(r['cls']) for r in g if kind(r['cls'])=='declines')
        def med(xs):
            xs=[x for x in xs if x==x]
            return statistics.median(xs) if xs else float('nan')
        fin=[r for r in g if r['radius']==r['radius']]
        print('     %-30s %6d | %5d %4d %6d %6d | %5d | %d/%d/%d/%d | %.2e %.2e %.2e %.2e | %s'%(pred,len(g),k['sign'],k['zero-in-band'],k['straddles']+k['sliver'],k['declines'],sum(1 for r in st if r['bis'].startswith('both')),ag['corners-cross'],ag['members-agree'],ag['members-differ'],ag['members-NA'],med([r['vhi']-r['vlo'] for r in g]),med([r['chi']-r['clo'] for r in fin]),med([r['radius'] for r in fin]),med([max(r['m'])-min(r['m']) for r in g]),dict(why.most_common(3))))
    # soundness
    n=bad=na=0; diffs=collections.Counter(); ex={}
    for r in rows:
        if r['cls'] not in('Positive','Negative','Zero'): continue
        ms=[msign(v,r['bz'],r['be']) for v in r['m']]
        if 'NA' in ms: na+=1; continue
        n+=1
        if any(m!=r['cls'] for m in ms): bad+=1; diffs[r['pred']]+=1; ex.setdefault(r['pred'],(r['ctx'],r['cls'],r['rlo'],r['rhi'],r['m']))
    print('  soundness: centred decides %d asks with 5 members each; differing %d; members not evaluable %d'%(n,bad,na),dict(diffs))
    for k,v in ex.items(): print('     DIFF',k,v)
    # form vs centred
    fr=[r for r in rows if r['form'] not in('-','')]
    if fr:
        c=collections.Counter((kind(r['form']) if r['form'] not in('Positive','Negative','Zero') else r['form'], r['cls'] if r['cls'] in('Positive','Negative','Zero','straddles','sliver','EMPTY') else 'declines') for r in fr)
        print('  form (step 47) vs centred, ask by ask:')
        for (a,b),v in sorted(c.items(),key=lambda kv:-kv[1]): print('     form %-10s centred %-10s %5d'%(a,b,v))
        z=collections.Counter((r['pred'],r['cls'] if r['cls'] in('Positive','Negative','Zero','straddles') else 'declines') for r in fr if r['form']=='Zero')
        print('     form-Zero asks by predicate -> centred:',dict(z))
def box(s):
    d={}
    for m in re.finditer(r'(\S+)=\[([^,]+),([^\]]+)\]',s): d[m.group(1)]=(float(m.group(2)),float(m.group(3)))
    return d
def inside(a,b):  # a strictly inside b
    return a!=b and all(k in b and b[k][0]<=a[k][0] and a[k][1]<=b[k][1] for k in a)
def leaves_table(rows,inv,leaves):
    if not leaves: return
    bx=[box(l['box']) for l in leaves]
    term=[l for i,l in enumerate(leaves) if not any(inside(bx[j],bx[i]) for j in range(len(leaves)))]
    v=collections.Counter(l['verdict'].split()[0] for l in leaves); vt=collections.Counter(l['verdict'].split()[0] for l in term)
    print('  LEAVES: %d, verdicts %s; terminal %d: %s; leaf time %.0f s'%(len(leaves),dict(v),len(term),dict(vt),sum(l['ms'] for l in leaves)/1e3))
    byctx=collections.defaultdict(list)
    for r in rows: byctx[r['ctx']].append(('ask',r['seq'],r['node'],r))
    for c,pd,nd,seq in inv: byctx[c].append(('inv',seq,nd,pd))
    reasons=collections.Counter(); ex={}
    for l in term:
        if l['verdict'].startswith('CERTIFIED'): continue
        m=re.search(r'deciding=(\S+)',l['first'])
        node=m.group(1) if m else None
        ev=[e for e in byctx[l['ctx']] if e[2]==node and (e[0]=='inv' or e[3]['cls'] not in('Positive','Negative','Zero'))]
        if not node: why='no deciding node named | -'
        elif not ev: why='the deciding node holds no undecided margin (a refusal that is not a margin) | -'
        else:
            e=max(ev,key=lambda e:e[1])
            if e[0]=='inv': why='an invalid margin (never reaches the tier) | '+e[3]
            else:
                r=e[3]
                if r['flags']&8: why='a value with no expression (Free)'
                elif kind(r['cls'])=='declines':
                    why='centred declines: '+norm(r['cls']).split(':',1)[1]
                else:
                    a=agree(r).split(':')[0]
                    why={'corners-cross':'the range crosses the band at the box corners (derivative tight): a real flip','members-agree':'still straddles, members agree','members-differ':'members disagree (a real flip in the leaf)','members-NA':'still straddles, members not evaluable'+(' (hull)' if r['flags']&1 else '')}[a]
                why=why+' | '+r['pred']
        reasons[why]+=1; ex.setdefault(why,l['box'][:90])
    print('  refused (terminal BISECT) leaves by their first failed node: %d'%sum(reasons.values()))
    agg=collections.Counter()
    for k,n in reasons.items(): agg[k.split(' | ')[0]]+=n
    for k,n in agg.most_common(): print('     %4d  %s'%(n,k))
    print('   by reason and predicate:')
    for k,n in reasons.most_common(20): print('     %4d  %s'%(n,k))
if __name__=='__main__':
    rows,inv,leaves,notes=load(sys.argv[2:], None if sys.argv[1]=='-' else sys.argv[1])
    table(rows,inv,sys.argv[1]); leaves_table(rows,inv,leaves)
    for n in notes[:3]: print('  NOTE','\t'.join(n[1:])[:160])
