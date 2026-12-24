import json,csv,collections
S='/tmp/claude-0/s/804891962778/scratchpad/'
C={}
for r in csv.DictReader((l for l in open('/home/user/cad/probes/landing-census/reds.tsv') if l[0]!='#'),delimiter='\t',quoting=csv.QUOTE_NONE):
    if r['test'] not in C or 'bctda'.index(r['class'])<'bctda'.index(C[r['test']]['class']): C[r['test']]=r
cause={}
R={json.loads(l)[0]:json.loads(l) for l in open(S+'rr.jsonl')}
bl=[t for t in open(S+'bl.txt').read().split('\n') if t]
for c in 'btdc':
    L=[t for t in bl if C.get(t,{}).get('class')==c]; print(c,len(L),'back',sum(t in R for t in L),dict(collections.Counter(R[t][1] for t in L if t in R)))
print('\ngreen among b:')
for t in bl:
    if t in R and R[t][1]=='PASS' and C[t]['class']=='b': print(f"  {C[t]['cause']:16} {'default' in C[t]['red legs'] and 'def' or 'TIGHT ONLY'} {R[t][2]:7.1f}s {t.split('::')[-1][:90]}")
print([ (t.split('::')[-1],R[t][1],R[t][2]) for t in R if R[t][1] in('GONE','OOM','NOTRUN') or R[t][1].startswith('KILL')])
