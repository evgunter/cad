import json,csv,re,collections
S='/tmp/claude-0/s/804891962778/scratchpad/'
C={}
for r in csv.DictReader((l for l in open('/home/user/cad/probes/landing-census/reds.tsv') if l[0]!='#'),delimiter='\t',quoting=csv.QUOTE_NONE):
    if r['test'] not in C or 'bctda'.index(r['class'])<'bctda'.index(C[r['test']]['class']): C[r['test']]=r
R={json.loads(l)[0]:json.loads(l) for l in open(S+'rr.jsonl')}
def why(m):
    x=re.search(r'refusal: (Uncertified \{ a: \w+\(\w+\), b: \w+\(\w+\), shared: \w+\(\w+\(\w+\)\), arm: \w+|Budget \{ stop: \w+|BandGap|Sliver|WitnessUnverified|\w+)',m)
    if x:
        g=x[1]; a=re.search(r'shared: (\w+).*arm: (\w+)',g); b=re.search(r'stop: (\w+)',g)
        return f'{a[2]} at {a[1]}' if a else 'Budget/'+b[1] if b else g
    x=re.search(r'(SelfContactUnread|BoundaryMeetsItself|BoundaryCrossesItselfUndecided|SelfIntersecting|EmbeddingUncertified|CavityCrosses)',m)
    if x: k=re.search(r'kind: (\w+)',m); return x[1]+('/'+k[1] if k and x[1]=='SelfContactUnread' else '')
    if 'whether the boundary meets itself is undecided' in m: a=re.search(r'\((\w+) arm\)',m); return 'text: undecided'+(f' ({a[1]})' if a else '')
    if 'boundary' in m and 'itself' in m or 'not a finished body' in m or 'NotFinished' in m: return 'text: not finished'
    return None
if __name__=='__main__':
    for c in('b','t','d'):
        L=[t for t in R if C.get(t,{}).get('class')==c and R[t][1]=='FAIL']; k=collections.Counter(why(R[t][3]) for t in L); print(c,len(L),k.most_common(30))
        for t in L:
            if why(R[t][3]) is None or c!='b': print('   ',c,why(R[t][3]),t[:140],'|',re.sub(r'\s+',' ',R[t][3])[:260])
