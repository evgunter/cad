import collections,math,re,statistics,sys
tori={'t1':(1,0.25),'t4':(4,1),'thin':(100,0.01),'t20':(80,20),'t300':(600,300),'fat':(1,0.9),'closed100':(100,99.9),'closed300':(300,299.99),'thin300':(400,0.5)}
def scale(lab):
    p=lab.split(); s,k=p[1],p[2]
    if s in tori:
        R,r=tori[s]; return r if k.startswith('wind') else R
    r=float(''.join(ch for ch in s if ch.isdigit() or ch=='.'))
    if s.startswith('sphere'): return 0.8*r
    return r/math.cos(0.3) if 'ellipse' in k else r
truth={}
for l in open('v2_truth.tsv'):
    p=l.rstrip('\n').split('\t'); truth[p[0]]=eval(p[4])
def load(f):
    d={}
    for l in open(f):
        e,lab,v,us=l.rstrip('\n').split('\t'); d[(e,lab)]=(v,float(us))
    return d
ok=lambda v:v.startswith('ok')
def placed(k,v):
    ts=[float(t) for t in v.split(':')[3].split(',') if t]
    if len(ts)!=len(truth[k[1]]): return 'COUNT'
    worst=max([min(abs(((t-r+math.pi)%(2*math.pi))-math.pi) for r in truth[k[1]])*scale(k[1]) for t in ts],default=0)
    e=float(k[0])
    return 'ok' if worst<=e else ('>eps' if worst<=10*e else 'WRONG>Keps')
base=load('v2_base.tsv'); head=load('v2_head.tsv')
lost81=[k for k in base if ok(base[k][0]) and not ok(head[k][0]) and 'vconst' not in k[1]]
gain55=[k for k in base if not ok(base[k][0]) and ok(head[k][0]) and 'vconst' not in k[1]]
print('lost(head)',len(lost81),'gained(head)',len(gain55))
for mode in sys.argv[1:]:
    d=load(f'v2_{mode}.tsv'); c=collections.Counter(); pc=collections.Counter(); wrong=[]
    for k in base:
        vb,vm=base[k][0],d[k][0]
        if ok(vm):
            pl=placed(k,vm); pc[pl]+=1
            if pl!='ok': wrong.append((k,vm[:70],truth[k[1]]))
        if ok(vb) and ok(vm) and vb.split(':')[2]!=vm.split(':')[2]: c['decided->different count']+=1
        elif ok(vb) and not ok(vm): c['ans->ref']+=1
        elif not ok(vb) and ok(vm): c['ref->ans']+=1
    print(f'== {mode}: vs base', dict(c), 'answers placed', dict(pc))
    for x in wrong[:4]: print('   wrong', x)
    print('   on head-lost:', dict(collections.Counter('ans' if ok(d[k][0]) else 'ref' for k in lost81)), ' on head-gained:', dict(collections.Counter('kept' if ok(d[k][0]) else 'lost' for k in gain55)))
    # head answers that mode loses
    hl=[k for k in base if ok(head[k][0]) and not ok(d[k][0])]
    print('   head answers this mode refuses:', len(hl), collections.Counter(re.sub(r'\d$','',k[1].split()[2]) for k in hl).most_common(6), hl[:3])
    vil=[k for k in base if 'villarceau' in k[1]]
    vc=collections.Counter()
    for k in vil:
        v=d[k][0]; gap = k[0]=='1e-8' and abs(float(k[1].split()[-1]))<=1e-7
        vc[('gap' if gap else 'out')+':'+('ans' if ok(v) else re.sub(r'Indeterminate.*|\{row.*','',v.split(':',2)[2])[:40])]+=1
    print('   villarceau', dict(vc))
    vcon=[(k,d[k][0][:30]) for k in base if 'vconst' in k[1]]
    print('   vconst', collections.Counter(v.split(':')[0]+':'+v.split(':')[1] if v.startswith('ok') else v[:60] for k,v in vcon))
    grp=collections.defaultdict(list)
    for k in base: grp[re.sub(r'\d$','',k[1].split()[2])].append(d[k][1])
    print('   cost median/max us', {g:(statistics.median(x),max(x)) for g,x in sorted(grp.items())}, 'total s %.3f'%(sum(v[1] for v in d.values())/1e6))
