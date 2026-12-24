# newreds.py: non-passes of the merged-gate shards against main's nightlies and reds.tsv
import json,csv,re,glob
main=json.load(open('main.json'))
R={r['test']:r for r in csv.DictReader((l for l in open('/home/user/cad/probes/landing-census/reds.tsv') if l[0]!='#'),delimiter='\t',quoting=csv.QUOTE_NONE)}
rows=[json.loads(l) for l in open('sl.jsonl')]
for f in glob.glob('logs/hosted*.txt')+['logs/p_ed.txt']:
    t=open(f,errors='replace').read()
    for x in re.finditer(r'^\s+(PASS|FAIL|TIMEOUT|SIGKILL|SIGABRT) \[\s*([\d.]+)s\] \([ \d/]+\) (\S+ \S+)$',t,re.M):
        leaf=x[3].split(' ')[1]; b=re.search(r"thread '"+re.escape(leaf)+r"' \(\d+\) (panicked at .*?)note: run",t,re.S) if x[1]=='FAIL' else None
        rows.append([x[3],x[1],float(x[2]),b[1] if b else ''])
import collections
seen={}
for r in rows: seen[r[0]]=r
print(len(seen),collections.Counter(r[1] for r in seen.values()))
for k,(t,s,q,msg) in sorted(seen.items()):
    if s=='PASS': continue
    m=main.get(t+'|default') or {}; ms=' '.join(f"{a[:4]}:{b[0]} {b[1]:.0f}s" for a,b in m.items()) or 'no main time'
    old=R.get(t); tag=f"known {old['class']}/{old['cause']}" if old else 'NEW'
    print(f'{tag} | {s} {q:.0f}s | {t} | {ms}'); 
    if not old: print('      ',re.sub(r'\s+',' ',msg)[:420])
