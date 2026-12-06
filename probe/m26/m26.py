import re,collections,sys,math
T='/root/.local/share/cad-work/boxfinish-m4/tr22/'
def spans(s): return tuple((float(a),float(b)) for a,b in re.findall(r'=\[([^,]+),([^\]]+)\]',s))
# per-leaf sym/num/verdict from the trace
leafs={}
for l in open(T+'tour-obs.sum'):
    if not l.startswith('[bf-leaf] box'): continue
    m=re.search(r'sym=(\d+) num=(\d+) verdict=(\S+)',l); leafs[spans(l)]=dict(sym=int(m.group(1)),num=int(m.group(2)),verdict=m.group(3),und=0,inv=0,aff_und=0,aff_inv=0,real=0,lost=0,nomem=0)
root=max(leafs,key=lambda b:max(h-l for l,h in b))
def ctxmap(f):
    d={}
    for l in open(T+f,errors='replace'):
        if l.startswith('NOTE\tLEAF\t'):
            p=l.split('\t'); d[p[2]]=spans(p[3])
    return d
D=('Positive','Negative','Zero')
cm=ctxmap('tour-obs.tsv'); miss=0
for l in open(T+'tour-obs.tsv',errors='replace'):
    if not l.startswith('ASK3\t'): continue
    p=l.rstrip('\n').split('\t'); b=cm.get(p[1])
    if b not in leafs: miss+=1; continue
    L=leafs[b]; L['und']+=1; L['aff_und']+=p[21] in D
    ms=[float(x) for x in p[15].split(',')]; fin=[x for x in ms if x==x]; z=float(p[5])
    if not fin: L['nomem']+=1
    elif any(x>z for x in fin) and any(x<-z for x in fin): L['real']+=1
    else: L['lost']+=1
cm=ctxmap('b-tour.tsv')
for l in open(T+'b-tour.tsv',errors='replace'):
    if not l.startswith('INV4\t'): continue
    p=l.rstrip('\n').split('\t'); b=cm.get(p[1])
    if b not in leafs: miss+=1; continue
    leafs[b]['inv']+=1; leafs[b]['aff_inv']+=p[4] in D
def bucket(b):
    r=max((h-l)/(rh-rl) for (l,h),(rl,rh) in zip(b,root)); return round(-math.log2(r))
def show(name,ls):
    t=collections.Counter()
    for L in ls:
        for k in ('sym','num','und','inv','aff_und','aff_inv','real','lost','nomem'): t[k]+=L[k]
    tot=t['sym']+t['num']; plain=t['num']-t['und']-t['inv']
    if tot==0: return
    print('%-26s leaves %5d reads %9d | interval alone %9d %5.1f%% | tier zero %9d %5.1f%% | undecided %6d %.2f%% (affine decides %6d; real crossing %d, one sign %d, no member %d) | invalid %6d %.2f%% (affine decides %6d)'%(name,len(ls),tot,plain,100*plain/tot,t['sym'],100*t['sym']/tot,t['und'],100*t['und']/tot,t['aff_und'],t['real'],t['lost'],t['nomem'],t['inv'],100*t['inv']/tot,t['aff_inv']))
print('unmatched ask lines',miss)
show('all leaves',list(leafs.values()))
show('certified leaves',[L for L in leafs.values() if L['verdict']=='CERTIFIED'])
show('leaves that split',[L for L in leafs.values() if L['verdict']!='CERTIFIED'])
by=collections.defaultdict(list)
for b,L in leafs.items(): by[bucket(b)].append(L)
for k in sorted(by): show('halvings %d (width 1/%d)'%(k,2**k),by[k])
