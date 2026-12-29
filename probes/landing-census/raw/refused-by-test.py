# refused-by-test.py OUT NAMES: of the named tests, how many refuse no body now; one row a test to OUT/rerun.tsv
import sys,re,collections
o,n=sys.argv[1:]
v=dict((t,k) for k,t in re.findall(r'^ +(PASS|FAIL|TIMEOUT) \[[^\]]+\] \([^)]*\) (.*)$',open(o+'/run.log').read(),re.M))
free=collections.defaultdict(collections.Counter); held=collections.defaultdict(collections.Counter); asked=collections.Counter()
for l in open(o+'/ask.tsv'):
    f=l.rstrip('\n').split('\t')
    if f[3]=='START': continue
    asked[f[0]]+=1
    if f[8].startswith('Embedded'): continue
    r=f[8]; g=lambda x:(re.search(x,r) or [0,''])[1]
    e='Crosses' if r.startswith('Crosses') else g(r'Refused\((\w+)'); e=g(r'arm: (\w+)') if e=='Uncertified' else e
    k=' '.join(x for x in [e+('/'+g(r'stop: (\w+)') if g(r'stop: (\w+)') else ''),g(r'shared: (Edge|Vertex)'),'/'.join(sorted(re.findall(r'=(?:Some\()?(\w+)',f[7]))),f[2]+'f'] if x)
    (free if f[6]=='true' else held)[f[0]][k]+=1
c=collections.Counter(); w=open(o+'/rerun.tsv','w'); w.write('test\treading\trefused, no record held\trefused, records held\tasked\trun\n')
for t in open(n).read().split('\n'):
    if not t: continue
    s='not there' if t not in v else 'refused' if free[t] else 'only bodies with records refused' if held[t] else 'cut, nothing refused' if v[t]=='TIMEOUT' else 'nothing asked' if not asked[t] else 'embedded'
    c[s]+=1; m=lambda x:'; '.join(f'{k} x{i}' for k,i in x.most_common()); w.write('\t'.join([t,s,m(free[t]),m(held[t]),str(asked[t]),v.get(t,'')])+'\n')
print(dict(c))
