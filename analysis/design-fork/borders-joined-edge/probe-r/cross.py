# shape 5: per shape, naming outcome x (R's answer) x (Obstacles' answer)
import sys,io,contextlib
with contextlib.redirect_stdout(io.StringIO()): exec(open(__file__.replace('cross.py','tab.py')).read())
def cls(s):
    if s.startswith('REFUSES'): return 'refuses'
    s=[p for p in s.split(' | ')]
    return 'm+t' if 'm@' in ' '.join(x.split('{')[1] for x in s) else 't only (wrong)'
for n,rs in by.items():
    c=collections.Counter(); same=0
    for r in rs:
        d={}
        top=[l for l in r[2] if '@[0.0, 0.0, 1.0]/1 ' in re.sub(r'\+[0-9]','',l) ]
        for l in r[2]:
            m=re.match(r'RR obs=(.*) rep=(.*) raw=(.*)$',l); o,p,w=[norm(x,r[1]) for x in m.groups()]
            same+= p!=w
            if '+d@[0.0, 0.0, 1.0]/1' in o or 'd@[0.0, 0.0, 1.0]/1' in o: d=(cls(o),cls(p),cls(w))
        e=re.sub(r'.*(Emission|Escalated).*',r'\1',r[3]); e=e if e in('ok','Emission','Escalated') else 'OTHER '+e[:80]
        c[(e,)+tuple(d)]+=1
    print(n,len(rs),'rep!=raw lines',same)
    for k,v in sorted(c.items(),key=str): print('   %4d  naming=%s obs=%s R=%s R-norerun=%s'%((v,)+(k if len(k)==4 else k+('-',)*3)))
