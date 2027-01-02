import re,collections,sys
def load(f): return {int(l.split()[0]):l.rstrip('\n') for l in open(f) if re.match(r'\d+ \w',l)}
a,b=load(sys.argv[1]),load(sys.argv[2]); k=sorted(set(a)&set(b)); c=collections.Counter(); ex=[]
for i in k:
    x,y=a[i],b[i]
    px,py=x.split(' | '),y.split(' | ')
    if len(px)<3 or len(py)<3: c['panic '+str(x==y)]+=1; continue
    if px[0]!=py[0]: c['BODY/REFUSAL DIFFERS']+=1; ex.append((x[:400],y[:400])); continue
    if px[1]!=py[1]: c['escal differs']+=1; ex.append((i,px[1:],py[1:])); continue
    c['same']+=1
    nx,ny=[int(re.match(r'n(\d+)',p[2])[1]) for p in (px,py)]; c['record len '+('same' if nx==ny else 'differs')]+=1
print(len(k),c); print(*ex[:12],sep='\n')
t=collections.Counter()
for i in k:
    m=re.search(r'\[([ioUT?]*)\]$',b[i])
    if m: t.update(m[1]); t['st2' if ' st2 ' in b[i] else 'ref']+=1
print(t)
