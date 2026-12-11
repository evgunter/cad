import collections,math,re,sys,statistics
tori={'t1':(1,0.25),'t4':(4,1),'thin':(100,0.01),'t20':(80,20),'t300':(600,300),'fat':(1,0.9),'closed100':(100,99.9),'closed300':(300,299.99),'thin300':(400,0.5),'closed495':(495,494.99),'closed10':(10,9.9999)}
def scale(lab):
    p=lab.split(); s,k=p[1],p[2]
    if s in tori:
        R,r=tori[s]; return r if k.startswith('wind') else R
    r=float(''.join(ch for ch in s if ch.isdigit() or ch=='.'))
    if s.startswith('sphere'): return 0.8*r
    return r/math.cos(0.3) if 'ellipse' in k else r
V=sys.argv[1]
truth={l.split('\t')[0]:eval(l.rstrip('\n').split('\t')[4]) for l in open('../v3_truth.tsv' if V=='3' else '../v2_truth.tsv')}
def load(f):
    d={}
    for l in open(f):
        e,lab,v,us=l.rstrip('\n').split('\t'); d[(e,lab)]=(v,float(us))
    return d
ok=lambda v:v.startswith('ok')
def off(k,v):
    ts=[float(t) for t in v.split(':')[3].split(',') if t]
    return [min((abs(((t-r+math.pi)%(2*math.pi))-math.pi) for r in truth[k[1]]),default=9)*scale(k[1]) for t in ts]
def placed(k,v):
    o=off(k,v); e=float(k[0])
    if len(o)!=len(truth[k[1]]): return 'COUNT'
    w=max(o,default=0); return 'ok' if w<=e else ('eps' if w<=10*e else 'Keps')
base=load(f'v{V}_base.tsv')
sets={}
if V=='2':
    fb=load('v2_fallback.tsv'); nc=load('../v2_r2nocharge.tsv')
    sets['277']=[k for k in base if ok(fb[k][0]) and placed(k,fb[k][0])=='Keps']
    sets['180']=[k for k in base if ok(nc[k][0]) and placed(k,nc[k][0])=='Keps']
    pz=load('../v2_r2pose.tsv')
    sets['127']=[k for k in base if ok(base[k][0]) and not ok(pz[k][0])]
    sets['six']=[k for k in base if 'near t300 wind1' in k[1] and k[0]=='1e-8']
why=lambda v: re.sub(r'Indeterminate.*|\{row|Method\{doorConicTorusfault|Method\{doorConicQuadricfault','',v.split(':',2)[2])[:30]
for mode in sys.argv[2:]:
    d=load(f'v{V}_{mode}.tsv')
    ans=sum(ok(v[0]) for v in d.values())
    pl=collections.Counter(placed(k,d[k][0]) for k in d if ok(d[k][0]))
    a2r=[k for k in base if ok(base[k][0]) and not ok(d[k][0])]
    r2a=[k for k in base if not ok(base[k][0]) and ok(d[k][0])]
    dd=[k for k in base if ok(base[k][0]) and ok(d[k][0]) and (base[k][0].split(':')[2]!=d[k][0].split(':')[2])]
    fam=collections.Counter((k[1].split()[1],k[1].split()[2].rstrip('0123'),k[0]) for k in a2r)
    print(f'== v{V} {mode}: answered {ans}; base ans->ref {len(a2r)}; base ref->ans {len(r2a)}; decided->different(count) {len(dd)}; placed {dict(pl)}; time {sum(v[1] for v in d.values())/1e6:.3f}s')
    print('   ans->ref by (shape,kind,eps):', ', '.join(f'{a}/{b}/{c}:{n}' for (a,b,c),n in sorted(fam.items())))
    print('   ans->ref by placement:', dict(collections.Counter(k[1].split()[0] for k in a2r)), ' why:', dict(collections.Counter(why(d[k][0]) for k in a2r)))
    for nm,ks in sets.items():
        print(f'   {nm}: ', dict(collections.Counter(('ans:'+placed(k,d[k][0])) if ok(d[k][0]) else 'ref' for k in ks)))
    left=collections.Counter(why(v[0]) for v in d.values() if not ok(v[0]))
    print('   refusals left:', dict(left.most_common(6)))
    if a2r: print('   body ans->ref:', a2r[0], d[a2r[0]][0][:60])
