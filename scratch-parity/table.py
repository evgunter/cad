import collections,re,sys
rows=[]
for f in sys.argv[1:]:
    for l in open(f):
        r=l.rstrip('\n').split('\t')
        if len(r)>=7 and r[0]=='PARITY': rows.append(r[:6]+['\t'.join(r[6:])])
def fk(e):
    m=re.match(r'(\w+)(?: \{ (?:contact: )?(\w+))?',e); g=[x for x in m.groups() if x]
    if g[0]=='UnrecordedContact': return g[1]
    return g[0]
def whole(v):
    if v.startswith('TIER3-REFUSES'): return 'tier3:'+re.match(r'TIER3-REFUSES \[(\w+)',v).group(1)
    m=re.search(r'\] (\w+)',v); w=m.group(1)
    if w=='Refused':
        m2=re.search(r'\] Refused (\w+)',v); w='Refused:'+m2.group(1)
    return w
def local(v):
    m=re.search(r'\| local (.*)$',v)
    if not m: return None
    s=m.group(1)
    if s=='-' : return None
    m2=re.match(r'\d+:(\w+)(?::(\w+))?',s)
    return m2.group(1)+(':'+m2.group(2) if m2 and m2.group(2) else '') if m2 else s[:20]
groups=collections.defaultdict(lambda: {'f':collections.Counter(),'w':set(),'l':set()})
for r in rows:
    if not r[4].startswith('ONE-SOLID'): continue
    key=(r[1], r[2].replace('geom_core::interval::',''))
    g=groups[key]; g['f'][fk(r[6])]+=1; g['w'].add(whole(r[5]))
    lv=local(r[5]); 
    if lv: g['l'].add(lv)
def classify(g):
    kinds=set(g['f'])
    touch=kinds-{'CensusEscalated','ContactContradicted','CensusLaneUnsupported','CensusUnsupported'}
    ws=g['w']; ls=g['l']
    if not touch and kinds <= {'CensusLaneUnsupported','CensusUnsupported','ContactContradicted'}:
        return 'not-applicable(record joins)' if kinds <= {'ContactContradicted'} else 'not-applicable(record lane, no touch)'
    if all(w.startswith('tier3:') for w in ws): return 'not-applicable(tier 3 refuses the body first; question unaskable)'
    if not touch:
        if kinds<= {'ContactContradicted'}: return 'not-applicable(record joins)'
        if kinds<= {'CensusLaneUnsupported','CensusUnsupported','ContactContradicted'}: return 'not-applicable(record lane)'
        return 'census-escalates-only('+ '/'.join(sorted(w.split(':')[0] for w in ws))+')'
    if 'Embedded' in ws or 'Embedded' in ls: return 'QUESTION-CLEARS'
    if any(w.startswith('Refused') for w in ws): return 'question-undecided'
    return 'refuses-both'
out=collections.defaultdict(list)
for k,g in sorted(groups.items()):
    out[classify(g)].append((k,g))
for c,lst in sorted(out.items()):
    print(f'\n### {c} ({len(lst)})\n')
    print('| row | scalar/via | census findings | question (whole solid) | local |'); print('|---|---|---|---|---|')
    for (t,s),g in lst:
        print(f"| `{t}` | {s} | {', '.join(f'{a}×{n}' for a,n in g['f'].most_common())} | {', '.join(sorted(g['w']))} | {', '.join(sorted(g['l'])) or '-'} |")
