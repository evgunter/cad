# tube radius and cells, head over main, for every seed both builds carry
import glob,re,collections
D=collections.defaultdict(dict)
for p in glob.glob('mo/*'):
    m=re.match(r'mo/(main|head)\.(\w\w)\.([\d.e-]+)\.(near|gen)\.(\d+)$',p)
    if not m: continue
    b,f,eps,reg,_=m.groups()
    for l in open(p):
        x=l.rstrip().split('\t'); D[f,eps,reg,int(x[0])][b]=x[2]
g=collections.defaultdict(list); tot=collections.Counter(); bad=[]
for k,v in D.items():
    if len(v)<2: continue
    tot[k[1],k[2],'n']+=1
    a,h=v['main'],v['head']
    if a[:2]=='OK' and h[:2]!='OK': tot[k[1],k[2],'loss']+=1
    if h[:2]=='OK' and a[:2]!='OK': tot[k[1],k[2],'gain']+=1
    if a[:2]=='OK'==h[:2]:
        if a.split()[1]!=h.split()[1]: bad.append((k,a,h))
        ra=[float(x) for x in re.findall(r' r=([\d.e+-]+)',a)]; rh=[float(x) for x in re.findall(r' r=([\d.e+-]+)',h)]
        if ra and rh: g[round(min(rh)/min(ra),1)].append(int(re.search(r'cells=(\d+)',h)[1])/int(re.search(r'cells=(\d+)',a)[1]))
for r,l in sorted(g.items()): l.sort(); print('tube ratio',r,'n',len(l),'cells ratio median %.2f max %.2f'%(l[len(l)//2],l[-1]))
for k in sorted(tot): print(*k,tot[k])
print('branch counts differ:',bad)
