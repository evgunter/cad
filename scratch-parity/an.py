import collections,re,sys
rows=[]
for f in sys.argv[1:]:
    for l in open(f):
        r=l.rstrip('\n').split('\t')
        if len(r)>=7 and r[0]=='PARITY': rows.append(r[:6]+['\t'.join(r[6:])])
def vk(v):
    m=re.search(r'\] (\w+)',v)
    if m: return m.group(1)
    return v.split(' ')[0]+':'+v.split('[')[1][:16] if '[' in v else v[:20]
def fk(e):
    m=re.match(r'(\w+)(?: \{ (?:contact: )?(\w+))?',e); return ' '.join(x for x in m.groups() if x)
one=[r for r in rows if r[4].startswith('ONE-SOLID')]
t=collections.defaultdict(collections.Counter)
for r in one: t[(r[1],r[2].replace('geom_core::interval::',''),r[3],r[4])][(fk(r[6]),vk(r[5]))]+=1
for k in sorted(t): print('\t'.join(k), '\t', '; '.join(f'{a} -> {b} x{n}' for (a,b),n in t[k].items()))
