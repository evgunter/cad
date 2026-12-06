import sys, collections
blocks=[];cur=None
for line in open(sys.argv[1]):
    f=line.rstrip('\n').split('\t')
    if f[0]=='Q6_DOC':
        cur={'doc':f[2],'test':f[1],'kv':dict(x.split('=',1) for x in f[3:] if '=' in x),'nodes':[]}; blocks.append(cur)
    elif f[0]=='Q6_NODE' and cur: cur['nodes'].append(f)
seen={}
for b in blocks: seen.setdefault((b['doc'],b['kv']['ops']),b)
docs=list(seen.values())
fc=ad=0; withfc=withad=0; measure_docs=0; measure_docs_entry=0; stored=0
kind=collections.defaultdict(lambda:[0,0,0])
for b in docs:
    o=list(map(int,b['kv']['ops'].split(','))); fc+=o[9]; ad+=o[10]; withfc+=o[9]>0; withad+=o[10]>0
    stored+=int(b['kv']['stored_numbers'])
    kinds=[f[5] for f in b['nodes'] if f[4]=='depth=0']
    ent=sum(sum(map(int,f[6].split(',')[9:11])) for f in b['nodes'] if f[4]=='depth=0')
    if 'Measure' in kinds:
        measure_docs+=1; measure_docs_entry+= ent>0
    for f in b['nodes']:
        if f[4]!='depth=0': continue
        oo=list(map(int,f[6].split(','))); k=kind[f[5]]; k[0]+=oo[9]; k[1]+=oo[10]; k[2]+= (oo[9]+oo[10])>0
print("runs",len(docs),"from_computed calls",fc,"in runs",withfc,"; decide_admit calls",ad,"in runs",withad,"; stored numbers",stored)
print("runs with a Measure node",measure_docs,"of which with an entry upstream (any step)",measure_docs_entry)
for k,v in sorted(kind.items(),key=lambda x:-(x[1][0]+x[1][1])):
    if v[0]+v[1]: print("  %-14s from_computed=%8d admit=%7d steps_with_entry=%d"%(k,*v))
