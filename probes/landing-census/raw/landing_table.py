# landing_table.py: landing-table.tsv, a line a cause over the reds and no-verdicts of both halves on the gate tip; run after mk, causes_tab, heads
import json,csv,collections
P='/home/user/cad/probes/landing-census/'; S='/tmp/claude-0/s/804891962778/scratchpad/'
K=json.load(open(S+'cause-of.json')); Q=csv.QUOTE_NONE
RD={x['test']:x for x in csv.DictReader((l for l in open(P+'reds.tsv') if l[0]!='#'),delimiter='\t',quoting=Q)}
CA={x['cause']:x for x in csv.DictReader(open(P+'causes.tsv'),delimiter='\t',quoting=Q)}
H={ # cause: (held by, how sure)
'BALL-WALL':('PR 10477 (a run from a fitted rim)','measured by its lane: 2 of 21 pass, 2 have another cause, 17 to run'),'NO-RUN-FROM-RIM':('PR 10477','by cause'),
'TORUS-FITTED':('PR 10383 (torus line lane)','by title'),'TIE-tangent':('PR 10384 (self-touch across a seam), else the line-and-arc lane','by title'),'TIE-curve':('PR 10311, in the gate since the tip','by title; rerun owed'),
'LUNE-ELLIPSE':('PR 10175 (lens node)','by shape'),'NODE':('PR 10175 (lens node)','by its lane: 4 tests'),'V-THROUGH':('PR 10395 or 10399','by title'),'ROD-BY-CONE':('cost lane, diagnosis','told'),
'CONE-APEX':('PR 10348','by title'),'JUNCTION-B':('PR 10438 (corner in columns)','by title'),'TORUS-MERIDIAN':('nobody',''),'SPLINE-WALL-CORNER':('PRs 10353, 10466, 10475','being tried'),'JUNCTION-C':('PR 10411 (a vertex passed twice)','by title'),
'V-NEAR':('PR 10395','by its lane'),'REFLEX-CURVES':('PR 10438, or the reflex-corner lane','by title'),'JUNCTION-A':('PR 10438','by title'),'CAP-CORNER':('PR 10402 (a cap\'s rim read on)','by title'),'UNRECORDED':('meetings lane; PR 10500 for point keys','by title'),
'STRIP2':('PRs 10264 and 10333','by title'),'KISS-VOID':('PR 10410 (near-coaxial); rightly refused where the op owes one edge','by title'),'TIE-unread-sides':('PR 10384','by title'),'TANGENT-RIMS':('PR 10363','by the orchestrator, for one of the three'),
'SEAM-TWO-CELLS':('gate lane, a fix on main','told'),'GRAZE-CYL':('budget lane\'s sliver unit','by shape'),'THIN-PLATE':('nobody',''),'TIE-offplanes':('line-and-arc lane','told'),'V-ARC-CORNER':('PR 10399','by title'),'SECTION-END':('nobody',''),
'VT 5+6':('PR 10398 (rim runs on into a second arc)','by title'),'VT 7+8+9+10':('PR 10468 or 10284','by title'),'VT 7+8':('PR 10284','by title'),'VT 4+7':('PR 10363 or 10284','by title'),'VT 11':('PR 10468','by title'),'VT 13':('nobody',''),
'CUBIC-NET':('nobody',''),'REFLEX-THREE':('PR 10464','by title'),'SECOND-ORDER-EDGE':('nobody',''),'UNREAD-REFUSAL':('PR 10294 (a face inside two edges)','by title'),'TIE-in-band':('PRs 10498 and 10451','by its lane'),'PIERCE-WIDE':('nobody',''),'SEAM-ON-WALL':('nobody',''),
'GRAZE-PLANE':('nobody',''),'NARROW':('PR 10333','by title'),'SLIT-CONE':('PR 10463','by title'),'NOTCH-END':('PR 10452','by title'),'ARC-RETURN':('nobody',''),'SPHERE-REFLEX':('nobody',''),'LOFT-WALL':('PR 10475','by title'),'SPLINE-CUSP':('PR 10353, on main','by title'),
'FILLET-TURN':('reflex-corner lane','told: one body certifies, one stays'),'V-CORNER3':('PR 10464','by title'),'JUNCTION':('nobody',''),'PINCHED-FACE':('pinched-walls lane, on PR 10411','told'),'THIN-BORE':('nobody',''),'STALE-PIN':('nobody: a re-pin',''),'FLUSH':('PR 10464','by title'),'FAMILY-BUDGET':('nobody',''),'POKED-CROWN':('nobody',''),'NOT-THE-QUESTION':('nobody: pins, names and gates',''),'UNTRACED':('nobody',''),'SINGLE':('nobody',''),'MAIN':('main',''),'RE-PIN':('a re-pin; two of them by the lane of PR 10264, after it','')}
H.update({'TORUS-MERIDIAN':('PR 10208, on main; comes with merge 5','told: its lane saw all six pass on the gate with it'),'TORUS-FITTED':('PRs 10151 (on main), 10383 and 10438 together','told: 52 of 54 pose bodies held on the three'),'TIE-tangent':("tangent-tie lane (the touch line, then a rim touching a face inside both), and the line-and-arc lane's edge-ends PR",'told'),'THIN-PLATE':("spline lane, its plane's-distance unit",'told; to be shown'),'TIE-CORNER':('plane-vertex lane','told'),'THIN-WEDGE':('PRs 10333 and 10497','told'),'VT 13':('PR 10274, on main; comes with merge 5','told'),'THIN-BORE':('torus line lane','told'),'ARC-RETURN':('carry lane, after PR 10398','told'),'CUBIC-NET':('carry lane, after PR 10398','told'),'SECOND-ORDER-EDGE':('the lane of PR 10264','told'),'SECTION-END':('the JUNCTION lane, after a run with PR 10438','told'),'SPHERE-REFLEX':('the JUNCTION lane, after a run with PR 10438','told'),'JUNCTION':('the JUNCTION lane, after a run with PR 10438','told'),'FAMILY-BUDGET':('budget lane','told'),'GRAZE-PLANE':('budget lane','told'),'NOT-THE-QUESTION':("three old names, green with merge 5; one freed by PR 10498; one by PR 10509, merged; the count (7, 27) to re-pin; the shell builds on main since ebdd98e5eb8, with merge 5",'told'),'UNTRACED':('nobody; this lane traces them',''),'SINGLE':('nobody; this lane traces four; a_cone_cut_a_millionth_past_a_graze… by PR 10264, being confirmed','told'),'PIERCE-WIDE':('nobody; this lane traces it',''),'SEAM-ON-WALL':('nobody; this lane traces it','')}) # by the orchestrator, 2026-12-24 09:31Z
H.update({'UNTRACED':('traced (traces.tsv): PR 10311 by its subject; the torus line lane by shape; the JUNCTION lane; d2_reached_variants the budget lane','told'),
'SINGLE':('traced (traces.tsv): cones lane; two-cylinder-walls lane; PR 10464 and PR 10438 by shape; the cone past a graze by PR 10264, being confirmed','told'),
'PIERCE-WIDE':('freed since the tip by PR 10310: passes on the gate at 2d1d2417a8','told'),'SEAM-ON-WALL':('two-cylinder-walls lane','told'),'FLAT-VEE300':('nobody: the trial tree is to show whether anything frees them','')}) # 12:15Z
H.update({'TORUS-CUT-SMALL':('nobody has said; PR 10208 on main is near it',''),'COLLAPSED':('nobody has said',''),'BOX-DOC':('nobody has said',''),'TIPS':('PR 10468, or it with PR 10640','PR 10640 alone does not free it; the others being run')})
H['KISS-VOID']=('rightly refused: 21 wrong bodies main ships, caught.tsv; the tests are being pinned at it','told by the carry lane, read one by one with the question off')
H['ARC-RETURN']=('merge 5, in the gate','measured: builds on 139efb1dead at 1e-9, 1e-6 and 1e-12')
H['CUBIC-NET']=('PR 10438','told: its branch certifies a copy of the prism at 1e-9; the tests not run with it')
H['SLOW-EXACT']=('this lane','run alone; main took 160 to 300 s before PR 10178, 138 s after')
H['COLLAPSED']=('PR 10269 (fan_apart), on main; with merge 5','measured: all eleven lofts build on merge 5, e3995c37464; one test stays red on digests main has red too')
H['TIE-curve']=('PR 10311','measured: all nine pass on a644385f3ea')
H['TIE-in-band']=('PRs 10498 and 10451','measured: both pass on a644385f3ea')
H['PIERCE-WIDE']=('PR 10310','measured: passes on a644385f3ea')
H['UNTRACED']=('traced (traces.tsv): the torus line lane by shape; the JUNCTION lane; d2_reached_variants the budget lane; a_parted_edges_crossing the two-cylinder-walls lane','still refused on a644385f3ea: PR 10311 does not free the last')
FREED={x['test'] for x in csv.DictReader(open(P+'gate-a644385f3ea.tsv'),delimiter='\t',quoting=csv.QUOTE_NONE) if x['verdict']=='pass'}
NOTVALID={'NOT-THE-QUESTION','STALE-PIN','MAIN','RE-PIN','KISS-VOID'}
T=collections.defaultdict(list)
for x in csv.DictReader(open(P+'slow-set-tip.tsv'),delimiter='\t',quoting=Q):
    if x['verdict']=='pass': continue
    k=K.get(x['test']); r=RD.get(x['test']); T[k[0] if k else {'a':'MAIN','ab':'MAIN','c':'RE-PIN'}.get(r['class'] if r else 'a','MAIN')].append(x)
