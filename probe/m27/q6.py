import sys, collections
blocks=[]; cur=None
for line in open(sys.argv[1]):
    f=line.rstrip('\n').split('\t')
    if f[0]=='Q6_DOC':
        cur={'doc':f[2],'test':f[1],'kv':dict(x.split('=',1) for x in f[3:]),'nodes':[]}; blocks.append(cur)
    elif f[0]=='Q6_NODE' and cur is not None:
        cur['nodes'].append(f)
seen={}; 
for b in blocks:
    key=(b['doc'],b['kv']['ops'])
    if key not in seen: seen[key]=b
docs=list(seen.values())
print("doc-runs",len(blocks),"distinct docs",len(docs))
N=['addsub','mul','div','neg','sqrt','trans','other','composite','decide']
def arith(o): return sum(o[:8])
tot=[0]*9; stored=0; tf=tp0=tp1=0
rows=[]
for b in docs:
    o=list(map(int,b['kv']['ops'].split(',')))
    tot=[a+c for a,c in zip(tot,o)]; s=int(b['kv']['stored_numbers']); stored+=s
    tf+=int(b['kv']['us_f64']); tp0+=int(b['kv']['us_probe_off']); tp1+=int(b['kv']['us_probe_on'])
    rows.append((arith(o),o[8],s,int(b['kv']['nodes']),b['test'].split('::')[0],b['doc'][11:20],int(b['kv']['us_f64'])))
print("totals", dict(zip(N,tot)), "arith", arith(tot), "stored", stored)
print("time us f64 %d probe_off %d probe_on %d  ratio on/f64 %.2f off/f64 %.2f on/off %.2f"%(tf,tp0,tp1,tp1/tf,tp0/tf,tp1/tp0))
rows.sort(reverse=True)
print("per doc (arith ops, decisions, stored numbers, nodes, first test file, doc, us_f64): largest 8, median, smallest")
for r in rows[:8]: print(" ",r)
print("  median",rows[len(rows)//2]); print("  min",rows[-1])
# per step kind (depth 0, over distinct docs)
k=collections.defaultdict(lambda:[0,[0]*9,0,0,(0,'')])
for b in docs:
    for f in b['nodes']:
        if f[4]!='depth=0': continue
        kind=f[5]; o=list(map(int,f[6].split(','))); s=int(f[7].split('=')[1])
        e=k[kind]; e[0]+=1; e[1]=[a+c for a,c in zip(e[1],o)]; e[2]+=s
        if arith(o)>e[4][0]: e[4]=(arith(o),b['doc'][11:20]+' '+f[2][:40])
print("per step kind (depth 0): steps, arith, decisions, stored, largest step arith")
for kind,e in sorted(k.items(), key=lambda x:-arith(x[1][1])):
    o=e[1]; print("  %-14s n=%4d arith=%10d (+-%d * %d / %d sqrt %d trans %d other %d comp %d) dec=%7d stored=%7d max=%d"%(kind,e[0],arith(o),o[0],o[1],o[2],o[4],o[5],o[6],o[7],o[8],e[2],e[4][0]))
big=max(((arith(list(map(int,f[6].split(',')))),f[5],b['doc'][11:20],b['test']) for b in docs for f in b['nodes']), default=None)
print("largest single step", big)
for B in (16,24,32): print("tape bytes at %d B/op: %d (%.1f MB) vs stored numbers*8 = %d B"%(B,arith(tot)*B,arith(tot)*B/1e6,stored*8))
d0=sum(arith(list(map(int,f[6].split(',')))) for b in docs for f in b['nodes'] if f[4]=='depth=0')
print("depth-0 node arith sum", d0, "of doc total", arith(tot), "%.1f%%"%(100*d0/arith(tot)))
r=[ (arith(list(map(int,b['kv']['ops'].split(','))))*16, int(b['kv']['stored_numbers'])*8) for b in docs]
import statistics
print("per doc tape16/stored8 ratio median %.0f"%statistics.median([a/max(c,1) for a,c in r if c]))
