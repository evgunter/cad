import csv,sys
S='/tmp/claude-0/s/804891962778/scratchpad/'
K={x['test']:x for x in csv.DictReader((l for l in open('/home/user/cad/probes/landing-census/reds.tsv') if l[0]!='#'),delimiter='\t',quoting=csv.QUOTE_NONE)}
G={'old':[],'new':[],'freed':[],'nv':[],'hid':[]}
for x in csv.DictReader(open(sys.argv[1]),delimiter='\t',quoting=csv.QUOTE_NONE):
    k=K.get(x['test']); d=(x['test'],x['verdict'],x['seconds'],(x['refusal'] or x['refused_inside'])[:110],k and (k['class'],k['cause'],k['latest reading, default eps'][:50]))
    if x['verdict']=='red': G['old' if k and k['class'] in 'bac' else 'new'].append(d)
    elif x['verdict']!='pass': G['nv'].append(d)
    else:
        if k and k['class'] in 'btd': G['freed'].append(d)
        if x['refused_inside']: G['hid'].append(d)
for n,v in G.items():
    print('==',n,len(v))
    for d in v: print('  ',*d) if n!='old' or '-v' in sys.argv else None
