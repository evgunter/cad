import os,re
os.chdir('.')
def L(f): return {os.path.basename((a:=l.rstrip('\n').split('\t'))[1]):a for l in open(f)}
T=0
for d in 'g9 c9 v9 g6 c6 v6 g12 c12'.split():
    if not os.path.exists(d+'.rv4-head.tsv'): continue
    o,n=L(d+'.rv3-head.tsv'),L(d+'.rv4-head.tsv'); T+=len(n); ok=lambda D:sum(a[0]=='OK' for a in D.values())
    both=[k for k in n if n[k][0]=='OK'==o[k][0]]
    dv=max([abs(float(n[k][3])-float(o[k][3]))/abs(float(o[k][3])) for k in both if 'nan' not in (n[k][3]+o[k][3]).lower()]+[0])
    print(d,len(n),'ok',ok(o),'->',ok(n),'lost',[k for k in n if o[k][0]=='OK'!=n[k][0]],'gained',[k for k in n if o[k][0]!='OK'==n[k][0]],'census',[k for k in both if n[k][2]!=o[k][2]],'dV/V %.1e'%dv)
    num=lambda s:re.sub(r'[\d.e-]+','#',s)
    print('   other words:',[(k,o[k][3][13:110],'=>',n[k][3][13:260]) for k in n if n[k][0]!='OK' and o[k][0]!='OK' and num(o[k][3][:300])!=num(n[k][3][:300])])
print(T)
import sys
T=S=0;D=[]
for d in 'g9 c9 v9 g6 c6 v6 g12 c12'.split():
    if not os.path.exists(f'{d}.rv4-head.tsv'): continue
    for l in open(f'{d}.rv4-head.tsv'):
        a=l.split('\t')
        if a[0]=='OK':
            n=os.path.basename(a[1])+'.back'; T+=1
            try: eq=open(f'x/rv3-head-{d}/{n}','rb').read()==open(f'x/rv4-head-{d}/{n}','rb').read()
            except FileNotFoundError: eq=None
            S+=eq is True
            if not eq: D.append((d,n,eq))
print(T,S,'differ',len(D),D[:12])
