import sys,glob,re,collections
tag=sys.argv[1]
def rd(b):
    d={}
    for p in glob.glob(f'par/{tag}.{b}.*'):
        for l in open(p):
            f=l.rstrip('\n').split('\t')
            if len(f)<5: continue
            d[f[0],f[1]]=(re.sub(r' ?spans=\S*','',f[4]).strip(),float(f[3]),f[2],f[4])
    return d
a,b=rd('main'),rd('head'); K=sorted(a.keys()&b.keys(),key=lambda k:(k[1],[int(x) for x in re.findall(r'\d+',k[0])]))
norm=lambda s:s if s.startswith(('OK','EMPTY')) else re.sub(r'[-\d.e]+','#',s)[:110]
t=collections.Counter()
for k in K:
    x,y=a[k],b[k]; c=('same ' if norm(x[0])==norm(y[0]) else 'DIFF ')+x[0][:2]+'>'+y[0][:2]; t[c]+=1
    if c.startswith('DIFF'): print(k,x[2][:100],'\n   main',x[0][:260],'\n   head',y[0][:260])
print(len(a),len(b),dict(t),'t',round(sum(a[k][1] for k in K),1),round(sum(b[k][1] for k in K),1))
