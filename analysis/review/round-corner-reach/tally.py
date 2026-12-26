import sys,collections,re
for f in sys.argv[1:]:
    c=collections.Counter(); bad=[]
    try: Q=[eval(l) for l in open(f)]
    except FileNotFoundError: continue
    for q in Q:
        w=q[3]; k=(q[1],'OK' if w=='OK' else 'BASE' if w[:4]=='BASE' else 'REF' if w[:3]=='REF' else w[:7]); c[k]+=1
        if (q[1],k[1]) in(('crosses','OK'),('swallowed','OK')) or k[1] not in('OK','REF','BASE') or 'finished body' in w or 'BASEVOL' in w or 'BASEMESH' in w or "BASE ('INV" in w: bad.append((q[0]['seed'],q[0].get('site'),q[1],round(q[2],4),re.sub(r'refused at .*?: ','',w)[:140]))
    print(f,len(Q),{a+' '+b:n for (a,b),n in sorted(c.items())}); [print('   ',b) for b in bad[:6]]
