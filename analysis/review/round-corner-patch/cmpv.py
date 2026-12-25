import sys,collections,re
S=[l.split('; ') for l in open(sys.argv[1]) if l.strip()]; H={l.split(' ',1)[0]:l.split(' ',1)[1].strip() for l in open(sys.argv[2]) if ' ' in l}
C=collections.Counter()
for s in S:
    h=H.get(s[0],'MISSING'); k=s[0].split('-')[-1]
    if h.startswith('OK'):
        d=float(h.split()[2])-float(s[10]); v='built, right' if abs(d)<1e-8 else 'built, off'
        if k!='stay' or v!='built, right': print('!!',s[0],d,h[:90],s[12].strip())
    else: v=h.split()[0]+' '+(re.match(r'\w+(\(\w+)?',h.split(' ',2)[2])[0] if h.startswith('ERR') else h[:200])
    C[k,v]+=1
for k,v in sorted(C.items()): print(v,*k)
