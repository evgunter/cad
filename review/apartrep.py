"""python3 apartrep.py out: 'short' faces should be read, 'past' ones refused; by family, gap in ε and method."""
import sys,collections
n=collections.Counter(); show=collections.defaultdict(list); cur=None
def kind(s):
    if s.startswith('OK'): return 'read'
    p=[p for p in('EdgesApart','LoopClosed','LoopCusp','LoopArea','HoleArea','LoopTurn','KindUnbuilt','SenseInverted') if p in s]
    return ('hard ' if 'Escalated' not in s else 'escalated ')+(p[0] if p else s[:60])
for l in open(sys.argv[1]):
    if l.startswith('F '): cur=l.split()[1]
    for tag in('f64 ','qua '):
        if l.startswith(tag):
            k=kind(l[4:].strip())
            if 'KindUnbuilt' in k: continue
            f=cur.split(':'); fam,side,kap,gap=f[0],f[2],f[3],float(f[6]); n[(tag.strip(),side,fam,k)]+=1
            if (side=='short')!=(k=='read'): show[(side,tag.strip(),k)].append(cur)
for k,v in sorted(n.items()): print(v,*k)
for k,v in show.items(): print('WRONG',len(v),*k); [print('    ',x) for x in v[:int(sys.argv[2]) if len(sys.argv)>2 else 12]]
