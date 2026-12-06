import re,collections,sys,math
T='/root/.local/share/cad-work/boxfinish-m4/tr22/'
tag=sys.argv[1]; pops=sys.argv[2:]   # name=regex ...
def spans(s): return tuple((float(a),float(b)) for a,b in re.findall(r'=\[([^,]+),([^\]]+)\]',s))
D=('Positive','Negative','Zero')
L={}
def leaf(c):
    return L.setdefault(c,dict(sym=0,num=0,verdict='?',box=(),und=0,inv=0,aff_und=0,aff_inv=0,real=0,lost=0,nomem=0,seen=False,d=collections.Counter()))
for l in open(T+tag+'.tsv',errors='replace'):
    p=l.rstrip('\n').split('\t')
    if p[0]=='NOTE' and len(p)>5 and p[1]=='LEAF':
        x=leaf(p[2]); x['seen']=True; x['box']=spans(p[3]); x['verdict']=p[5]
        m=re.search(r'\tsym=(\d+)\tnum=(\d+)',l)
        if m: x['sym']+=int(m.group(1)); x['num']+=int(m.group(2))
    elif p[0]=='ASK3' and len(p)>21:
        x=leaf(p[1]); x['und']+=1; x['aff_und']+=p[21] in D
        try:
            ms=[float(v) for v in p[15].split(',')]; fin=[v for v in ms if v==v]; z=float(p[5])
        except ValueError: fin=[]; z=0
        if not fin: x['nomem']+=1
        elif any(v>z for v in fin) and any(v<-z for v in fin): x['real']+=1
        else: x['lost']+=1
    elif p[0]=='INV4' and len(p)>4:
        x=leaf(p[1]); x['inv']+=1; x['aff_inv']+=p[4] in D
    elif p[0]=='DEF4' and len(p)>4:
        try: fl=int(p[4])
        except ValueError: continue
        leaf(p[1])['d'][(fl, p[3] in D)]+=1
drive=lambda c:c.rsplit('|',1)[0]
roots={}
for c,x in L.items():
    if not x['seen'] or not x['box']: continue
    w=max(h-l for l,h in x['box']); d=drive(c)
    if w>roots.get(d,(0,))[0]: roots[d]=(w,x['box'])
def bucket(c):
    x=L[c]; r=roots.get(drive(c))
    if not r or not x['box']: return -1
    q=max(((h-l)/(rh-rl) if rh>rl else 0) for (l,h),(rl,rh) in zip(x['box'],r[1]))
    return round(-math.log2(q)) if q>0 else -1
def show(name,cs):
    t=collections.Counter(); dd=collections.Counter()
    for c in cs:
        x=L[c]
        for k in ('sym','num','und','inv','aff_und','aff_inv','real','lost','nomem'): t[k]+=x[k]
        dd.update(x['d'])
    tot=t['sym']+t['num']; plain=t['num']-t['und']-t['inv']
    if tot==0: print('%-28s leaves %d: no reads'%(name,len(cs))); return dd
    print('%-28s leaves %6d reads %10d | value alone %10d %5.1f%% | tier zero %10d %5.1f%% | undecided %7d %.2f%% (affine %d; crossing %d, one sign %d, no member %d) | invalid %7d %.2f%% (affine %d)'%(name,len(cs),tot,plain,100*plain/tot,t['sym'],100*t['sym']/tot,t['und'],100*t['und']/tot,t['aff_und'],t['real'],t['lost'],t['nomem'],t['inv'],100*t['inv']/tot,t['aff_inv']))
    return dd
FL={1:'hull',2:'select',4:'kink',8:'free',16:'opaque'}
def fl(n): return '+'.join(v for k,v in FL.items() if n&k) or 'plain'
def showd(dd):
    n=sum(dd.values())
    if not n: return
    dec=sum(v for (f,d),v in dd.items() if d)
    print('    sample of value-decided reads: %d; expression alone decides %d (%.1f%%), does not %d'%(n,dec,100*dec/n,n-dec))
    by=collections.Counter()
    for (f,d),v in dd.items(): by[(fl(f),d)]+=v
    for (f,d),v in sorted(by.items(),key=lambda kv:-kv[1]): print('      %-24s %s %8d %5.1f%%'%(f,'decides' if d else 'NOT    ',v,100*v/n))
allc=[c for c,x in L.items() if x['seen']]
for spec in pops or ['all=.']:
    name,rx=spec.split('=',1); rx=re.compile(rx)
    cs=[c for c in allc if rx.search(c)]
    lv=[c for c in cs if re.search(r'\|l\d+$',c)]; zs=[c for c in cs if c.endswith('|z')]
    print('==',name,'drives',len({drive(c) for c in lv}))
    showd(show('all leaves',lv))
    showd(show('certified leaves',[c for c in lv if L[c]['verdict']=='CERTIFIED']))
    show('leaves not certified',[c for c in lv if L[c]['verdict']!='CERTIFIED'])
    by=collections.defaultdict(list)
    for c in lv:
        b=bucket(c); by[b if b<8 else (8 if b<13 else (13 if b<19 else 19))].append(c)
    for k in sorted(by): show('halvings %d'%k,by[k])
    show('zero width',zs)
    print('    zero-width verdicts',collections.Counter(L[c]['verdict'] for c in zs),[c for c in zs if L[c]['verdict']!='CERTIFIED'][:4]); print('    leaf verdicts',collections.Counter(L[c]['verdict'] for c in lv))
    rt=[c for c in lv if bucket(c)==0]
    show('root leaves (for zero cmp)',rt)
