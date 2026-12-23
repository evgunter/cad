# asksum.py <tag>: what the at-rest question is asked, per sampled test and per stratum
import csv,json,sys,collections,statistics as st
S='/tmp/claude-0/s/804891962778/scratchpad/'; tag=sys.argv[1]
smp={r['test']:r for r in csv.DictReader(open('/home/user/cad/probes/landing-census/time-sample.tsv'),delimiter='\t',quoting=csv.QUOTE_NONE)}
cpu={}
for l in open(S+f'count-{tag}.jsonl'):
    t,s,q=json.loads(l); cpu[t]=(s,q)
A=collections.defaultdict(list)
for l in open(S+f'asks-{tag}.tsv',errors='replace'):
    p=l.rstrip('\n').split('\t')
    if len(p)<17: continue
    A[p[0]].append(dict(scalar=p[1],body=p[2],ops=[x for x in p[3].split(',') if x],kind=p[4],n=int(p[5]),pairs=int(p[6]),asked=int(p[7]),again=int(p[8]),s=float(p[9]),ok=p[10]=='true',cand=int(p[11]),splits=int(p[12]),disch=int(p[13]),stack=p[16]))
rows=[]
for t,(s,q) in cpu.items():
    if t not in smp or not q: continue
    a=A[t.split(' ',1)[1]]; used={o for x in a for o in x['ops']}; seen=set(); rep=reps=0.0; nr=0
    for x in a:
        if x['body'] in seen: nr+=1; reps+=x['s']
        seen.add(x['body'])
    tot=sum(x['s'] for x in a); inter=[x for x in a if x['body'] in used]
    again=sum(x['again'] for x in a); asked=sum(x['asked'] for x in a)
    apart=sum(x['s']*x['again']/x['asked'] for x in a if x['asked'])
    rows.append(dict(test=t,stratum=smp[t]['stratum'],cpu=q[0],asks=len(a),ask_s=tot,mean=tot/len(a) if a else 0,mx=max((x['s'] for x in a),default=0),inter=len(inter),inter_s=sum(x['s'] for x in inter),rep=nr,rep_s=reps,pairs=sum(x['pairs'] for x in a),asked=asked,again=again,again_s=apart,splits=sum(x['splits'] for x in a),refused=sum(not x['ok'] for x in a)))
H=list(rows[0]); 
with open(S+f'asksum-{tag}.tsv','w') as f:
    f.write('\t'.join(H)+'\n'); [f.write('\t'.join(f'{r[h]:.3f}' if isinstance(r[h],float) else str(r[h]) for h in H)+'\n') for r in rows]
if __name__=='__main__':
    print(f'{len(rows)} tests')
    G=['ten slowest','over 10x','5-10x','2-5x','to 2x']
    for g in G+['all']:
        R=[r for r in rows if g in('all',r['stratum'])]
        if not R: continue
        z=lambda k:sum(r[k] for r in R)
        print(f"{g}: {len(R)} tests, cpu {z('cpu'):.0f} s, question {z('ask_s'):.0f} s ({z('ask_s')/z('cpu'):.0%}); asks {z('asks')} (median {st.median(r['asks'] for r in R)}), {z('ask_s')/max(1,z('asks')):.3f} s each; slowest ask holds {sum(r['mx'] for r in R)/z('ask_s'):.0%}; intermediate {z('inter')} asks {z('inter_s')/z('ask_s'):.0%} of s; repeat body {z('rep')} asks {z('rep_s')/z('ask_s'):.0%} of s; pairs {z('pairs')} asked {z('asked')} carried {1-z('asked')/z('pairs'):.0%} again {z('again')} ({z('again')/max(1,z('asked')):.0%}, ~{z('again_s')/z('ask_s'):.0%} of s); splits {z('splits')}; refused {z('refused')}")
    for r in sorted(rows,key=lambda r:-r['cpu'])[:12]: print(f"{r['cpu']:.1f}s asks {r['asks']} q {r['ask_s']:.1f} max {r['mx']:.1f} inter {r['inter']}/{r['inter_s']:.1f} rep {r['rep']}/{r['rep_s']:.1f} pairs {r['asked']}/{r['pairs']} again {r['again']}/{r['again_s']:.1f} splits {r['splits']} {r['test'].split('::')[-1][:50]}")
