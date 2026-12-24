# resttab.py: rest.tsv, the 771 other tests on the trial merge: every one not plainly passing, and every passing one with a refused body inside
import json,csv,collections,sys
S='/tmp/claude-0/s/804891962778/scratchpad/'; sys.path.insert(0,S); P='/home/user/cad/probes/landing-census/'
from cls import why
R={x['test']:x for x in csv.DictReader((l for l in open(P+'reds.tsv') if l[0]!='#'),delimiter='\t',quoting=csv.QUOTE_NONE)}
rd=lambda f:[json.loads(l) for l in open(S+f)] if __import__('os').path.exists(S+f) else []
L=set(open(S+'rest.txt').read().split('\n'))|set(open(S+'hid.txt').read().split('\n')); M={x[0]:x for x in rd('rrt-amain.jsonl')}; B={x[0]:x for x in rd('rrt-mb.jsonl')}; O={x[0]:x for x in rd('rrt-oom.jsonl')}
bad=collections.Counter()
for l in open(S+'rrt.jsonl.asks.tsv',errors='replace'):
    p=l.split('\t')
    if len(p)>=17 and p[10]=='false': bad[p[0]]+=1
W={'PASS':'passes','TIMEOUT':'no verdict in 900 CPU s','OOM':'over 4.7 GB','GONE':'no test of this name','NOTRUN':'ignored','FAIL':'red'}
o=open(P+'rest.tsv','w'); o.write('test\tclass and cause in reds.tsv\ton the trial merge, default eps\tstop\tbodies refused in it\tCPU s\ton main f53fdb898f\n'); C=collections.Counter()
for x in rd('rrt.jsonl'):
    if x[0] not in L or x[1]=='NOTRUN': continue
    b=bad[x[0].split(' ',1)[1]]; r=R.get(x[0])
    if x[1]=='PASS' and not b and not (r and r['class'] in 'bt'): C['passes']+=1; continue
    st=W.get(x[1],x[1])
    if x[0] in O: st+=f"; with 13 GB: {W.get(O[x[0]][1],O[x[0]][1])}"
    C[x[1]+(' over a refusal' if x[1]=='PASS' and b else '')]+=1
    m=M.get(x[0]); o.write('\t'.join([x[0],(r['class']+' '+r['cause']).strip() if r else '',st,(why(x[3]) or 'not printed') if x[1]=='FAIL' else '',str(b),str(x[2]),(W.get(m[1],m[1])+(': '+' '.join(m[3].split('\n')[1:2])[:140] if m[1]=='FAIL' else '')+(', and on main 49b271874d '+('passes' if B[x[0]][1]=='PASS' else 'red as here') if x[0] in B else '')) if m else ''])+'\n')
print(C)
