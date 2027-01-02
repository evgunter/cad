import os
os.chdir('.')
L=lambda f:{os.path.basename((a:=l.rstrip('\n').split('\t'))[1]):a for l in open(f)}
T=S=0;X=[]
for d in 'g9 c9 v9 g6 c6 v6 g12 c12'.split():
    if not os.path.exists(d+'.rv4-main.tsv'): continue
    m,h,o=[L(f'{d}.{b}.tsv') for b in('rv4-main','rv4-head','rv2-main')]
    ok=lambda D:sum(a[0]=='OK' for a in D.values())
    both=[k for k in m if m[k][0]=='OK'==h[k][0]]
    for k in both:
        T+=1; eq=open(f'x/rv4-main-{d}/{k}.back','rb').read()==open(f'x/rv4-head-{d}/{k}.back','rb').read(); S+=eq
        if not eq: X.append((d,k,m[k][2]==h[k][2],m[k][3],h[k][3]))
    print(d,len(m),'old main',ok(o),'main',ok(m),'head',ok(h),'lost to main',[(k,h[k][3][13:200]) for k in m if m[k][0]=='OK'!=h[k][0]],'main alone gained',sum(m[k][0]=='OK'!=o[k][0] for k in m),'main itself lost',[k for k in m if o[k][0]=='OK'!=m[k][0]])
print(T,'on both',S,'byte same',X[:20])
