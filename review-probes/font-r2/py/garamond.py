import glob,collections
from lib import ask
W="office affluent fjord first fish flat Efficient Offline Thing Quick stack fb fh fj fk ft tt ct st ch ck Qu Th ffi ffl fi fl ff the quick brown fox jumps over lazy dog PACK MY BOX 1/2 0123456789 (a) [b] {c} & @ # % Ёлка ЁЖ ёлка Ελλάδα"
for f in sorted(glob.glob('ext/**/EBGaramond*.?tf',recursive=True)):
    c=collections.Counter()
    for w,a in zip(W.split(),ask([(f,w) for w in W.split()])):
        if 'err' in a: c[a['err'].split(' ')[0]]+=1; 
        else:
            bl=[(g[0],w.encode()[g[1][0]:g[1][1]].decode()) for g in a['glyphs'] if not g[4]]
            c['blank' if bl else 'ok']+=1
            if bl: print(f.split('/')[-1],w,'blank for',bl,[(g[0],g[1],len(g[4])) for g in a['glyphs']][:3])
    print(f.split('/')[-1],dict(c))
