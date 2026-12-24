import re,sys,collections
def load(f):
    d={}
    for l in open(f):
        m=re.match(r"B (\d+) (\d) (w\d+) n=(\S+) leaves=(\d+) cert=(\S+) part=(\S+) flip=(\S+) open=(\S+) first=\[(.*?)\] last=\[(.*?)\] part=\[(.*?)\]",l)
        if m: d[m[1],m[2]]=(m[3],int(m[5]),float(m[6]),float(m[7]),float(m[8]),float(m[9]),m[10].replace('geom_brep::',''),m[11].replace('geom_brep::',''),m[12].replace('geom_brep::',''))
    return d
a,b=load(sys.argv[1]),load(sys.argv[2])
st=lambda x:'cert' if x[2]>.999 else 'part' if x[3]>.999 else 'flip' if x[4]>.999 else 'open' if x[5]>.999 else 'mixed'
c=collections.Counter(); ex=collections.defaultdict(list)
for k in sorted(set(a)&set(b),key=lambda k:(int(k[0]),k[1])):
    p=(st(a[k]),st(b[k])); c[p]+=1
    if p[0]!=p[1] or p[1]=='part': ex[p].append((k,a[k][0],a[k][8] or a[k][6],b[k][8] or b[k][6]))
print(len(set(a)&set(b)),dict(c))
for p in ex:
    print(p)
    for e in ex[p][:int(sys.argv[3]) if len(sys.argv)>3 else 8]: print('  ',str(e)[:420])
