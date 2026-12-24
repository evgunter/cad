# join2.py: half 2's rows with the refusals named as in half 1, from its raw log
import csv,re,collections
P='/home/user/cad/probes/landing-census/'; R=collections.defaultdict(list)
for l in open(P+'slow-set-tip-2of2-refusals.tsv',errors='replace'):
    a=l.rstrip('\n').split('\t'); f=a[4]; w=re.search(r'arm: (\w+)',f); s=re.search(r'shared: (\w+)',f); b=re.search(r'stop: (\w+)',f)
    n=(w[1]+' at '+s[1]) if w and s else 'Budget/'+b[1] if b else re.match(r'\w+',f)[0]+(' '+re.search(r'refusal: (\w+)',f)[1] if 'refusal: ' in f else '')
    R[a[0]].append(n+' '+'/'.join(re.sub(r'.*=','',k) for k in a[3].split()))
o=open('/tmp/claude-0/s/804891962778/scratchpad/tip-2.tsv','w'); o.write('test\thead\teps\tverdict\tseconds\trefusal\trefused_inside\n')
for x in csv.DictReader(open(P+'slow-set-tip-2of2.tsv'),delimiter='\t',quoting=csv.QUOTE_NONE):
    r='; '.join(f'{k} x{n}' for k,n in collections.Counter(R[x['test']]).most_common()); p=x['verdict']=='pass'
    o.write('\t'.join([x['test'],x['head'],x['eps'],x['verdict'],x['seconds'],'' if p else r,r if p else ''])+'\n')
