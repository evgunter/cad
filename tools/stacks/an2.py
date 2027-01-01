import json,sys,collections,re
S=json.load(open(sys.argv[1]))
S=[s for s in S if s and not s[0].startswith(('syscall','futex','__GI_sched_yield','__futex'))]
n=len(S); print('busy',n)
inc=collections.Counter()
pat=sys.argv[3] if len(sys.argv)>3 else ''
for s in S:
    for f in set(x[:115] for x in s):
        if f.startswith(('geom','topo','<geom','<topo','sweep','mesh','<sweep','<inter','all::')) : inc[f]+=1
for f,c in inc.most_common(int(sys.argv[2])):
    if 'k_stats' in f or 'ladder::' in f or 'sym::' in f: continue
    if re.search(pat,f): print(f'{100*c/n:5.1f} {f}')
