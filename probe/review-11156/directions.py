import sys,collections
def rd(p):
    d={}
    for l in open(p):
        a=l.rstrip('\n').split(' ',2)
        if len(a)==3: d[(a[0],a[1])]=a[2]
    return d
c=collections.Counter(); docs=collections.defaultdict(set)
def add(k,t): f=k[0].split('/'); c[f[0],t]+=1; docs[f[0],t].add(f[1])
for m in sys.argv[1:]:
    a,b=rd(m),rd(m[:-1]+'h')
    for k in a.keys()&b.keys():
        x,y=a[k],b[k]; X,Y=x[:4]=='BODY',y[:4]=='BODY'; ex,ey=x[:3]=='ERR',y[:3]=='ERR'
        add(k,'compared')
        if not ex and ey: add(k,'main builds, head refuses')
        elif ex and not ey: add(k,'main refuses, head builds')
        elif X and Y and ' n' in x:
            n,m_=[int(s.split()[2][1:]) for s in (x,y)]
            if n<m_: add(k,'main shares more records')
            elif n>m_: add(k,'head shares more records')
            elif x.split()[1].split('/')[1]!=y.split()[1].split('/')[1]: add(k,'as many records, other grouping')
for k in sorted(c): print(k[0],'|',k[1],'|',c[k],'ops |',len(docs[k]),'docs')
