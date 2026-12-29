import sys,re
def rd(f):
    d={}
    for l in open(f):
        m=re.match(r'(\d+) (\w+)(.*)',l)
        if m: d[int(m[1])]=(m[2],l.strip())
    return d
a,b=rd(sys.argv[1]),rd(sys.argv[2]); c={}
for k in a.keys()&b.keys():
    t=(a[k][0],b[k][0]); c.setdefault(t,[]).append(k)
print('main -> head',{f'{x}->{y}':len(v) for (x,y),v in sorted(c.items())})
for (x,y),v in c.items():
    if (x=='clear')!=(y=='clear') :
        print('==',x,'->',y,len(v))
        v.sort(key=lambda k:-float(re.search(r'overlap (\S+)',b[k][1])[1]))
        for k in v[:6]: print('   ',b[k][1],' MAIN:',a[k][1].split('|')[0])
