# trialtab.py: the refused tests of b000da9d4a on the trial merge
import json,csv,re,collections,sys,os,io,contextlib
S='/tmp/claude-0/s/804891962778/scratchpad/'; sys.path.insert(0,S)
from cls import why
P='/home/user/cad/probes/landing-census/'
rd=lambda f:list(csv.DictReader(open(P+f),delimiter='\t',quoting=csv.QUOTE_NONE))
with contextlib.redirect_stdout(io.StringIO()): import causes_tab as c
cz={r[3]:k for k,v in c.C.items() for r,_ in v}; lane={x['cause']:x['in flight'] for x in rd('causes.tsv')}
N={json.loads(l)[0]:json.loads(l) for l in open(S+'rrt.jsonl')}; O={json.loads(l)[0]:json.loads(l) for l in open(S+'rr.jsonl')}
T=[t for t in open(S+'trial.txt').read().split('\n') if t]; pv=set(json.load(open(S+'planevertex.json')))
asks=collections.defaultdict(lambda:[0,0]); asked=set()
if os.path.exists(S+'rrt.jsonl.asks.tsv'):
    for l in open(S+'rrt.jsonl.asks.tsv',errors='replace'):
        p=l.rstrip('\n').split('\t')
        asked.add(p[0])
        if len(p)>=17 and p[10]=='false': asks[p[0]][0]+=1; asks[p[0]][1]+=float(p[9])
def site(m):
    m=re.sub(r'\s+',' ',m); a=re.search(r'a: FaceKey\((\w+)\), b: FaceKey\((\w+)\)',m); s=re.search(r'shared: (\w+)\(\w+\((\w+)\)\)',m) or re.search(r'shared: (Edge|Vertex)\(\w+Key\((\w+)\)',m)
    return (f'{a[1]}/{a[2]}' if a else ''),(f'{s[1]} {s[2]}' if s else '')
rows=[]
for t in T:
    if t not in N: continue
    _,st,q,m=N[t]; pair,cell=site(m) if st=='FAIL' else ('',''); w=why(m) if st=='FAIL' else ''; o=O.get(t); ow=why(o[3]) if o and o[1]=='FAIL' else ''; op,oc=site(o[3]) if o and o[1]=='FAIL' else ('','')
    state={'PASS':'passes'}.get(st) or ('still refused' if st=='FAIL' else 'no verdict: '+st)
    if st=='PASS' and asks[t.split(' ',1)[1]][0]: state=f"passes, {asks[t.split(' ',1)[1]][0]} bodies refused in it"
    if st=='FAIL' and re.search(r'got Embedded',m): state='red on a pin: reads Embedded now'
    if state=='still refused' and cz.get(t)=='KISS-VOID': state='still refused, rightly'
    moved='' if st!='FAIL' else 'same stop' if (w,pair,cell)==(ow,op,oc) else 'another stop'
    v=(w or '').endswith('at Vertex'); wait='waits for 10100' if st=='FAIL' and v and t in pv else 'vertex alone, kinds not read' if st=='FAIL' and v else ''
    rows.append((t,cz.get(t,'?'),state,pair,cell,w or ('not printed' if st=='FAIL' else ''),moved,wait,q))
ALREADY=('a_horn_reached_at_its_cusp','a_sheet_faces_boundary_encodes','a_thin_lemons_lune_and_half','the_wide_apples_and','a_seam_split_at_a_grazing_tilt','the_outer_lane_prefers','along_the_miss_the_vertex','the_plate_joins_an_edge_lying')
BY={'JUNCTION-A':'PR 9967','ARC-RETURN':'PR 10028','JUNCTION-B':'PR 10091','LUNES':'PR 10055'}
def freed(r):
    if not r[2].startswith('passes'): return ''
    if any('::'+a in r[0] for a in ALREADY): return 'merge-main-2 alone'
    return BY[r[1]]+', by its subject' if r[1] in BY else 'not attributed'
if __name__=='__main__':
    print(len(rows),'of',len(T),collections.Counter(re.sub(r'\d+ bodies','n bodies',r[2]) for r in rows))
    K=collections.defaultdict(collections.Counter)
    for r in rows: K[r[1]][r[2].split(',')[0].split(':')[0]]+=1; K[r[1]]['w']+=r[7]=='waits for 10100'
    print('cause | refused | passes | no verdict | waits 10100 | holder')
    for k,v in sorted(K.items(),key=lambda x:-x[1]['still refused']): print(f"{k} | {v['still refused']} | {v['passes']} | {v['no verdict']} | {v['w']} | {lane.get(k,'')}")
    with open(P+'trial.tsv','w') as o:
        o.write('test\tcause\theld by\ton the trial merge, default eps\tpair\tshared cell\tstop\tagainst b000da9d4a\t10100\tCPU s\tfreed by\n'); [o.write('\t'.join(map(str,(*r[:2],'meetings-no-record-states lane' if '::a_wall_the_ruling_pierces_twice' in r[0] else lane.get(r[1]) or 'none',*r[2:],freed(r))))+'\n') for r in rows]
