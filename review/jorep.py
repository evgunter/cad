import sys,collections
def rd(f):
    d={};k=None
    for l in open(f):
        if l[:2]=='F ': k=l.split()[1]; d[k]={}
        if l[:3]in('f64','clo','qua'): d[k][l[:3]]=l[4:].strip()
    return d
def kind(s):
    if s.startswith('OK'): return 'read'
    p=[p for p in('EdgesApart','LoopClosed','LoopCusp','LoopArea','HoleArea','LoopTurn','KindUnbuilt','SenseInverted','FaceArea','Defect') if p in s]; return ('esc ' if 'Escal' in s else 'hard ')+(p[0] if p else s[:60])
o,n=rd(sys.argv[1]),rd(sys.argv[2]); c=collections.Counter(); show=collections.defaultdict(list)
for k in n:
    for t in('f64','qua'):
        a,b=kind(o[k][t]),kind(n[k][t])
        if 'KindUnb' in b: continue
        c[(k.split(':')[0],t,a,b)]+=1
        if b!='read': show[(k.split(':')[0],t,a,b)].append(k)
for k,v in sorted(c.items()): print(v,*k)
for k,v in show.items(): print(*k,v[:4])
