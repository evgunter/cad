import glob,re,collections,os
S='./c/'; st=collections.Counter(); orc=collections.Counter(); sh=[]
for f in sorted(glob.glob(S+'p_*.txt')):
    g=f.replace('/p_','/m_')
    if not os.path.exists(g): continue
    rd=lambda f:{l.split()[1]:l for l in open(f) if l.startswith('CASE')}
    a,b=rd(f),rd(g); e=f.split('_')[1]
    for k in a.keys()&b.keys():
        x,y=a[k].split(' | '),b[k].split(' | '); st[e+' compared']+=1
        if x[1]!=y[1]: st['DIFFERS']+=1; print(e,'P',a[k][:400],'\n   M',b[k][:400])
        else: st['same '+x[1].split()[0]]+=1
        r=lambda z: z[2].split()
        if r(x)==r(y): st['record same']+=1
        else: st['record differs']+=1
        if r(x)[-1:]!=r(y)[-1:]: st['escalations differ']+=1
        c=lambda z:[int(t) for t in re.findall(r'counts (\d+) (\d+)',z[3])[0]] if 'counts -' not in z[3] else [0,0]
        st['read p']+=c(x)[0]; st['derived p']+=c(x)[1]; st['read m']+=c(y)[0]; st['derived m']+=c(y)[1]
    for l in open(f):
        if l.startswith('ORACLE'): orc[' '.join(l.split()[1:5])]+=1; 
        if 'REFUSED' in l: print(l[:300].strip())
        if l.startswith('NAMING'): sh.append(float(l.split()[2])/float(l.split()[4]))
print(dict(st)); print(dict(orc)); print('namings',len(sh),'zero shift',sum(x==0 for x in sh),'largest in bands',max(sh or [0]))
