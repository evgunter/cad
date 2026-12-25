import sys
def rd(p): return {tuple(l.split(' ',2)[:2]):l.rstrip().split(' ',2)[2] for l in open(p) if len(l.split(' ',2))==3}
for m in sys.argv[1:]:
    a,b=rd(m),rd(m[:-1]+'h')
    for k in sorted(a.keys()&b.keys()):
        if a[k][:3]!='ERR' and b[k][:3]=='ERR': print(k,a[k],'->',b[k][:260])