o=open(P+'landing-table.tsv','w'); o.write('cause\ttests red\tno verdict\tof them, the gate refuses a body\twhat it is\theld by\thow that is known\tthe reds\tpassing over a refusal\tseen to pass on the gate since (a644385f3ea)\n')
say={'MAIN':'red on main too, for whatever reason: the gate may refuse a body besides','RE-PIN':'the test pins what the gate changes on purpose'}
for c,v in sorted(T.items(),key=lambda z:(-len(z[1]),z[0])):
    red=[x for x in v if x['verdict']=='red']; ca=CA.get(c,{}); h=H[c]
    lose=str(sum(bool(x['refusal']) for x in red))
    o.write('\t'.join([c,str(len(red)),str(len(v)-len(red)),lose,say.get(c) or ca.get('what the kernel cannot read','?'),h[0],h[1],'; '.join(x['test'].split('::')[-1] for x in v),ca.get('passes-over-a-refusal','') or '',str(sum(x['test'] in FREED for x in v) or '')])+'\n')
for c,x in CA.items():
    if c not in T and x['passes-over-a-refusal']: o.write('\t'.join([c,'0','0','0',x['what the kernel cannot read'],H.get(c,(x['in flight'],))[0],'','',x['passes-over-a-refusal'],''])+'\n')
o.close(); print(sum(map(len,T.values())),len(T)); print([(c,len(v)) for c,v in T.items() if H[c][0].startswith('nobody')])
