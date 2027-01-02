import sys,re
last=None; V={}
for l in sys.stdin:
    if 'ENC' in l:
        q=re.search(r'quadrature: Some\(Mass \{ volume: Interval\(DInterval \{ lo: ([-\d.e]+), hi: ([-\d.e]+)',l); c=float(re.search(r'closed: Mass \{ volume: ([-\d.e]+)',l)[1]); p=float(re.search(r'volume_pad: ([-\d.e]+)',l)[1])
        last=(c+float(q[1])-p,c+float(q[2])+p) if q else (c-p,c+p)
    m=re.match(r'\d+ (A|B|U|I|S) ok',l)
    if m: V[m[1]]=last
print(V)
for a,b,e,s in(('S','I','A',1),('U','S','B',-1)):
    if all(k in V for k in(a,b,e)):
        lo=V[a][0]+(V[b][0] if s>0 else -V[b][1]); hi=V[a][1]+(V[b][1] if s>0 else -V[b][0]); print(a,b,'in',lo,hi,'want',V[e],'OK' if lo<=V[e][1] and hi>=V[e][0] else 'OUTSIDE')
