import json,csv
S='/tmp/claude-0/s/804891962778/scratchpad/'
smp={r['test']:r for r in csv.DictReader(open('/home/user/cad/probes/landing-census/time-sample.tsv'),delimiter='\t',quoting=csv.QUOTE_NONE)}
Q={}
for f in('alt.jsonl','alt2.jsonl'):
    for l in open(S+f): t,q=json.loads(l); Q[t]=(sum(q['gate'])/len(q['gate']),sum(q['m2'])/len(q['m2']))
N={'ten slowest':10,'over 10x':26,'5-10x':60,'2-5x':155,'to 2x':261}; b=a=0; under=0
print(len(Q),'tests')
with open('/home/user/cad/probes/landing-census/merged-gate-times.tsv','w') as o:
    o.write('test\tstratum\tgate 300744510a CPU s\tmerged gate b000da9d4a CPU s\tratio\n')
    for t,(g,m) in sorted(Q.items(),key=lambda x:-x[1][0]): o.write(f"{t}\t{smp[t]['stratum']}\t{g:.2f}\t{m:.2f}\t{m/g:.2f}\n")
for s,n in N.items():
    T=[t for t in Q if smp[t]['stratum']==s]; g=sum(Q[t][0] for t in T); m=sum(Q[t][1] for t in T); r=sorted(Q[t][1]/Q[t][0] for t in T); u=sum(Q[t][1]<float(smp[t]['bar s']) for t in T); u0=sum(Q[t][0]<float(smp[t]['bar s']) for t in T)
    b+=g*n/len(T); a+=m*n/len(T); under+=u*n/len(T); print(f"{s}: {len(T)} {g:.0f} -> {m:.0f} s ratio {m/g:.2f} median {r[len(r)//2]:.2f} range {r[0]:.2f}-{r[-1]:.2f} under bar {u} (before {u0})")
print(f"weighted to 512: {b:.0f} -> {a:.0f} s, ratio {a/b:.2f}; under the bar ~{under:.0f} of 512")
