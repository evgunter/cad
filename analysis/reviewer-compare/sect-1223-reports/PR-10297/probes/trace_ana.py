import sys,collections
on=False; m=collections.Counter(); k=collections.defaultdict(set); th=collections.defaultdict(set)
for l in open(sys.argv[1], errors='replace'):
    if 'RPSTART' in l: on=True
    if 'RPEND' in l: print(l.strip()); on=False
    if on and l.startswith('RP\t'):
        _,what,ty,key,t=l.rstrip('\n').split('\t')
        ty=ty.split('::')[-1]; m[(what,ty)]+=1; k[(what,ty)].add(key); th[(what,ty)].add(t)
for x in sorted(m): print(x, m[x], '/', len(k[x]), 'threads', len(th[x]))
