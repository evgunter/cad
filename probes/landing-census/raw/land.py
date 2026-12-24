import csv,collections
P='/home/user/cad/probes/landing-census/'
rd=lambda f:list(csv.DictReader((l for l in open(P+f) if l[0]!='#'),delimiter='\t',quoting=csv.QUOTE_NONE))
R=rd('reds.tsv'); H='at b000da9d4a, default eps'; best={}
for r in R:
    if r['class'] in 'bt' : best[r['test']]=r
L=[r for r in best.values()]; red=[r for r in L if r[H].startswith('refused') or r[H].startswith('red,')]
print('bt',len(L),collections.Counter(r[H].split(':')[0] for r in L)); print('refused there',len(red))
import sys; sys.path.insert(0,'/tmp/claude-0/s/804891962778/scratchpad'); sys.stdout=open('/dev/null','w'); import causes_tab as c; sys.stdout=sys.__stdout__
cz={r[3]:k for k,v in c.C.items() for r,_ in v}; K=collections.Counter(cz.get(r['test'],'?') for r in red); G=collections.Counter(cz.get(r['test'],'?') for r in L if r[H]=='passes')
print(K.most_common()); print('green',dict(G)); lane={x['cause']:x['in flight'] for x in rd('causes.tsv')}
with open(P+'landing.tsv','w') as o:
    o.write('cause\tstill refused at b000da9d4a\tpass there at default\tin flight\n')
    for k,n in K.most_common(): o.write(f"{k}\t{n}\t{G.get(k,0)}\t{lane.get(k,'')}\n")
