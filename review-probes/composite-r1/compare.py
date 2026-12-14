#!/usr/bin/env python3
"""Review lane r1: the crossings main found against the head's, over one
dump of `composite::r1_probe_rows` from each tree."""
import sys, re, collections
def load(p):
    runs={}; cross={}
    for l in open(p):
        l=l.rstrip('\n'); q=l.split('|')
        if l.startswith('RUN|'):
            roots=[x[5:].split(',') for x in q[3].split(';') if x.startswith('root:')]
            wins=[x[7:] for x in q[4].split(';') if x.startswith('window:')]
            runs[(q[1],q[2])]=(roots,wins)
        elif l.startswith('CROSS|'):
            q=l.split('|',3); cross[(q[1],q[2])]=q[3]
    return runs,cross
def kinds(c):
    if c.startswith('refusal'):
        return 'REFUSED ' + ' '.join(sorted(set(re.findall(r'(Unsettled\(\w+\)|Meter|Touch|Escalated|Unsupported)', c))))
    ms=[m for m in c.split(';;') if m.startswith('meeting:')]
    out=[]
    for m in ms:
        f=m[8:].split(';')
        span=re.match(r'\w+(\(\w+\))?( \{ end: \w+)?', f[0]).group(0)
        st='stored' if f[2].startswith('stored') else re.match(r'refused:\w+(\(\w+)?', f[2]).group(0)
        out.append(f"{span}/{f[1]}/{st}")
    return ' + '.join(out) or 'none'
m_runs,m_cross=load(sys.argv[1]); h_runs,h_cross=load(sys.argv[2])
tally=collections.Counter(); shown=collections.Counter()
for key in m_cross:
    a,b=kinds(m_cross[key]),kinds(h_cross.get(key,'?'))
    a2=re.sub(r'/(stretch|every\d|one)','',a); b2=re.sub(r'/(stretch|every\d|one)','',b)
    if a2!=b2:
        cls=(key[1], a2[:60], b2[:60]); tally[cls]+=1
        if shown[cls]<2 or '-v' in sys.argv:
            shown[cls]+=1; print(f"{key[0]} [{key[1]}]\n   main: {a}\n   head: {b}")
print()
for (sc,a,b),n in sorted(tally.items(), key=lambda x:-x[1]): print(f"{n:4d} [{sc}] main: {a}  ->  head: {b}")
print('fixtures x scalars compared:', len(m_cross), 'differing:', sum(tally.values()))
