import sys,collections,re
for f in sys.argv[1:]:
    c=collections.Counter(); bad=[]; part=collections.Counter()
    for l in open(f):
        q=eval(l); q=q[0] if len(q)==2 else q; s,j,D,w,T=q; r='OK' if w=='OK' else 'OK pm' if w.startswith('OK MESH ok PM') else 'BASE' if w[:4]=='BASE' and 'BASEV' not in w and "INV" not in w[:12] else 'REF' if w[:3]=='REF' else w[:9]; c[(j,r)]+=1
        if s.get('part'): part[(j,r)]+=1
        if (j=='crosses' and r[:2]=='OK') or (j=='clear' and r=='REF' and 'big' not in f and 'slot' not in f) or r not in('OK','OK pm','BASE','REF') or 'finished body' in w: bad.append((s['seed'],s.get('site'),s.get('kind'),j,round(D,5),re.sub(r'(refused )?at .*?: ','',w)[:190]))
    print(f,sum(c.values()),{a+' '+b:n for (a,b),n in sorted(c.items())},'| partial rims:',sum(part.values()),{a+' '+b:n for (a,b),n in sorted(part.items())} if part else '')
    for b in bad[:14]: print('   ',*b)
