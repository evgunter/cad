# For every body the head builds: how far the emitted fillet arc stands from the asked loop (the exact fillet circle and the two carriers).
import sys, json, struct, math, collections
eps=float(sys.argv[1]); stem=sys.argv[2]; which=sys.argv[3]
f=lambda s: struct.unpack('>d', bytes.fromhex(s))[0]
J=[json.loads(l) for l in open(stem+'.jsonl')]; Bd=open(stem+'.bodies').read().split('\n'); X=open(stem+'.'+which).read().split('\n')
worst=collections.defaultdict(lambda:(0,None)); cnt=collections.Counter()
for i,j in enumerate(J):
    l=X[i]
    if not l.startswith('OK'): continue
    d,o=j['d'],j['o']
    if not o.get('centre'): continue
    t=Bd[i].split(); cur=[]
    if t[0]=='AA': cur=[('C',(f(t[1]),f(t[2])),(f(t[4]),f(t[5]))),('C',(f(t[7]),f(t[8])),(f(t[10]),f(t[11])))]
    elif t[0]=='LA': cur=[('L',(f(t[1]),f(t[2])),(f(t[3]),f(t[4]))),('C',(f(t[6]),f(t[7])),(f(t[9]),f(t[10])))]
    else: cur=[('C',(f(t[1]),f(t[2])),(f(t[4]),f(t[5]))),('L',(f(t[9]),f(t[10])),(f(t[7]),f(t[8])))]
    P=o['centre']; r=d['r']
    def dist(Xp):
        ds=[abs(math.dist(Xp,P)-r)]
        for k,a,b in cur:
            if k=='C': ds.append(abs(math.dist(Xp,a)-math.dist(a,b)))
            else:
                n=math.hypot(*b); ds.append(abs((Xp[0]-a[0])*(-b[1]/n)+(Xp[1]-a[1])*(b[0]/n)))
        return min(ds)
    tt=l.split(); n=int(tt[1]); vs=[(f(tt[2+2*k]),f(tt[3+2*k])) for k in range(n)]
    sg=l.split('|')[1].split(); q=0; si=0
    while q<len(sg):
        if sg[q]=='L': q+=1; si+=1; continue
        c=(f(sg[q+1]),f(sg[q+2])); rad=f(sg[q+3]); q+=4
        if rad==r:
            a,b=vs[si],vs[(si+1)%n]
            if math.dist(c,P) > 0.25*r: cnt['fillet of another corner or centre (skipped)']+=1; si+=1; continue
            a0=math.atan2(a[1]-c[1],a[0]-c[0]); a1=math.atan2(b[1]-c[1],b[0]-c[0]); da=(a1-a0+math.pi)%(2*math.pi)-math.pi
            dev=max(dist((c[0]+rad*math.cos(a0+da*k/32),c[1]+rad*math.sin(a0+da*k/32))) for k in range(33))/eps
            moved=math.dist(c,P)/eps
            key='landed (fewer vertices)' if n<4 else 'run kept'
            cnt[key]+=1
            if dev>worst[key][0]: worst[key]=(dev,(i,'centre %.3g eps from the exact one'%moved))
        si+=1
print(stem,which,'eps',eps,dict(cnt)); 
for k,v in worst.items(): print('    worst emitted-arc distance from the asked loop, %s: %.3g eps  body %s'%(k,v[0],v[1]))
