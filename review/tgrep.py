import collections,sys
S='/tmp/claude-0/s/931986972901/scratchpad/k6/'
def rd(f):
    d={}
    for l in open(S+f):
        if l[:2]=='F ': c=l.split()[1]
        if l[:3]=='qua': d[c]=('read' if l[4:6]=='OK' else (('EdgesApart '+('hard' if 'Esc' not in l else 'escalated')) if 'EdgesApart' in l else l[4:70]))
    return d
n,o=rd('tg.new'),rd('tg.h1'); t=collections.Counter()
for k,v in n.items():
    f=k.split(':'); g=min((12,20,50,200),key=lambda x:abs(x-float(f[5]))); t[(f[0],'a=%6s'%f[4],'gap=%de'%g,v if o[k]=='read' else 'old refuses: '+o[k][:50])]+=1
for k,v in sorted(t.items()): print(v,k)
print(*[k for k,v in n.items() if v!='read' and o[k]=='read'][:14],sep='\n')
