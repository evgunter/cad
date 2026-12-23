import json,re,collections,glob,os,sys
from cgroup import finds
main=json.load(open('main.json')); strip=lambda s:re.sub(r'\x1b\[[0-9;]*m','',s)
R={}   # (test,leg) -> dict(state, src, msg)
def hosted(f,leg='default'):
    t=strip(open(f'logs/{f}.txt').read())
    for x in re.finditer(r'^\s+(FAIL|PASS|TIMEOUT) \[\s*([\d.]+)s\] \([ \d/]+\) (\S+ \S+)\s*$',t,re.M):
        if x[1]=='PASS': R.setdefault((x[3],leg),dict(state='PASS',src=f)); continue
        leaf=x[3].split(' ')[1]; b=re.search(r"thread '"+re.escape(leaf)+r"' \(\d+\) panicked at (.*?)\n(.*?)note: run",t,re.S)
        R[(x[3],leg)]=dict(state=x[1],src=f,s=float(x[2]),msg=re.sub(r'\s+',' ',b[2])[:1500] if b else '')
for f in sorted(glob.glob('logs/p_*.txt')): 
    n=os.path.basename(f)[:-4]
    if n=='p_g2': continue
    hosted(n)
for p in ('sa','sd','snf'):
    if os.path.exists(p+'.jsonl'):
        for l in open(p+'.jsonl'):
            t,s,q,m=json.loads(l); k=t if ' ' in t else 'sweep::all '+t
            if (k,'default') in R and R[k,'default']['state']!='PASS': continue
            if s=='PASS': R.setdefault((k,'default'),dict(state='PASS',src='local'))
            else: R[k,'default']=dict(state=s,src='local',s=q,msg=re.sub(r'\s+',' ',m)[:1500])
F=collections.defaultdict(list)
for p in ('sa.jsonl.tsv','sd.jsonl.tsv','snf.jsonl.tsv','gate4-default-pass.tsv'):
    for t,v in finds(p).items():
        if t not in F: F[t]=v
def mstate(t,leg='default'):
    v=main.get(f'{t}|{leg}') or {}
    return {a[:4]:b[0] for a,b in v.items()}
def auto(x):
    k,sc,kind,sh,E=x; n=lambda s:sum(v for e,v in E.items() if s in e); st=[e for e in E if e.startswith('stuck')]
    if kind=='EdgeMeetingTangent': return 'TIE-tangent'
    if kind=='EdgeCurve': return 'TIE-curve'
    if kind.startswith('EdgeFaceOffPlanes'): return 'TIE-offplanes'
    if kind.startswith('EdgeFaceAcross'): return 'TIE-acrossrim'
    if kind=='Curved': return 'TIE-unread-sides'
    if n('Structural@15055'): return 'ARC-RETURN'
    if sh=='Vertex' and k=='Plane Plane' and any('(ok@0,ok@0)' in s for s in st): return 'V-THROUGH'
    if st and any('10906' in s or '8075' in s for s in st) and 'Plane' not in k.split()[:2]: return 'JUNCTION'
    return '? '+k+' '+kind+' '+sh+' '+' '.join(f'{e}×{c}' for e,c in E.most_common(3))
if __name__=='__main__':
    reds=[t for (t,l),r in R.items() if r['state']!='PASS']; print(len(R),len(reds))
    C=collections.defaultdict(list)
    for t in reds:
        f=F.get(t); C[auto(f[0]) if f else '~nofinding '+R[t,'default'].get('msg','')[:150]].append((t.split('::',1)[-1][-70:],mstate(t)))
    for c,v in sorted(C.items(),key=lambda z:-len(z[1])):
        print(len(v),c[:330]); 
        if len(v)<40 or 1:
            for q in v[:30]: print('        ',q[0],'' if set(q[1].values())=={'PASS'} else q[1])
