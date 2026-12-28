# byname.py: rows of a run by name on merge 5: test, head, eps, verdict, seconds, first refusal and refusals asked inside a passing test, from nextest's log and the ask log
import re,csv,collections,sys
S='/tmp/claude-0/s/804891962778/scratchpad/'; P='/home/user/cad/probes/landing-census/'
A=collections.defaultdict(lambda:[0,0.0,collections.Counter(),0.0])
for l in open(S+'bn-ask.tsv'):
    x=l.rstrip('\n').split('\t'); a=A[x[0]]; q=float(x[3]); a[0]+=1; a[1]+=q
    if x[8]!='Embedded':
        k='/'.join(re.findall(r'=(\w+)',x[7])); v=x[8]
        b=re.search(r'stop: (\w+)',v); s=re.search(r'shared: (\w+)\(',v); r=re.search(r'arm: (\w+)',v)
        a[2][(('Budget/'+b[1]) if b else f"{r[1] if r else v.split('(')[1][:20]}"+(f' at {s[1]}' if s else ''))+' '+k]+=1
    a[3]=max(a[3],q)
R={}
for l in open(S+'bn.log'):
    l=re.sub(r'\x1b\[[0-9;]*m','',l); m=re.match(r'\s+(PASS|FAIL|TIMEOUT|SIG\w+) \[\s*([\d.]+)s\] \([ \d/]+\) (\S+ (?:\S+ )*\S+)$',l.rstrip())
    if m: R[m[3]]=(m[1],m[2])
o=open(P+'by-name-139efb1dead.tsv','w')
o.write('# merge 5 in the gate, default eps, cap 3,600 s, 19 slow tests asked by name on 2026-12-28; the four on the right count what the finish door was asked\n')
o.write('\t'.join('test head eps verdict seconds refusal refused_inside asked asked_secs dearest_secs'.split())+'\n')
for t,(v,s) in sorted(R.items()):
    a=A[t]; f='; '.join(f'{k} x{n}' for k,n in a[2].items()); w={'PASS':'pass','FAIL':'red'}.get(v,'no-verdict')
    o.write('\t'.join([t,'139efb1dead','default',w,f'{float(s):.1f}',f if w!='pass' else '',f if w=='pass' else '',str(a[0]),f'{a[1]:.0f}',f'{a[3]:.1f}'])+'\n')
o.close(); print(open(P+'by-name-139efb1dead.tsv').read())
