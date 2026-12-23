import json,re,collections,os
S='/tmp/claude-0/s/804891962778/scratchpad/'
def F(f):
    d=collections.defaultdict(collections.OrderedDict)
    if not os.path.exists(S+f): return d
    for l in open(S+f,errors='replace'):
        p=l.rstrip('\n').split('\t')
        if len(p)<6: continue
        t=p[1]; x=p[5]; m=re.search(r'refusal: (.*?)(, width|$)',x) or re.search(r'^(\w+ \{.{0,90})',x)
        ex=' @@ '.join(re.findall(r'@@ (\S+ \S+:\S+ \S+:\S+)',x)[:2])
        kinds=' '.join(re.sub(r'^\w+\((\w+)\)=',r'\1=',k) for k in p[4].split())
        k=(re.sub(r'\w+Key\((\w+)\)',r'\1',m[1])[:150] if m else x[:120],kinds); d[t].setdefault(k,[0,ex,p[2]]); d[t][k][0]+=1
    return d
new,old=F('r-pin.jsonl.tsv'),F('r-pin-old.jsonl.tsv')
O={json.loads(l)[0]:json.loads(l) for l in open(S+'r-pin-old.jsonl')} if os.path.exists(S+'r-pin-old.jsonl') else {}
for l in open(S+'r-pin.jsonl'):
    t,s,q,m=json.loads(l); n=t.split(' ',1)[1]; a=new[n]; b=old[n]
    first=lambda d:next(iter(d),None)
    same='same' if first(a)==first(b) else 'CHANGED' if first(b) else 'no old finding'
    print(f"{'EMBEDS' if not a else 'REFUSED'} test:{s} {q:.0f}s | {n.split('::')[-1][:72]} | {same if a else ''}")
    for (r,k),(c,ex,sc) in list(a.items())[:4]: print(f"     x{c} {sc} {r} | {k} | {ex}")
    if a and same=='CHANGED': print('     old:',first(b))
for e in('1e-6','1e-12'):
    print('==',e); d=F(f'r-pin-{e}.jsonl.tsv')
    for l in open(S+f'r-pin-{e}.jsonl'):
        t,s,q,m=json.loads(l); n=t.split(' ',1)[1]; print('  ',s,round(q),n.split('::')[-1][:70],[k for k in d[n]][:2])
