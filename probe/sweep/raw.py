import re,os
B='/home/user/swp-out/'; os.makedirs(B+'r0',exist_ok=True)
for t in('main','del'):
    cur=None; D={}
    for l in open(B+f'raw/{t}.txt'):
        m=re.match(r'== (\d+)',l)
        if m: cur=m[1]; D[cur]=''
        elif cur: D[cur]+=l
    for c,o in D.items():
        rc=re.search(r'^RC (\d+)',o,re.M); rc=rc[1] if rc else '?'; row=bool(re.search(r'^ROW ',o,re.M))
        k='ok' if row else 'timeout' if rc in('124','137') else 'mem' if 'memory allocation' in o else 'rc'
        open(B+f'r0/{c}.{t}','w').write(f'END {c} {t} {k} rc={rc} row={row}\n'+o)
