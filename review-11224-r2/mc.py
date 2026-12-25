import sys,glob,re,collections
fam,eps,reg=sys.argv[1:4]
def rd(b):
    d={}
    for p in glob.glob(f'mo/{b}.{fam}.{eps}.{reg}.*'):
        for l in open(p):
            f=l.rstrip('\n').split('\t'); d[int(f[0])]=(float(f[1]),f[2])
    return d
a,b=rd('main'),rd('head'); t=collections.Counter(); rr=[]; diff=[]
for k in sorted(a.keys()&b.keys()):
    x,y=a[k][1],b[k][1]
    nx=re.match(r'OK n=\d+|\S+ \w+',x)[0]; ny=re.match(r'OK n=\d+|\S+ \w+',y)[0]
    if nx!=ny: diff.append((k,x[:130],y[:130]))
    t['same' if nx==ny else ('LOSS' if nx[:2]=='OK' and ny[:2]!='OK' else 'GAIN' if ny[:2]=='OK' and nx[:2]!='OK' else 'other')]+=1
    if nx[:2]=='OK'==ny[:2]:
        rx=[float(v) for v in re.findall(r' r=([\d.e+-]+)',x)]; ry=[float(v) for v in re.findall(r' r=([\d.e+-]+)',y)]
        if len(rx)==len(ry) and rx: rr.append(min(ry)/min(rx))
rr.sort(); q=lambda p: rr[int(p*(len(rr)-1))] if rr else None
print(fam,eps,reg,dict(t),'least tube head/main quartiles',[q(p) for p in (0,.1,.25,.5,.75,.9,1)] and ['%.2g'%q(p) for p in (0,.1,.25,.5,.75,.9,1)] if rr else '','t %.0f %.0f'%(sum(a[k][0] for k in a),sum(b[k][0] for k in b)))
for d in diff[:int(sys.argv[4]) if len(sys.argv)>4 else 12]: print('  ',d[0],'\n     main',d[1],'\n     head',d[2])
