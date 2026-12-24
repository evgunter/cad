# heads.py: adds to reds.tsv and rest.tsv the head each reading was made on, and the latest reading with its head; run after mk.py and resttab.py
import json,csv,re,os,sys
S='/tmp/claude-0/s/804891962778/scratchpad/'; sys.path.insert(0,S); P='/home/user/cad/probes/landing-census/'
from cls import why
T='0df9d83fea with PRs 9967, 10091, 10055, 10028 and 10076'; M3='5b9a410aa4 (merge-main-3 0627fe6bd2 and probes that are off)'
SRC=[('rr.jsonl','b000da9d4a'),('rrt.jsonl',T),('rrt-t2.jsonl','04b48b49c0'),('rrt-t2b.jsonl','04b48b49c0'),('rrt-t2c.jsonl','04b48b49c0'),('rrt-t2d.jsonl','04b48b49c0'),('rrt-t2e.jsonl','04b48b49c0'),('rrt-five.jsonl',M3),('rrt-brm.jsonl',M3),('rrt-t2f.jsonl',M3),('rrt-t2g.jsonl',M3),('rrt-t2h.jsonl',M3),('rrt-new.jsonl',M3)]
W={'PASS':'passes','GONE':'no test of this name','TIMEOUT':'no verdict at the cap','OOM':'no verdict: over 4.7 GB','NOTRUN':'ignored'}
L={}
for f,h in SRC:
    if os.path.exists(S+f):
        for l in open(S+f):
            x=json.loads(l)
            if x[1]=='NOTRUN': continue
            w=why(x[3]) if x[1]=='FAIL' else ''; L[x[0]]=(W.get(x[1]) or ('refused: '+w if w else 'red, refusal not printed' if x[1]=='FAIL' else x[1]),h)
def head(run):
    if 'on PR 9827' in run: return '85793e605a with PR 9827'
    c=[x[:10] for x in re.findall(r'\b(?=[0-9a-f]*[a-f])[0-9a-f]{10,11}\b',run) if not x.startswith('7f0c81b154')]; m=c[-1:] 
    if 'merge-main-2' in run and 'head' not in run: return '0df9d83fea'
    if 'trial merge' in run: return T
    if m: return m[0]
    if run.startswith('embedgate/merge-main-3'): return 'merge-main-3, commit not told'
    if 'PR 9757' in run: return '0a196eef52'
    if 'PR 9894' in run: return 'eb80d42a81'
    if '51262430154' in run: return '4429e6991d'
    if 'edge-in-a-corner' in run: return 'not told: the lane\'s own tree'
    if run in('local',) or run.startswith(('p_','5116','5118','5120')): return '9053a00a6d'
    return 'not known'
# tests that pass while a valid body in them is refused
T0='trial merge'
HID={'sweep::all torus_region_probe::random_queries_read_the_truth':'TORUS-MERIDIAN','sweep::all review_5956_r1_probes::r1_other_half_angles':'CONE-APEX','sweep::all spline_spiric_operands::a_slab_through_the_lofted_cylinders_wall::b_meet_o_and_b_less_o':'SPLINE-WALL-CORNER','sweep::all a_rigid_turn_keeps_a_slivers_volume::a_turned_sliver_validates_and_measures_its_own_volume':'GRAZE-CYL','topo boolean::holdings_rows::every_brick_booleans_face_holds_only_member_faces_on_its_plane':'V-NEAR'}
def fix(name,key,first):
    rows=[r for r in csv.reader(open(P+name),delimiter='\t',quoting=csv.QUOTE_NONE) if not r[0].startswith('#')]; h=rows[0]
    n=h.index('head') if 'head' in h else len(h); h=h[:n]; i=h.index('test'); o=open(P+name,'w')
    if name=='reds.tsv': o.write('# NOT A WHOLE COUNT: the slow set has been read at the default eps alone, on any gate head. A slow test red only at 1e-6 or 1e-12 is not here unless a lane met it. The fast sets were read at the three. To close with merge 4.\n')
    o.write('\t'.join(h+['head','latest reading, default eps','head of the latest','to be asked again'])+'\n'); U=[]
    if name=='reds.tsv':
        for r in rows[1:]:
            if r[i] in HID: r[h.index('class')]='h'; r[h.index('cause')]=HID.pop(r[i])
        for t,c in HID.items(): rows.append([{'class':'h','cause':c,'set':'slow set','test':t,'red legs':'none: the test passes','run':T0,'why':'a valid body in it is refused; see hidden.tsv and pair-readings.tsv'}.get(k,'') for k in h[:n]])
    for r in rows[1:]:
        r=r[:n]; hd=first(dict(zip(h,r))); a,b=L.get(r[i],('',''))
        old=(a=='passes' and b!=M3); a=a and (a+', a valid body refused inside' if a=='passes' and r[0]=='h' else a); r+=[hd,a or 'as first read',b or hd,'yes: green, older than merge 3' if old else '']; U.append(hd); o.write('\t'.join(r)+'\n')
    import collections; print(name,collections.Counter(U).most_common(14)); print(sum(1 for l in open(P+name) if l.rstrip('\n').endswith('merge 3')))
fix('reds.tsv','run',lambda r:head(r['run'])); fix('rest.tsv','',lambda r:T)
