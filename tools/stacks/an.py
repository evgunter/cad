import json,sys,collections,re
S=json.load(open(sys.argv[1]))
idle=re.compile(r'^(syscall|futex|__futex|clone|__GI|pthread)')
S=[s for s in S if s and not (s[0].startswith(('syscall','futex')) or 'mpsc' in ' '.join(s[:12]) or 'park' in ' '.join(s[:10]))]
n=len(S); print('busy samples',n)
self_=collections.Counter(); inc=collections.Counter(); k1=collections.Counter()
strip=lambda f:re.sub(r'\{closure.*?\}|<f64.*?>|::<.*','',f)
for s in S:
    self_[s[0][:110]]+=1
    for f in set(x[:120] for x in s): inc[f]+=1
ours=lambda f: re.match(r'<?(topo|geom|geom_brep|geom_core|sweep|mesh|interval_trans|core|alloc|editor)',f)
print('--self'); [print(f'{100*c/n:5.1f} {f}') for f,c in self_.most_common(28)]
print('--incl'); 
for f,c in inc.most_common(int(sys.argv[2]) if len(sys.argv)>2 else 130): 
    if ours(f) and not f.startswith(('core','alloc')): print(f'{100*c/n:5.1f} {f}')
