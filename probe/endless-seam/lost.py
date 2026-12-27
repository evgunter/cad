import sys,collections,re
S='/tmp/claude-0/s/067335930218/scratchpad/'
t=sys.argv[1]
rd=lambda p:{tuple(l.split(' ')[:2]):l.rstrip() for l in open(p)}
h,m=rd(S+'t-'+t+'.head'),rd(S+'t-'+t+'.main')
c=collections.Counter();ex=collections.defaultdict(list)
for k,l in m.items():
    if ' BAD ' in l.split('|')[0] or 'unsure true' in l: continue
    if not l.split(' | ')[1].startswith('ok') or h[k].split(' | ')[1].startswith('ok'): continue
    f=h[k].split(' | ')
    g=re.search(r'what (\d) size (\S+) bend (\S+) lean (\S+) far (\S+)z kind (\d) plane (\w+) endless (\w+)',l)
    b=abs(float(g[3]))
    key=('endless' if g[8]=='true' else 'open', 'bend<1e-3' if b<1e-3 else 'bend<.1' if b<.1 else 'corner', re.sub(r'[-\d.e]+','#',f[1])[:75])
    c[key]+=1; ex[key].append((k,l.split(' | ')[1],l.split(' | ')[2],l.split(' | ')[3]))
for k,n in c.most_common(20): print(n,k); [print('    ',e) for e in ex[k][:3]]
