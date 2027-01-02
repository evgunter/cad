import os,collections
# run in the directory of the sets
def L(f): return {os.path.basename((a:=l.rstrip('\n').split('\t'))[1]):a for l in open(f)}
T=B=S=0
for d in 'g9 c9 v9 g6 c6 v6 g12 c12'.split():
    o,n=L(d+'.rv8-main.tsv'),L(d+'.rv8-head.tsv'); ok=lambda D:sum(a[0]=='OK' for a in D.values()); b=s=0
    for k in n:
        if o[k][0]==n[k][0]=='OK':
            b+=1; s+=open(f'x/rv8-main-{d}/{k}.back','rb').read()==open(f'x/rv8-head-{d}/{k}.back','rb').read()
    T+=len(n);B+=b;S+=s
    print(d,len(o),len(n),'main',ok(o),'head',ok(n),'gained',[k for k in n if n[k][0]=='OK'!=o[k][0]],'lost',[k for k in n if n[k][0]!='OK'==o[k][0]],'both',b,'same bytes',s)
print(T,'read by both',B,'same bytes',S)
