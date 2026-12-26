import re,sys
def rd(f):
    d={}
    for l in open(f):
        if l.startswith('REST'):
            k=tuple(l[:l.index('[')].split()) if '[' in l else tuple(l.split()[:-1])
            if '[' not in l: # refusals
                m=re.match(r'REST ((?:\d\S* )+)(.*)',l); k=tuple(('REST '+m[1]).split()); d[k]=m[2]; continue
            d[k]=l[l.index('['):]
    return d
kinds=lambda r: re.findall(r'\[(Touch \w+ \w+|\w+)',r) or [r[:40]]
for a,b in (('sw.txt','swb.txt'),('ex.txt','exb.txt')):
    h,m=rd(a),rd(b); n=0
    for k in h:
        if h[k]!=m.get(k): n+=1; print(a,*k[1:],'here',kinds(h[k]),'main',kinds(m.get(k,'?')))
    print(a,len(h),'readings, moved',n)
