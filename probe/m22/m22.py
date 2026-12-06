import sys,collections
T='/root/.local/share/cad-work/boxfinish-m4/tr22/'
def cls(c):
    if c in ('Positive','Negative','Zero'): return 'dec'
    if c in ('straddles','sliver'): return 'str'
    if c.startswith('declines'): return 'decl'
    if c=='EMPTY': return 'empty'
    return 'other:'+c[:12]
tag=sys.argv[1]; only=sys.argv[2] if len(sys.argv)>2 and sys.argv[2]!="-" else None; EXCL=sys.argv[3] if len(sys.argv)>3 else None
P=collections.defaultdict(lambda:collections.Counter()); tot=collections.Counter(); causes=collections.Counter(); bad=0; out=0; signs=collections.Counter()
for l in open(T+tag+'.tsv',errors='replace'):
    if not l.startswith('ASK3\t'): continue
    p=l.rstrip('\n').split('\t')
    if len(p)<28: bad+=1; continue
    if only and only not in p[1]: continue
    if EXCL and EXCL in p[1]: continue
    name=p[2]; c,f,a=cls(p[8]),cls(p[17]),cls(p[21]); t=P[name]
    t['n']+=1; t['c_'+c]+=1; t['f_'+f]+=1; t['a_'+a]+=1
    t['c_ns']+=int(p[19]); t['a_ns']+=int(p[24]); t['f_ns']+=int(p[26])
    for k,(x,y) in (('a_not_f',(a,f)),('f_not_a',(f,a)),('a_not_c',(a,c)),('c_not_a',(c,a))):
        if x=='dec' and y!='dec': t[k]+=1
    if 'dec' in (c,f,a): t['any']+=1
    if a=='dec' and f=='dec' and p[21]!=p[17]: signs[(name,p[17],p[21])]+=1
    if a=='dec' and c=='dec' and p[21]!=p[8]: signs[(name,'centred '+p[8],p[21])]+=1
    if a=='decl': causes[(name,p[21][9:40])]+=1
    out+=int(p[27])
print(tag,only or '','asks',sum(t['n'] for t in P.values()),'short lines',bad,'| members outside the affine enclosure:',out,'| sign disagreements:',dict(signs))
print('%-30s %7s | form dec/str/decl | centred dec/str/decl | affine dec/str/decl | aff¬form form¬aff aff¬cen cen¬aff any | us form cen aff'%('predicate','asks'))
S=collections.Counter()
for name,t in sorted(P.items(),key=lambda kv:-kv[1]['n']):
    n=t['n']; S.update(t)
    print('%-30s %7d | %6d %6d %6d | %6d %6d %6d | %6d %6d %6d | %5d %5d %5d %5d %6d | %5.0f %5.0f %5.0f'%(name,n,t['f_dec'],t['f_str'],t['f_decl'],t['c_dec'],t['c_str'],t['c_decl'],t['a_dec'],t['a_str'],t['a_decl'],t['a_not_f'],t['f_not_a'],t['a_not_c'],t['c_not_a'],t['any'],t['f_ns']/n/1e3,t['c_ns']/n/1e3,t['a_ns']/n/1e3))
t=S;n=max(t['n'],1)
print('%-30s %7d | %6d %6d %6d | %6d %6d %6d | %6d %6d %6d | %5d %5d %5d %5d %6d | %5.0f %5.0f %5.0f'%('ALL',t['n'],t['f_dec'],t['f_str'],t['f_decl'],t['c_dec'],t['c_str'],t['c_decl'],t['a_dec'],t['a_str'],t['a_decl'],t['a_not_f'],t['f_not_a'],t['a_not_c'],t['c_not_a'],t['any'],t['f_ns']/n/1e3,t['c_ns']/n/1e3,t['a_ns']/n/1e3))
print('other classes: form',{k:v for k,v in S.items() if k.startswith('f_') and k[2:] not in('dec','str','decl','ns')},'centred',{k:v for k,v in S.items() if k.startswith('c_') and k[2:] not in('dec','str','decl','ns')},'affine',{k:v for k,v in S.items() if k.startswith('a_') and k[2:] not in('dec','str','decl','ns','not_f','not_c')})
print('affine declines by cause:'); 
for (name,c),v in causes.most_common(14): print('  %6d %-28s %s'%(v,name,c))
