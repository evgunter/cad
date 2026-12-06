import sys,collections
T='/root/.local/share/cad-work/boxfinish-m4/tr22/'
D=('Positive','Negative','Zero')
def k(c):
    if c in D: return 'decides'
    if c in ('straddles','sliver'): return 'valid, straddles'
    if c=='EMPTY': return 'empty'
    return c[:60]
P=collections.defaultdict(lambda:collections.Counter()); fc=collections.Counter(); ac=collections.Counter(); n=0; ns=[0,0]
for l in open(T+sys.argv[1]+'.tsv',errors='replace'):
    if not l.startswith('INV4\t'): continue
    p=l.rstrip('\n').split('\t')
    if len(p)<13: continue
    n+=1; f,a=k(p[3]),k(p[4]); t=P[p[2]]; t['n']+=1
    t['f_dec']+=f=='decides'; t['f_valid']+=f in('decides','valid, straddles'); t['a_dec']+=a=='decides'; t['a_valid']+=a in('decides','valid, straddles'); t['either']+=(f=='decides' or a=='decides')
    t['f_not_a']+=(f=='decides' and a!='decides'); t['a_not_f']+=(a=='decides' and f!='decides')
    if p[3] in D and p[4] in D and p[3]!=p[4]: t['SIGNS DIFFER']+=1
    if f not in('decides','valid, straddles'): fc[(p[2],f)]+=1
    if a not in('decides','valid, straddles'): ac[(p[2],a)]+=1
    ns[0]+=int(p[9]); ns[1]+=int(p[7])
print(sys.argv[1],'invalid asks',n,'| us an ask: form %.0f affine %.0f'%(ns[0]/max(n,1)/1e3,ns[1]/max(n,1)/1e3))
print('%-28s %6s | form valid/decides | affine valid/decides | aff-not-form form-not-aff either | signs differ'%('predicate','asks'))
for name,t in sorted(P.items(),key=lambda kv:-kv[1]['n']): print('%-28s %6d | %6d %6d | %6d %6d | %6d %6d %6d | %d'%(name,t['n'],t['f_valid'],t['f_dec'],t['a_valid'],t['a_dec'],t['a_not_f'],t['f_not_a'],t['either'],t['SIGNS DIFFER']))
print('form declines by cause:'); [print('  %6d %-26s %s'%(v,a,b)) for (a,b),v in fc.most_common(14)]
print('affine declines by cause:'); [print('  %6d %-26s %s'%(v,a,b)) for (a,b),v in ac.most_common(14)]
