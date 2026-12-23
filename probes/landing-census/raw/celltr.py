# celltr.py: the trace lines of the trial's refused tests held by the shared-edge and budget lanes or by nobody
import csv,glob
S='/tmp/claude-0/s/804891962778/scratchpad/'; P='/home/user/cad/probes/landing-census/'
W={x['test'].split(' ',1)[1] for x in csv.DictReader(open(P+'trial.tsv'),delimiter='\t') if x['on the trial merge, default eps']=='still refused' and x['held by'].startswith(('shared-edge','budget','none'))}
seen=set()
with open(P+'raw/cell-traces.tsv','w') as o:
    o.write('log\tbinary\ttest\tscalar\tfaces of the body\tkinds\trefusal, then each cell that was not presented\n')
    for p in sorted(glob.glob(S+'gate*-default-pass.tsv')+glob.glob(S+'*.jsonl.tsv')):
        if '1e-' in p: continue
        for l in open(p,errors='replace'):
            a=l.rstrip('\n').split('\t')
            if len(a)>5 and a[1] in W and tuple(a) not in seen: seen.add(tuple(a)); o.write(p.split('/')[-1]+'\t'+l.rstrip('\n')+'\n')
