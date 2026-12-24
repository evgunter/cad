import csv,re,glob,collections
R=list(csv.DictReader((l for l in open('/home/user/cad/probes/landing-census/reds.tsv') if l[0]!='#'),delimiter='\t',quoting=csv.QUOTE_NONE))
C=list(csv.DictReader(open('/home/user/cad/probes/landing-census/causes.tsv'),delimiter='\t',quoting=csv.QUOTE_NONE))
row={c['cause']:c['owning row'] for c in C}
tr=collections.defaultdict(collections.Counter)
for f in glob.glob('*.tsv'):
    if f.startswith('corners') or f=='capcorners.tsv': continue
    for l in open(f,errors='replace'):
        p=l.rstrip('\n').split('\t')
        if len(p)<6: continue
        m=re.search(r'shared: (Edge|Vertex).*?arm: (Departure|SecondOrder)',p[-1])
        if not m: continue
        k=tuple(sorted(re.findall(r'=(\w+)',p[4])[:2]))
        tr[p[1]][(m[2],m[1].lower(),'/'.join(k))]+=1
B=collections.defaultdict(lambda:collections.Counter()); un=[]; tot=0; ex={}
for r in R:
    if r['class']!='b' or 'passes on the merged gate' in r['why']: continue
    t=r['test'].split(' ',1)[1]; tot+=1; c=tr.get(t)
    dep=None
    if 'Uncertified' in r['refusal'] or 'Departure' in r['refusal'] or 'SecondOrder' in r['refusal'] or r['refusal'].startswith(('refused','EmbeddingU')):
        if c:
            dep=max((k for k in c),key=lambda k:c[k])
        elif 'Departure' in r['refusal'] or 'SecondOrder' in r['refusal']:
            ks=r['face (and shared edge) kinds'].split(';')[0].split(); cell='vertex' if 'Vertex' in r['refusal'] else 'edge' if 'Edge' in r['refusal'] else '?'
            dep=('SecondOrder' if 'SecondOrder' in r['refusal'] else 'Departure',cell,'/'.join(sorted(ks[:2])) or '?')
        else: un.append((r['test'],r['cause'],r['refusal'][:40]))
    if dep: B[dep][r['cause']]+=1
print('b on merged gate',tot,'departure/second-order',sum(sum(v.values()) for v in B.values()),'arm unknown',len(un))
for k,v in sorted(B.items(),key=lambda kv:-sum(kv[1].values())): print(*k,sum(v.values()),dict(v.most_common(6)),sep=' | ')
print(collections.Counter(u[2] for u in un)); [print(u) for u in un[:40]]
