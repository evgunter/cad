# undec.py: no-verdict.tsv, the tests with no verdict in 900 CPU s on the trial merge, by whether a refused body shows before the cap
import csv,collections
S='/tmp/claude-0/s/804891962778/scratchpad/'; P='/home/user/cad/probes/landing-census/'; L=set(open(S+'rest.txt').read().split('\n'))
A=[x for x in csv.DictReader(open(P+'rest.tsv'),delimiter='\t',quoting=csv.QUOTE_NONE) if x['on the trial merge, default eps'].startswith('no verdict') and x['test'] in L]
D=collections.defaultdict(list)
for l in open(S+'rrt.jsonl.asks.tsv',errors='replace'):
    p=l.rstrip('\n').split('\t')
    if len(p)>=17: D[p[0]].append((p[10],float(p[9]),int(p[12])))
with open(P+'no-verdict.tsv','w') as o:
    o.write('test\trefused bodies before the cap\tseconds of those asks\tsplits of those asks\tasks answered\tseconds of all answered asks\tleft: cap less answered asks\n')
    for x in sorted(A,key=lambda x:(x['bodies refused in it']=='0',x['test'])):
        d=D[x['test'].split(' ',1)[1]]; f=[a for a in d if a[0]=='false']; s=sum(a[1] for a in d)
        o.write('\t'.join([x['test'],str(len(f)),' '.join(f'{a[1]:.0f}' for a in f[:8])+(' ...' if len(f)>8 else ''),' '.join(str(a[2]) for a in f[:8])+(' ...' if len(f)>8 else ''),str(len(d)),f'{s:.0f}',f'{max(0,900-s):.0f}'])+'\n')
